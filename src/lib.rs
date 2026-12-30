mod batches;
mod elements;
mod engine;
mod folder_of_a_test;
mod hover;
mod kept;
mod lending;
mod materials;
mod page;
mod place;
mod points;
mod request;
mod room;
mod run;
mod screen;
mod sum;
mod unfinished;
mod words;

use std::fmt;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, SystemTimeError, UNIX_EPOCH};

use engine::archive::{self, installed_engine};
use kept::compared::{self, Folders};
use materials::files::{self, Folder};
use materials::hovers::{CountsOfOneBuild, RunOfOneBuild};
use materials::{Counts, Run, Scope};
use request::{Request, request_in, request_of_one_build_in};
use run::{Comparing, HoveringAlone, Plan, check_the_apps};
use unfinished::Unfinished;

pub use engine::archive::VERSION as VERSION_OF_THE_ENGINE;
pub use engine::pipe::Scale;
pub use lending::{Host, Lending};
pub use room::Room;

const NAME_OF_THE_MATERIALS: &str = "materials.json";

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
    Lending(lending::Failure),
    Kept(compared::Failure),
    Clock(SystemTimeError),
    NothingCompared { address: String, reason: String },
    NothingDrawn { address: String, reason: String },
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
            Self::Lending(cause) => cause.fmt(formatter),
            Self::Kept(cause) => cause.fmt(formatter),
            Self::Clock(cause) => write!(formatter, "the clock of the system is wrong: {cause}"),
            Self::NothingCompared { address, reason } => write!(
                formatter,
                "no screen could be compared, and the first of them is `{address}`: {reason}"
            ),
            Self::NothingDrawn { address, reason } => write!(
                formatter,
                "no screen could be drawn, and the first of them is `{address}`: {reason}"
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
    pub room: Option<Room>,
}

impl Comparison {
    #[must_use]
    pub fn of(request: PathBuf, out: PathBuf) -> Self {
        Self {
            request,
            out,
            without_a_sandbox: false,
            longest_wait: LONGEST_WAIT,
            room: None,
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

#[derive(Clone, Debug)]
pub struct ComparisonOfKept {
    pub before: PathBuf,
    pub after: PathBuf,
    pub out: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Hovering {
    pub request: PathBuf,
    pub out: PathBuf,
    pub without_a_sandbox: bool,
    pub longest_wait: Duration,
    pub room: Option<Room>,
}

impl Hovering {
    #[must_use]
    pub fn of(request: PathBuf, out: PathBuf) -> Self {
        Self {
            request,
            out,
            without_a_sandbox: false,
            longest_wait: LONGEST_WAIT,
            room: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HoverOutcome {
    pub drawn: usize,
    pub hovers: usize,
    pub not_hovered: usize,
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

pub fn lend(lending: &Lending) -> Result<(), Failure> {
    lending::lend(install()?, lending).map_err(Failure::Lending)
}

fn request_read(
    path: &Path,
    read: impl Fn(&str) -> Result<Request, request::Failure>,
) -> Result<Request, Failure> {
    let text = fs::read_to_string(path);
    let text = text.map_err(|cause| Failure::NotRead(path.to_path_buf(), cause))?;
    read(&text).map_err(Failure::Request)
}

fn finished_at<Done>(
    out: &Path,
    work: impl FnOnce(&Unfinished) -> Result<Done, Failure>,
) -> Result<Done, Failure> {
    check_that_it_is_free(out)?;
    let unfinished = Unfinished::beside(out).map_err(Failure::Unfinished)?;
    match work(&unfinished) {
        Ok(done) => {
            unfinished.finish().map_err(Failure::Unfinished)?;
            Ok(done)
        }
        Err(failure) => {
            unfinished.discard().map_err(Failure::Unfinished)?;
            Err(failure)
        }
    }
}

fn carried_out_in<Done>(
    out: &Path,
    (request, (without_a_sandbox, patience, room)): (Request, (bool, Duration, Option<Room>)),
    write: impl FnOnce(Plan, &Folder) -> Result<Done, Failure>,
) -> Result<Done, Failure> {
    finished_at(out, |unfinished| {
        check_the_apps(&request).map_err(Failure::Run)?;
        let room = room.unwrap_or_else(Room::now);
        if let Some(line) = room.line_when_it_is_short() {
            eprintln!("{line}");
        }
        let engines = room.engines();
        let folder = Folder::made_at(unfinished.result(), engines).map_err(Failure::Files)?;
        let plan = Plan {
            program: install()?,
            engines: unfinished.folder().join("engines"),
            lock: unfinished.lock(),
            pictures: folder.pictures(),
            without_a_sandbox,
            patience,
            lanes: engines.get(),
            begun_at: milliseconds_now()?,
            request,
        };
        write(plan, &folder)
    })
}

pub fn compare(comparison: &Comparison) -> Result<Outcome, Failure> {
    let request = request_read(&comparison.request, request_in)?;
    let settings = (
        comparison.without_a_sandbox,
        comparison.longest_wait,
        comparison.room,
    );
    let outcome = carried_out_in(&comparison.out, (request, settings), written)?;
    Ok(Outcome {
        materials: comparison.out.join(NAME_OF_THE_MATERIALS),
        ..outcome
    })
}

pub fn compare_kept(comparison: &ComparisonOfKept) -> Result<Outcome, Failure> {
    let ComparisonOfKept { before, after, out } = comparison;
    let outcome = finished_at(out, |unfinished| {
        let folders = Folders::read(before, after).map_err(Failure::Kept)?;
        let threads = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
        let folder = Folder::made_at(unfinished.result(), threads).map_err(Failure::Files)?;
        let run = folders.compared((&folder.pictures(), threads), milliseconds_now()?);
        let run = run.map_err(Failure::Kept)?;
        filled_with(&run, (&folder, &folders.engines()))
    })?;
    Ok(Outcome {
        materials: out.join(NAME_OF_THE_MATERIALS),
        ..outcome
    })
}

pub fn hovers(hovering: &Hovering) -> Result<HoverOutcome, Failure> {
    let request = request_read(&hovering.request, request_of_one_build_in)?;
    let settings = (
        hovering.without_a_sandbox,
        hovering.longest_wait,
        hovering.room,
    );
    let outcome = carried_out_in(&hovering.out, (request, settings), drawn)?;
    Ok(HoverOutcome {
        materials: hovering.out.join(NAME_OF_THE_MATERIALS),
        ..outcome
    })
}

fn drawn(plan: Plan, folder: &Folder) -> Result<HoverOutcome, Failure> {
    let run = RunOfOneBuild {
        drawn: plan.carried_out(&HoveringAlone).map_err(Failure::Run)?,
        begun_at: plan.begun_at,
        scope: Scope::of(plan.request),
    };
    if let Some(first) = run.first_when_none_was_drawn() {
        return Err(Failure::NothingDrawn {
            address: first.screen.address,
            reason: first.reason.to_string(),
        });
    }
    let materials = folder.filled_with_the_hovers(run.materials(VERSION_OF_THE_ENGINE));
    let materials = materials.map_err(Failure::Files)?;
    let CountsOfOneBuild {
        drawn,
        not_compared,
    } = run.counts();
    Ok(HoverOutcome {
        drawn,
        hovers: materials.hovers.len(),
        not_hovered: materials.not_hovered.len(),
        not_compared,
        materials: PathBuf::new(),
    })
}

fn written(plan: Plan, folder: &Folder) -> Result<Outcome, Failure> {
    let run = Run {
        compared: plan.carried_out(&Comparing).map_err(Failure::Run)?,
        begun_at: plan.begun_at,
        scope: Scope::of(plan.request),
    };
    if let Some(first) = run.first_when_none_was_compared() {
        return Err(Failure::NothingCompared {
            address: first.screen.address,
            reason: first.unfit.reason.to_string(),
        });
    }
    filled_with(&run, (folder, VERSION_OF_THE_ENGINE))
}

fn filled_with(run: &Run, (folder, engine): (&Folder, &str)) -> Result<Outcome, Failure> {
    let materials = folder.filled(run.materials(engine));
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
