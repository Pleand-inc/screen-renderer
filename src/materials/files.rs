use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::thread;

use serde::Serialize;

use crate::elements::Sides;
use crate::materials::facts::{
    Change, Counted, Files, Hover, Materials, MaterialsOfOneBuild, States,
};
use crate::points::{self, Cut, Picture, Size, cut_around};

const NAME_OF_THE_FILE: &str = "materials.json";

pub const CUTS: &str = "cuts";

pub const PICTURES: &str = "pictures";

#[derive(Debug)]
pub enum Failure {
    Picture(points::Failure),
    File(PathBuf, io::Error),
    NotWritten(serde_json::Error),
    Stopped(Box<dyn Any + Send>),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Picture(cause) => cause.fmt(formatter),
            Self::File(path, cause) => {
                write!(formatter, "`{}` cannot be used: {cause}", path.display())
            }
            Self::NotWritten(cause) => {
                write!(formatter, "the materials cannot be written: {cause}")
            }
            Self::Stopped(_) => formatter.write_str("a thread that writes the pictures stopped"),
        }
    }
}

pub struct Folder {
    root: PathBuf,
    threads: NonZeroUsize,
}

type Group<Key> = (Key, Vec<usize>);

fn groups_of<Key: Ord>(keys: impl Iterator<Item = Key>) -> Vec<Group<Key>> {
    let mut groups = BTreeMap::<Key, Vec<usize>>::new();
    for (number, key) in keys.enumerate() {
        groups.entry(key).or_default().push(number);
    }
    groups.into_iter().collect()
}

impl Folder {
    pub fn made_at(root: PathBuf, threads: NonZeroUsize) -> Result<Self, Failure> {
        for name in [CUTS, PICTURES] {
            let folder = root.join(name);
            fs::create_dir(&folder).map_err(|cause| Failure::File(folder, cause))?;
        }
        Ok(Self { root, threads })
    }

    pub fn pictures(&self) -> PathBuf {
        self.root.join(PICTURES)
    }

    fn keep(&self, name: &str, bytes: &[u8]) -> Result<(), Failure> {
        let path = self.root.join(name);
        fs::write(&path, bytes).map_err(|cause| Failure::File(path, cause))
    }

    fn bytes(&self, name: &str) -> Result<Vec<u8>, Failure> {
        let path = self.root.join(name);
        fs::read(&path).map_err(|cause| Failure::File(path, cause))
    }

    fn picture(&self, name: &str) -> Result<Picture, Failure> {
        Picture::read(&self.bytes(name)?).map_err(Failure::Picture)
    }

    fn in_batches<Item: Sync, Done: Send>(
        &self,
        items: &[Item],
        work: impl Fn(&Item) -> Result<Done, Failure> + Sync,
    ) -> Result<Vec<Done>, Failure> {
        let threads = self.threads.get();
        thread::scope(|scope| {
            let work = &work;
            let lanes = (0..threads).map(|lane| {
                scope.spawn(move || {
                    let items = items.iter().skip(lane).step_by(threads);
                    items.map(work).collect::<Result<Vec<_>, _>>()
                })
            });
            let mut done = Vec::new();
            for lane in lanes.collect::<Vec<_>>() {
                done.extend(lane.join().map_err(Failure::Stopped)??);
            }
            Ok(done)
        })
    }

    pub fn filled(&self, materials: Materials) -> Result<Materials, Failure> {
        let mut materials = materials;
        self.place_all(&mut materials.hovers)?;
        let mut kept = names_of_the_changes(&materials.changes);
        kept.extend(names_of_those_alone(&materials));
        kept.extend(names_of_the_hovers(&materials.hovers));
        self.remove_all_but(&kept)?;
        self.cut_all(&mut materials.changes)?;
        let alone = names_of_those_alone(&materials).into_iter();
        let alone = alone.collect::<Vec<_>>();
        self.in_batches(&alone, |name| self.keep_smaller(name))?;
        materials.files = self.files()?;
        self.keep_the_materials(&materials)?;
        Ok(materials)
    }

    pub fn filled_with_the_hovers(
        &self,
        materials: MaterialsOfOneBuild,
    ) -> Result<MaterialsOfOneBuild, Failure> {
        let mut materials = materials;
        self.place_all(&mut materials.hovers)?;
        self.remove_all_but(&names_of_the_hovers(&materials.hovers))?;
        materials.files = self.files()?;
        self.keep_the_materials(&materials)?;
        Ok(materials)
    }

    fn files(&self) -> Result<Files, Failure> {
        Ok(Files {
            cuts: counted(&self.root.join(CUTS))?,
            pictures: counted(&self.root.join(PICTURES))?,
        })
    }

    fn keep_the_materials(&self, materials: &impl Serialize) -> Result<(), Failure> {
        let text = serde_json::to_vec_pretty(materials).map_err(Failure::NotWritten)?;
        self.keep(NAME_OF_THE_FILE, &text)
    }

    fn keep_smaller(&self, name: &str) -> Result<(), Failure> {
        let smaller = self.picture(name)?.written().map_err(Failure::Picture)?;
        self.keep(name, &smaller)
    }

    fn place_all(&self, hovers: &mut [Hover]) -> Result<(), Failure> {
        let groups = groups_of(hovers.iter().map(|hover| hover.drawn.rest.clone()));
        let all: &[Hover] = hovers;
        let placed = self.in_batches(&groups, |group| self.placed(all, group))?;
        for (number, cut) in placed.into_iter().flatten() {
            if let Some(hover) = hovers.get_mut(number) {
                hover.cuts.place = cut.place;
                hover.cuts.holds_the_part = cut.holds_the_part;
            }
        }
        Ok(())
    }

    fn placed(
        &self,
        hovers: &[Hover],
        (rest, numbers): &Group<String>,
    ) -> Result<Vec<(usize, Cut)>, Failure> {
        let bytes_at_rest = self.bytes(rest)?;
        let rest = Picture::read(&bytes_at_rest).map_err(Failure::Picture)?;
        let rest_written = rest.written().map_err(Failure::Picture)?;
        let mut placed = Vec::new();
        for number in numbers.iter().copied() {
            let Some(hover) = hovers.get(number) else {
                continue;
            };
            let bytes = self.bytes(&hover.drawn.hover)?;
            let other = (bytes != bytes_at_rest).then(|| Picture::read(&bytes));
            let other = other.transpose().map_err(Failure::Picture)?;
            let other_written = other.as_ref().map(Picture::written).transpose();
            let other_written = other_written.map_err(Failure::Picture)?;
            let under = other.as_ref().unwrap_or(&rest);
            let cut = cut_around(&hover.part, Size::around(&rest, under));
            let States {
                rest: whole,
                hover: whole_under,
            } = &hover.pictures;
            for (picture, (whole, written, cut_out)) in [
                (&rest, (whole, &rest_written, &hover.cuts.rest)),
                (
                    under,
                    (
                        whole_under,
                        other_written.as_ref().unwrap_or(&rest_written),
                        &hover.cuts.hover,
                    ),
                ),
            ] {
                self.keep(whole, written)?;
                let bytes = picture.cut_out(&cut.place).map_err(Failure::Picture)?;
                self.keep(cut_out, &bytes)?;
            }
            placed.push((number, cut));
        }
        Ok(placed)
    }

    fn cut_all(&self, changes: &mut [Change]) -> Result<(), Failure> {
        let names = changes.iter().map(|change| {
            let Sides { before, after } = &change.pictures;
            (before.clone(), after.clone())
        });
        let groups = groups_of(names);
        let all: &[Change] = changes;
        let cut = self.in_batches(&groups, |group| self.cut(all, group))?;
        for (number, one) in cut.into_iter().flatten() {
            if let Some(change) = changes.get_mut(number) {
                change.cuts.place = one.place;
                change.cuts.holds_the_part = one.holds_the_part;
            }
        }
        Ok(())
    }

    fn cut(
        &self,
        changes: &[Change],
        ((before, after), numbers): &Group<(String, String)>,
    ) -> Result<Vec<(usize, Cut)>, Failure> {
        let pictures = Sides {
            before: self.picture(before)?,
            after: self.picture(after)?,
        };
        let mut cut = Vec::new();
        for number in numbers.iter().copied() {
            let Some(change) = changes.get(number) else {
                continue;
            };
            let one = cut_around(
                &change.part,
                Size::around(&pictures.before, &pictures.after),
            );
            for (name, picture) in [
                (&change.cuts.before, &pictures.before),
                (&change.cuts.after, &pictures.after),
            ] {
                let bytes = picture.cut_out(&one.place).map_err(Failure::Picture)?;
                self.keep(name, &bytes)?;
            }
            cut.push((number, one));
        }
        for (name, picture) in [(before, &pictures.before), (after, &pictures.after)] {
            self.keep(name, &picture.written().map_err(Failure::Picture)?)?;
        }
        Ok(cut)
    }

    fn remove_all_but(&self, named: &BTreeSet<String>) -> Result<(), Failure> {
        let named = named.iter().map(|name| self.root.join(name));
        let named = named.collect::<BTreeSet<_>>();
        for path in files_in(&self.pictures())? {
            if !named.contains(&path) {
                fs::remove_file(&path).map_err(|cause| Failure::File(path, cause))?;
            }
        }
        Ok(())
    }
}

fn files_in(folder: &Path) -> Result<Vec<PathBuf>, Failure> {
    let not_read = |cause| Failure::File(folder.to_path_buf(), cause);
    let entries = fs::read_dir(folder).map_err(not_read)?;
    entries
        .map(|entry| entry.map(|entry| entry.path()).map_err(not_read))
        .collect()
}

fn counted(folder: &Path) -> Result<Counted, Failure> {
    let mut counted = Counted::default();
    for path in files_in(folder)? {
        let length = fs::metadata(&path).map(|file| file.len());
        counted.files += 1;
        counted.bytes += length.map_err(|cause| Failure::File(path, cause))?;
    }
    Ok(counted)
}

fn names_of_the_changes(changes: &[Change]) -> BTreeSet<String> {
    let names = changes.iter().flat_map(|change| {
        let Sides { before, after } = &change.pictures;
        [before.clone(), after.clone()]
    });
    names.collect()
}

fn names_of_those_alone(materials: &Materials) -> BTreeSet<String> {
    let alone = materials.new.iter().chain(&materials.gone);
    let names = alone.flat_map(|alone| {
        let pictures = alone.pictures.iter();
        pictures.map(|one| one.picture.clone())
    });
    names.collect()
}

fn names_of_the_hovers(hovers: &[Hover]) -> BTreeSet<String> {
    let pictures = hovers.iter().map(|hover| &hover.pictures);
    let names = pictures.flat_map(|States { rest, hover }| [rest.clone(), hover.clone()]);
    names.collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::num::NonZeroUsize;
    use std::path::{Path, PathBuf};
    use std::process;

    use png::{BitDepth, ColorType, Encoder};

    use super::{Failure, Folder, PICTURES};
    use crate::hover::{self, Kept, Pressable};
    use crate::materials::facts::{Files, Hover, MaterialsOfOneBuild, Shown};
    use crate::materials::hovers::{cuts_of, drawn_of, pictures_of};
    use crate::place::Place;

    const WIDTH: u32 = 120;

    const HEIGHT: u32 = 900;

    fn folder_of_the_test(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("{name}-{}", process::id()));
        if folder.exists() {
            fs::remove_dir_all(&folder).unwrap();
        }
        fs::create_dir(&folder).unwrap();
        folder
    }

    fn picture_with(boxes: &[(u32, u8)]) -> Vec<u8> {
        let mut points = vec![255; usize::try_from(WIDTH * HEIGHT * 3).unwrap()];
        for (top, color) in boxes {
            for row in *top..top + 20 {
                for column in 10..90 {
                    let at = usize::try_from((row * WIDTH + column) * 3).unwrap();
                    points[at..at + 3].copy_from_slice(&[*color, 0, 255 - *color]);
                }
            }
        }
        let mut bytes = Vec::new();
        let mut encoder = Encoder::new(&mut bytes, WIDTH, HEIGHT);
        encoder.set_color(ColorType::Rgb);
        encoder.set_depth(BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&points).unwrap();
        writer.finish().unwrap();
        bytes
    }

    fn hover_of(screen: u32, (place, number): (u32, usize)) -> (Hover, Vec<u8>) {
        let top = 40 + place * 60;
        let element = Pressable {
            tag: "a".to_string(),
            text: String::new(),
            place: Place {
                top: i64::from(top),
                left: 10,
                width: 80,
                height: 20,
            },
            styles: Vec::new(),
        };
        let drawn = hover::Hover {
            element: element.clone(),
            values: Vec::new(),
            points: None,
            pictures: Kept {
                rest: format!("{}-1-rest-after.png", screen + 1),
                hover: format!("{}-1-hover-{}-after.png", screen + 1, place + 1),
            },
        };
        let color = u8::try_from(number * 6).unwrap();
        let under = if number % 5 == 0 {
            picture_with(&[(40, 0)])
        } else {
            picture_with(&[(40, 0), (top, color)])
        };
        let hover = Hover {
            number,
            look: "wide".to_string(),
            screens: 1,
            pages: Vec::new(),
            shown: Shown {
                address: format!("/{screen}"),
                scene: "plain".to_string(),
            },
            part: element.place,
            element,
            cuts: cuts_of(number, &drawn),
            pictures: pictures_of(number),
            values: Vec::new(),
            changes_points: number % 5 != 0,
            drawn: drawn_of(&drawn),
        };
        (hover, under)
    }

    fn materials_with_forty_hovers_on_twelve_screens(root: &Path) -> MaterialsOfOneBuild {
        let mut hovers = Vec::new();
        for screen in 0..12 {
            let rest = picture_with(&[(40, 0)]);
            fs::write(
                root.join(format!("{PICTURES}/{}-1-rest-after.png", screen + 1)),
                rest,
            )
            .unwrap();
            for place in 0..if screen < 4 { 4 } else { 3 } {
                let (hover, under) = hover_of(screen, (place, hovers.len() + 1));
                fs::write(root.join(&hover.drawn.hover), under).unwrap();
                hovers.push(hover);
            }
        }
        MaterialsOfOneBuild {
            version: 1,
            tool: String::new(),
            engine: String::new(),
            begun_at: String::new(),
            app: String::new(),
            looks: Vec::new(),
            drawn: 12,
            not_compared: Vec::new(),
            hovers,
            not_hovered: Vec::new(),
            files: Files::default(),
        }
    }

    fn written_on(threads: usize) -> BTreeMap<PathBuf, Vec<u8>> {
        let root = folder_of_the_test(&format!("written-on-{threads}-threads"));
        let folder = Folder::made_at(root.clone(), NonZeroUsize::new(threads).unwrap()).unwrap();
        let materials = materials_with_forty_hovers_on_twelve_screens(&root);
        assert_eq!(materials.hovers.len(), 40);
        folder.filled_with_the_hovers(materials).unwrap();
        let mut written = BTreeMap::new();
        for part in ["", "cuts", "pictures"] {
            for entry in fs::read_dir(root.join(part)).unwrap() {
                let path = entry.unwrap().path();
                if path.is_file() {
                    let name = path.strip_prefix(&root).unwrap().to_path_buf();
                    written.insert(name, fs::read(&path).unwrap());
                }
            }
        }
        written
    }

    #[test]
    fn the_files_written_on_one_thread_and_on_eight_are_the_same() {
        let one = written_on(1);
        assert_eq!(one.len(), 161);
        assert_eq!(one, written_on(8));
    }

    #[test]
    fn a_thread_that_stopped_writing_is_told_in_words() {
        let told = Failure::Stopped(Box::new(())).to_string();
        assert_eq!(told, "a thread that writes the pictures stopped");
    }
}
