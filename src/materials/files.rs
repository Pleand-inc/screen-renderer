use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::elements::Sides;
use crate::materials::facts::{Change, Counted, Cuts, Files, Materials};
use crate::points::{self, Picture, Size, cut_around};

const NAME_OF_THE_FILE: &str = "materials.json";

const CUTS: &str = "cuts";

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
        self.remove_what_is_not_named(&materials)?;
        for change in &mut materials.changes {
            self.cut(change)?;
        }
        for name in names_of_the_pictures(&materials) {
            let smaller = self.picture(&name)?.written().map_err(Failure::Picture)?;
            self.keep(&name, &smaller)?;
        }
        materials.files = Files {
            cuts: counted(&self.root.join(CUTS))?,
            pictures: counted(&self.root.join(PICTURES))?,
        };
        let text = serde_json::to_vec_pretty(&materials).map_err(Failure::NotWritten)?;
        self.keep(NAME_OF_THE_FILE, &text)?;
        Ok(materials)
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

    fn remove_what_is_not_named(&self, materials: &Materials) -> Result<(), Failure> {
        let named = names_of_the_pictures(materials);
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
