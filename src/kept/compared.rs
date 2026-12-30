use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use crate::batches::in_batches;
use crate::elements::{Sides, what_does_not_fit_in};
use crate::kept::{self, Kept, screens_in};
use crate::materials::facts::Look;
use crate::materials::{Run, Scope};
use crate::page::Facts;
use crate::points::{Size, parts_of, squares_that_differ};
use crate::request::{Asked, Screen};
use crate::screen::{
    Alone, Build, Changed, Compared, Seen, explained, look_of_the_whole, name_of_a_picture,
};

#[derive(Debug)]
pub enum Failure {
    Kept(kept::Failure),
    NotCopied(PathBuf, io::Error),
    Stopped(Box<dyn Any + Send>),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kept(cause) => cause.fmt(formatter),
            Self::NotCopied(path, cause) => {
                write!(formatter, "`{}` cannot be written: {cause}", path.display())
            }
            Self::Stopped(_) => formatter.write_str("a thread that compares screens stopped"),
        }
    }
}

struct Pair {
    number: usize,
    look: usize,
    kept: Sides<Option<Kept>>,
}

impl Pair {
    fn later(&self) -> Option<&Kept> {
        self.kept.after.as_ref().or(self.kept.before.as_ref())
    }

    fn screen(&self) -> Option<Screen> {
        self.later().map(|Kept { note, .. }| Screen {
            address: note.address.clone(),
            scene: note.name.clone(),
            before: self.kept.before.is_some(),
            after: self.kept.after.is_some(),
            hover: Asked(false),
        })
    }

    fn facts(&self) -> Sides<Option<Facts>> {
        let of = |kept: &Option<Kept>| {
            kept.as_ref().map(|Kept { note, .. }| Facts {
                title: note.title.clone(),
                ended_at: None,
            })
        };
        Sides {
            before: of(&self.kept.before),
            after: of(&self.kept.after),
        }
    }

    fn seen_with(&self, pictures: &Path) -> Result<Seen, Failure> {
        let taken = (self.number, self.look);
        let copy = |build, bytes: &[u8]| {
            let path = pictures.join(name_of_a_picture(taken, build));
            fs::write(&path, bytes).map_err(|cause| Failure::NotCopied(path, cause))
        };
        match (&self.kept.before, &self.kept.after) {
            (Some(before), Some(after)) => {
                if before.note.picture == after.note.picture {
                    return Ok(Seen::Same);
                }
                let (first, bytes_before) = before.picture().map_err(Failure::Kept)?;
                let (second, bytes_after) = after.picture().map_err(Failure::Kept)?;
                let squares = squares_that_differ(&first, &second);
                let places = parts_of(&squares, Size::around(&first, &second));
                if places.is_empty() {
                    return Ok(Seen::Same);
                }
                copy(Build::Before, &bytes_before)?;
                copy(Build::After, &bytes_after)?;
                let elements = Sides {
                    before: before.elements().map_err(Failure::Kept)?,
                    after: after.elements().map_err(Failure::Kept)?,
                };
                let (parts, differences) = explained((&first, &second), &elements, (places, &[]));
                Ok(Seen::Changed(Changed {
                    parts,
                    differences,
                    words: BTreeMap::new(),
                    unsteady: Vec::new(),
                }))
            }
            (Some(gone), None) => {
                let (picture, bytes) = gone.picture().map_err(Failure::Kept)?;
                copy(Build::Before, &bytes)?;
                Ok(Seen::Alone(Alone {
                    look: look_of_the_whole(&picture),
                    differences: Vec::new(),
                }))
            }
            (None, Some(new)) => {
                let (picture, bytes) = new.picture().map_err(Failure::Kept)?;
                copy(Build::After, &bytes)?;
                Ok(Seen::Alone(Alone {
                    look: look_of_the_whole(&picture),
                    differences: what_does_not_fit_in(&new.elements().map_err(Failure::Kept)?),
                }))
            }
            (None, None) => Ok(Seen::Same),
        }
    }
}

pub struct Folders {
    before: PathBuf,
    after: PathBuf,
    widths: BTreeSet<u32>,
    engines: BTreeSet<String>,
    pairs: Vec<Pair>,
}

fn pairs_of(mut screens: Sides<BTreeMap<String, Kept>>, widths: &BTreeSet<u32>) -> Vec<Pair> {
    let names = screens.before.keys().chain(screens.after.keys());
    let names = names.cloned().collect::<BTreeSet<_>>();
    let pairs = (0..).zip(names).map(|(number, name)| {
        let kept = Sides {
            before: screens.before.remove(&name),
            after: screens.after.remove(&name),
        };
        let pair = Pair {
            number,
            look: 0,
            kept,
        };
        let width = pair.later().map(|kept| kept.note.width);
        let look = widths.iter().position(|one| Some(*one) == width);
        Pair {
            look: look.unwrap_or_default(),
            ..pair
        }
    });
    pairs.collect()
}

fn widths_of(screens: &Sides<BTreeMap<String, Kept>>) -> BTreeSet<u32> {
    let gone = screens.before.iter();
    let gone = gone.filter(|(name, _)| !screens.after.contains_key(*name));
    let later = gone.map(|(_, kept)| kept).chain(screens.after.values());
    later.map(|kept| kept.note.width).collect()
}

impl Folders {
    pub fn read(before: &Path, after: &Path) -> Result<Self, Failure> {
        let screens = Sides {
            before: screens_in(before).map_err(Failure::Kept)?,
            after: screens_in(after).map_err(Failure::Kept)?,
        };
        let widths = widths_of(&screens);
        let all = screens.before.values().chain(screens.after.values());
        Ok(Self {
            before: before.to_path_buf(),
            after: after.to_path_buf(),
            engines: all.map(|kept| kept.note.engine.clone()).collect(),
            pairs: pairs_of(screens, &widths),
            widths,
        })
    }

    pub fn engines(&self) -> String {
        let engines = self.engines.iter().cloned().collect::<Vec<_>>();
        engines.join(", ")
    }

    fn scope(&self) -> Scope {
        Scope {
            before: self.before.display().to_string(),
            after: self.after.display().to_string(),
            looks: self.widths.iter().copied().map(Look::of_a_width).collect(),
            screens: self.pairs.iter().filter_map(Pair::screen).collect(),
        }
    }

    fn compared_with(&self, pair: &Pair, pictures: &Path) -> Result<Compared, Failure> {
        let mut seen = Some(pair.seen_with(pictures)?);
        let looks = (0..self.widths.len()).map(|look| {
            let here = if look == pair.look { seen.take() } else { None };
            here.unwrap_or(Seen::Same)
        });
        let looks = looks.collect();
        Ok(Compared::at_rest((pair.number, pair.facts()), looks))
    }

    pub fn compared(
        &self,
        (pictures, threads): (&Path, NonZeroUsize),
        begun_at: u64,
    ) -> Result<Run, Failure> {
        let compare = |pair: &Pair| self.compared_with(pair, pictures);
        let compared = in_batches(threads, &self.pairs, compare);
        let mut compared = compared.map_err(Failure::Stopped)??;
        compared.sort_by_key(|compared| compared.number);
        Ok(Run {
            scope: self.scope(),
            compared,
            begun_at,
        })
    }
}
