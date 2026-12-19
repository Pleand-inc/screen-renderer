use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::elements::Sides;
use crate::materials::facts::{
    Change, Counted, Cuts, CutsOfAHover, Files, Hover, Materials, MaterialsOfOneBuild, States,
};
use crate::points::{self, Picture, Size, cut_around};

const NAME_OF_THE_FILE: &str = "materials.json";

pub const CUTS: &str = "cuts";

pub const PICTURES: &str = "pictures";

#[derive(Debug)]
pub enum Failure {
    Picture(points::Failure),
    File(PathBuf, io::Error),
    NotWritten(serde_json::Error),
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
        }
    }
}

pub struct Folder {
    root: PathBuf,
}

impl Folder {
    pub fn made_at(root: PathBuf) -> Result<Self, Failure> {
        for name in [CUTS, PICTURES] {
            let folder = root.join(name);
            fs::create_dir(&folder).map_err(|cause| Failure::File(folder, cause))?;
        }
        Ok(Self { root })
    }

    pub fn pictures(&self) -> PathBuf {
        self.root.join(PICTURES)
    }

    fn keep(&self, name: &str, bytes: &[u8]) -> Result<(), Failure> {
        let path = self.root.join(name);
        fs::write(&path, bytes).map_err(|cause| Failure::File(path, cause))
    }

    fn picture(&self, name: &str) -> Result<Picture, Failure> {
        let path = self.root.join(name);
        let bytes = fs::read(&path).map_err(|cause| Failure::File(path, cause))?;
        Picture::read(&bytes).map_err(Failure::Picture)
    }

    pub fn filled(&self, materials: Materials) -> Result<Materials, Failure> {
        let mut materials = materials;
        for hover in &mut materials.hovers {
            self.place(hover)?;
        }
        let mut kept = names_of_the_pictures(&materials);
        kept.extend(names_of_the_hovers(&materials.hovers));
        self.remove_all_but(&kept)?;
        for change in &mut materials.changes {
            self.cut(change)?;
        }
        for name in names_of_the_pictures(&materials) {
            let smaller = self.picture(&name)?.written().map_err(Failure::Picture)?;
            self.keep(&name, &smaller)?;
        }
        materials.files = self.files()?;
        self.keep_the_materials(&materials)?;
        Ok(materials)
    }

    pub fn filled_with_the_hovers(
        &self,
        materials: MaterialsOfOneBuild,
    ) -> Result<MaterialsOfOneBuild, Failure> {
        let mut materials = materials;
        for hover in &mut materials.hovers {
            self.place(hover)?;
        }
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

    pub fn place(&self, hover: &mut Hover) -> Result<(), Failure> {
        let (rest, under) = (
            self.picture(&hover.drawn.rest)?,
            self.picture(&hover.drawn.hover)?,
        );
        let cut = cut_around(&hover.part, Size::around(&rest, &under));
        let CutsOfAHover {
            rest: cut_at_rest,
            hover: cut_under,
            place,
            holds_the_part,
        } = &mut hover.cuts;
        for (picture, (whole, cut_out)) in [
            (rest, (&hover.pictures.rest, cut_at_rest)),
            (under, (&hover.pictures.hover, cut_under)),
        ] {
            self.keep(whole, &picture.written().map_err(Failure::Picture)?)?;
            let bytes = picture.cut_out(&cut.place).map_err(Failure::Picture)?;
            self.keep(cut_out, &bytes)?;
        }
        *place = cut.place;
        *holds_the_part = cut.holds_the_part;
        Ok(())
    }

    fn cut(&self, change: &mut Change) -> Result<(), Failure> {
        let Sides { before, after } = &change.pictures;
        let (before, after) = (self.picture(before)?, self.picture(after)?);
        let cut = cut_around(&change.part, Size::around(&before, &after));
        let Cuts {
            before: name_before,
            after: name_after,
            place,
            holds_the_part,
        } = &mut change.cuts;
        for (name, picture) in [(name_before, before), (name_after, after)] {
            let bytes = picture.cut_out(&cut.place).map_err(Failure::Picture)?;
            self.keep(name, &bytes)?;
        }
        *place = cut.place;
        *holds_the_part = cut.holds_the_part;
        Ok(())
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

fn names_of_the_pictures(materials: &Materials) -> BTreeSet<String> {
    let of_changes = materials.changes.iter().flat_map(|change| {
        let Sides { before, after } = &change.pictures;
        [before.clone(), after.clone()]
    });
    let alone = materials.new.iter().chain(&materials.gone);
    let of_those_alone = alone.flat_map(|alone| {
        let pictures = alone.pictures.iter();
        pictures.map(|one| one.picture.clone())
    });
    of_changes.chain(of_those_alone).collect()
}

fn names_of_the_hovers(hovers: &[Hover]) -> BTreeSet<String> {
    let pictures = hovers.iter().map(|hover| &hover.pictures);
    let names = pictures.flat_map(|States { rest, hover }| [rest.clone(), hover.clone()]);
    names.collect()
}
