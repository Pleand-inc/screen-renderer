pub mod compared;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::{DecompressError, decompress_to_vec};
use serde::{Deserialize, Serialize};

use crate::elements::{Element, names_of_the_styles};
use crate::points::{self, Picture, width_of};
use crate::sum::sum_of;

const NOTE: &str = ".screen.json";

const PICTURE: &str = ".screen.png";

const READING: &str = ".screen.elements";

const LEVEL_OF_THE_DEFLATION: u8 = 6;

#[derive(Debug)]
pub enum Failure {
    File(PathBuf, io::Error),
    NoScreen(PathBuf),
    Picture(PathBuf, points::Failure),
    NotANote(PathBuf, serde_json::Error),
    NotInflated(PathBuf, DecompressError),
    NotAReading(PathBuf, serde_json::Error),
    NotTheOneThatWasKept(PathBuf),
    OtherStyles { name: String, tool: String },
    NotWritten(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(path, cause) => {
                write!(formatter, "`{}` cannot be used: {cause}", path.display())
            }
            Self::NoScreen(path) => {
                write!(formatter, "`{}` holds no kept screen", path.display())
            }
            Self::Picture(path, cause) => {
                write!(formatter, "`{}` cannot be read: {cause}", path.display())
            }
            Self::NotANote(path, cause) | Self::NotAReading(path, cause) => {
                write!(formatter, "`{}` cannot be read: {cause}", path.display())
            }
            Self::NotInflated(path, cause) => {
                write!(formatter, "`{}` cannot be read: {cause}", path.display())
            }
            Self::NotTheOneThatWasKept(path) => write!(
                formatter,
                "`{}` is not the file that was kept for its screen",
                path.display()
            ),
            Self::OtherStyles { name, tool } => write!(
                formatter,
                "the screen `{name}` was kept by the version {tool} of the tool, which reads other styles: keep it again with this one"
            ),
            Self::NotWritten(cause) => write!(formatter, "a screen cannot be written: {cause}"),
        }
    }
}

pub struct Taken {
    pub name: String,
    pub address: String,
    pub title: String,
    pub picture: Vec<u8>,
    pub elements: Vec<Element>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Note {
    pub name: String,
    pub address: String,
    pub title: String,
    pub width: u32,
    pub tool: String,
    pub engine: String,
    pub picture: String,
    pub reading: String,
}

#[derive(Deserialize, Serialize)]
struct Reading {
    styles: Vec<String>,
    elements: Vec<Element>,
}

pub struct Kept {
    pub note: Note,
    stem: PathBuf,
}

fn with_the_ending(stem: &Path, ending: &str) -> PathBuf {
    let mut path = stem.as_os_str().to_os_string();
    path.push(ending);
    PathBuf::from(path)
}

fn or_gone(done: io::Result<()>) -> io::Result<()> {
    match done {
        Err(cause) if cause.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

struct Unnamed {
    path: PathBuf,
    named: PathBuf,
}

impl Unnamed {
    fn written((stem, mark): (&Path, &str), ending: &str, bytes: &[u8]) -> Result<Self, Failure> {
        let named = with_the_ending(stem, ending);
        let path = with_the_ending(&named, &format!(".{mark}"));
        let unnamed = Self { path, named };
        if let Err(cause) = fs::write(&unnamed.path, bytes) {
            unnamed.dropped()?;
            return Err(Failure::File(unnamed.path, cause));
        }
        Ok(unnamed)
    }

    fn dropped(&self) -> Result<(), Failure> {
        let removed = or_gone(fs::remove_file(&self.path));
        removed.map_err(|cause| Failure::File(self.path.clone(), cause))
    }

    fn name(&self) -> Result<(), Failure> {
        let named = fs::rename(&self.path, &self.named);
        named.map_err(|cause| Failure::File(self.named.clone(), cause))
    }
}

fn all_written(of: (&Path, &str), files: &[(&str, Vec<u8>)]) -> Result<Vec<Unnamed>, Failure> {
    let mut written = Vec::<Unnamed>::new();
    for (ending, bytes) in files {
        match Unnamed::written(of, ending, bytes) {
            Ok(unnamed) => written.push(unnamed),
            Err(failure) => {
                for unnamed in &written {
                    unnamed.dropped()?;
                }
                return Err(failure);
            }
        }
    }
    Ok(written)
}

pub fn keep(folder: &Path, (taken, engine): (Taken, &str), mark: &str) -> Result<String, Failure> {
    let stem = folder.join(sum_of(taken.name.as_bytes()));
    let width = width_of(&taken.picture);
    let reading = Reading {
        styles: names_of_the_styles(),
        elements: taken.elements,
    };
    let reading = serde_json::to_vec(&reading).map_err(Failure::NotWritten)?;
    let reading = compress_to_vec(&reading, LEVEL_OF_THE_DEFLATION);
    let picture = sum_of(&taken.picture);
    let note = Note {
        name: taken.name,
        address: taken.address,
        title: taken.title,
        width: width.map_err(|cause| Failure::Picture(with_the_ending(&stem, PICTURE), cause))?,
        tool: env!("CARGO_PKG_VERSION").to_string(),
        engine: engine.to_string(),
        picture: picture.clone(),
        reading: sum_of(&reading),
    };
    let note = serde_json::to_vec_pretty(&note).map_err(Failure::NotWritten)?;
    fs::create_dir_all(folder).map_err(|cause| Failure::File(folder.to_path_buf(), cause))?;
    let files = [(PICTURE, taken.picture), (READING, reading), (NOTE, note)];
    let written = all_written((&stem, mark), &files)?;
    let earlier = with_the_ending(&stem, NOTE);
    or_gone(fs::remove_file(&earlier)).map_err(|cause| Failure::File(earlier, cause))?;
    for unnamed in &written {
        unnamed.name()?;
    }
    Ok(picture)
}

pub fn screens_in(folder: &Path) -> Result<BTreeMap<String, Kept>, Failure> {
    let not_read = |cause| Failure::File(folder.to_path_buf(), cause);
    let mut screens = BTreeMap::new();
    for entry in fs::read_dir(folder).map_err(not_read)? {
        let path = entry.map_err(not_read)?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(stem) = name.and_then(|name| name.strip_suffix(NOTE)) else {
            continue;
        };
        let stem = folder.join(stem);
        let text = fs::read(&path).map_err(|cause| Failure::File(path.clone(), cause))?;
        let note = serde_json::from_slice::<Note>(&text);
        let note = note.map_err(|cause| Failure::NotANote(path, cause))?;
        screens.insert(note.name.clone(), Kept { note, stem });
    }
    if screens.is_empty() {
        return Err(Failure::NoScreen(folder.to_path_buf()));
    }
    Ok(screens)
}

impl Kept {
    fn file(&self, ending: &str, sum: &str) -> Result<(PathBuf, Vec<u8>), Failure> {
        let path = with_the_ending(&self.stem, ending);
        match fs::read(&path) {
            Err(cause) => Err(Failure::File(path, cause)),
            Ok(bytes) if sum_of(&bytes) != sum => Err(Failure::NotTheOneThatWasKept(path)),
            Ok(bytes) => Ok((path, bytes)),
        }
    }

    pub fn picture(&self) -> Result<(Picture, Vec<u8>), Failure> {
        let (path, bytes) = self.file(PICTURE, &self.note.picture)?;
        let picture = Picture::read(&bytes).map_err(|cause| Failure::Picture(path, cause))?;
        Ok((picture, bytes))
    }

    pub fn elements(&self) -> Result<Vec<Element>, Failure> {
        let (path, bytes) = self.file(READING, &self.note.reading)?;
        let text = decompress_to_vec(&bytes);
        let text = text.map_err(|cause| Failure::NotInflated(path.clone(), cause))?;
        let reading = serde_json::from_slice::<Reading>(&text);
        let reading = reading.map_err(|cause| Failure::NotAReading(path, cause))?;
        if reading.styles != names_of_the_styles() {
            return Err(Failure::OtherStyles {
                name: self.note.name.clone(),
                tool: self.note.tool.clone(),
            });
        }
        Ok(reading.elements)
    }
}
