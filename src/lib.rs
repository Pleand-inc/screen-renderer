mod elements;
mod engine;
mod materials;
mod page;
mod place;
mod points;
mod request;
mod resting;
mod run;
mod screen;
mod unfinished;
mod words;

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

use engine::archive::{self, installed_engine};
use materials::files::{self, Folder};
use materials::{Counts, Run};
use request::request_in;
use run::{Plan, check_the_apps};
use unfinished::Unfinished;

pub use engine::archive::VERSION as VERSION_OF_THE_ENGINE;

const MOST_LANES: usize = 4;

const LONGEST_WAIT: Duration = Duration::from_mins(1);

#[derive(Debug)]
pub enum Failure {
    NotRead(PathBuf, io::Error),
    Request(request::Failure),
    Taken(PathBuf),
    Archive(archive::Failure),
    Unfinished(unfinished::Failure),
    Run(run::Failure),
    Files(files::Failure),
    Clock(SystemTimeError),
    NothingCompared { address: String, reason: String },
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRead(path, cause) => {
                write!(formatter, "`{}` cannot be read: {cause}", path.display())
            }
            Self::Request(cause) => cause.fmt(formatter),
            Self::Taken(path) => write!(
                formatter,
                "`{}` is there already and is no empty folder",
                path.display()
            ),
            Self::Archive(cause) => cause.fmt(formatter),
            Self::Unfinished(cause) => cause.fmt(formatter),
            Self::Run(cause) => cause.fmt(formatter),
            Self::Files(cause) => cause.fmt(formatter),
            Self::Clock(cause) => write!(formatter, "the clock of the system is wrong: {cause}"),
            Self::NothingCompared { address, reason } => write!(
                formatter,
                "no screen could be compared, and the first of them is `{address}`: {reason}"
            ),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Comparison {
    pub request: PathBuf,
    pub out: PathBuf,
    pub without_a_sandbox: bool,
    pub longest_wait: Duration,
}

impl Comparison {
    #[must_use]
    pub fn of(request: PathBuf, out: PathBuf) -> Self {
        Self {
            request,
            out,
            without_a_sandbox: false,
            longest_wait: LONGEST_WAIT,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Outcome {
    pub compared: usize,
    pub changes: usize,
    pub new: usize,
    pub gone: usize,
    pub not_compared: usize,
    pub materials: PathBuf,
}

fn check_that_it_is_free(out: &Path) -> Result<(), Failure> {
    let is_taken = match fs::read_dir(out) {
        Ok(mut entries) => entries.next().is_some(),
        Err(cause) => cause.kind() != io::ErrorKind::NotFound && out.exists(),
    };
    if is_taken {
        return Err(Failure::Taken(out.to_path_buf()));
    }
    Ok(())
}

fn milliseconds_now() -> Result<u64, Failure> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_err(Failure::Clock)?;
    Ok(now.as_secs() * 1000 + u64::from(now.subsec_millis()))
}

pub fn install() -> Result<PathBuf, Failure> {
    installed_engine().map_err(Failure::Archive)
}

pub fn compare(comparison: &Comparison) -> Result<Outcome, Failure> {
    let Comparison { request, out, .. } = comparison;
    let text = fs::read_to_string(request);
    let text = text.map_err(|cause| Failure::NotRead(request.clone(), cause))?;
    let request = request_in(&text).map_err(Failure::Request)?;
    check_that_it_is_free(out)?;
    let unfinished = Unfinished::beside(out).map_err(Failure::Unfinished)?;
    let plan = || {
        check_the_apps(&request).map_err(Failure::Run)?;
        let folder = Folder::made_at(unfinished.result()).map_err(Failure::Files)?;
        let cores = thread::available_parallelism().map_or(1, usize::from);
        let plan = Plan {
            program: install()?,
            engines: unfinished.folder().join("engines"),
            pictures: folder.pictures(),
            without_a_sandbox: comparison.without_a_sandbox,
            patience: comparison.longest_wait,
            lanes: cores.min(MOST_LANES),
            begun_at: milliseconds_now()?,
            request,
        };
        written(plan, &folder)
    };
    match plan() {
        Ok(outcome) => {
            unfinished.finish().map_err(Failure::Unfinished)?;
            Ok(Outcome {
                materials: out.join("materials.json"),
                ..outcome
            })
        }
        Err(failure) => {
            unfinished.discard().map_err(Failure::Unfinished)?;
            Err(failure)
        }
    }
}

fn written(plan: Plan, folder: &Folder) -> Result<Outcome, Failure> {
    let run = Run {
        compared: plan.carried_out().map_err(Failure::Run)?,
        begun_at: plan.begun_at,
        request: plan.request,
    };
    if let Some(first) = run.first_when_none_was_compared() {
        return Err(Failure::NothingCompared {
            address: first.screen.address,
            reason: first.unfit.reason.to_string(),
        });
    }
    let materials = folder.filled(run.materials(VERSION_OF_THE_ENGINE));
    let materials = materials.map_err(Failure::Files)?;
    let Counts {
        compared,
        new,
        gone,
        not_compared,
    } = run.counts();
    Ok(Outcome {
        compared,
        changes: materials.changes.len(),
        new,
        gone,
        not_compared,
        materials: PathBuf::new(),
    })
}
