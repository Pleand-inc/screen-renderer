use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use crate::elements::Sides;
use crate::engine::pipe::{self, Inbox, Incoming, Purpose, Start};
use crate::hover::HoversOfAScreen;
use crate::page::{self, Camera, Settings, answers_at};
use crate::request::{Request, Screen, host_of};
use crate::screen::{self, Build, Builds, Compared, Fault, Job, Reason, Seen, Studio, Unfit};

const MOST_PAGES_WITHOUT_A_PICTURE: usize = 10;

#[derive(Debug)]
pub enum Failure {
    AppGone(String),
    Screen(screen::Failure),
    Page(page::Failure),
    NoPictures { last: String },
    NotMade(PathBuf, io::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AppGone(origin) => write!(formatter, "nothing answers at {origin}"),
            Self::Screen(cause) => cause.fmt(formatter),
            Self::Page(cause) => cause.fmt(formatter),
            Self::NoPictures { last } => write!(
                formatter,
                "more than {MOST_PAGES_WITHOUT_A_PICTURE} pages gave no picture at their first load, the last of them `{last}`"
            ),
            Self::NotMade(path, cause) => {
                write!(formatter, "`{}` cannot be written: {cause}", path.display())
            }
        }
    }
}

#[derive(Clone)]
pub struct Plan {
    pub request: Request,
    pub program: PathBuf,
    pub engines: PathBuf,
    pub lock: PathBuf,
    pub pictures: PathBuf,
    pub without_a_sandbox: bool,
    pub patience: Duration,
    pub lanes: usize,
    pub begun_at: u64,
}

pub trait Work: Sync {
    type Done: Send;

    fn done(&self, studio: &mut Studio, job: &Job) -> Result<Self::Done, Fault>;

    fn without_a_picture(&self, studio: &Studio, of: (&Job, Build)) -> Self::Done;
}

pub struct Comparing;

pub struct HoveringAlone;

impl Work for Comparing {
    type Done = Compared;

    fn done(&self, studio: &mut Studio, job: &Job) -> Result<Compared, Fault> {
        studio.compare(job)
    }

    fn without_a_picture(&self, studio: &Studio, (job, build): (&Job, Build)) -> Compared {
        let unfit = Unfit {
            build: Builds::of(build),
            reason: Reason::NoPicture,
        };
        let looks = studio.looks.iter().map(|_| Seen::Unfit(vec![unfit]));
        Compared::at_rest((job.number, Sides::default()), looks.collect())
    }
}

impl Work for HoveringAlone {
    type Done = HoversOfAScreen;

    fn done(&self, studio: &mut Studio, job: &Job) -> Result<HoversOfAScreen, Fault> {
        studio.begin();
        studio.hovers_alone(job, Build::After)
    }

    fn without_a_picture(&self, studio: &Studio, (job, build): (&Job, Build)) -> HoversOfAScreen {
        let unfit = Unfit {
            build: Builds::of(build),
            reason: Reason::NoPicture,
        };
        HoversOfAScreen::unfit(job, (&studio.looks, unfit))
    }
}

enum Said<Done> {
    Done(usize, Done),
    NoPicture(String),
    Failed(Failure),
}

struct Report<Done> {
    lane: usize,
    said: Said<Done>,
}

struct Lane {
    jobs: Option<Sender<Job>>,
    inbox: Sender<Incoming>,
}

pub fn check_the_apps(request: &Request) -> Result<(), Failure> {
    let mut screens = request.screens.iter();
    let before = screens
        .any(|screen| screen.before)
        .then_some(&request.before);
    let mut screens = request.screens.iter();
    let after = screens.any(|screen| screen.after).then_some(&request.after);
    for origin in before.into_iter().chain(after) {
        if !answers_at(origin) {
            return Err(Failure::AppGone(origin.clone()));
        }
    }
    Ok(())
}

fn ends_the_run(failure: &screen::Failure) -> bool {
    match failure {
        screen::Failure::NotKept(_, _)
        | screen::Failure::Stopped(_)
        | screen::Failure::Page(
            page::Failure::AppGone(_)
            | page::Failure::Engine(
                pipe::Failure::Stopped
                | pipe::Failure::NotStarted(_)
                | pipe::Failure::EndedAtItsStart(_),
            ),
        ) => true,
        screen::Failure::Picture(_)
        | screen::Failure::Page(
            page::Failure::NoPage(_)
            | page::Failure::NotAPicture
            | page::Failure::Script(_)
            | page::Failure::Engine(
                pipe::Failure::Ended
                | pipe::Failure::NotTold(_)
                | pipe::Failure::Late
                | pipe::Failure::Refused(_)
                | pipe::Failure::NotUnderstood(_),
            ),
        ) => false,
    }
}

fn tried<W: Work>(
    work: &W,
    studio: &mut Studio,
    job: &Job,
) -> Result<Result<W::Done, Build>, Failure> {
    match work.done(studio, job) {
        Ok(done) => Ok(Ok(done)),
        Err(fault) if ends_the_run(&fault.failure) => Err(Failure::Screen(fault.failure)),
        Err(Fault { build, failure }) => {
            eprintln!("`{}` gave no picture: {failure}", job.screen.address);
            studio.camera.start_anew().map_err(Failure::Page)?;
            Ok(Err(build))
        }
    }
}

fn done_or_named<W: Work>(
    work: &W,
    (studio, job): (&mut Studio, &Job),
    say: impl Fn(Said<W::Done>),
) -> Result<W::Done, Failure> {
    if let Ok(done) = tried(work, studio, job)? {
        return Ok(done);
    }
    say(Said::NoPicture(job.screen.address.clone()));
    Ok(match tried(work, studio, job)? {
        Ok(done) => done,
        Err(build) => work.without_a_picture(studio, (job, build)),
    })
}

impl Plan {
    fn studio(&self, lane: usize, inbox: Inbox) -> Result<Studio, Failure> {
        let folder = self.engines.join(lane.to_string());
        fs::create_dir_all(&folder).map_err(|cause| Failure::NotMade(folder.clone(), cause))?;
        let hosts = [&self.request.before, &self.request.after];
        let hosts = hosts.into_iter().filter_map(|origin| host_of(origin));
        let settings = Settings {
            start: Start {
                purpose: Purpose::HoldingTheTime,
                program: self.program.clone(),
                hosts: hosts.map(str::to_string).collect(),
                without_a_sandbox: self.without_a_sandbox,
                lock: self.lock.clone(),
            },
            folder,
            patience: self.patience,
            begun_at: self.begun_at,
        };
        Ok(Studio {
            camera: Camera::started(settings, inbox).map_err(Failure::Page)?,
            origins: Sides {
                before: self.request.before.clone(),
                after: self.request.after.clone(),
            },
            looks: self.request.looks.clone(),
            pictures: self.pictures.clone(),
            heights: Vec::new(),
            second_loads: Vec::new(),
        })
    }

    fn serve<W: Work>(
        &self,
        (work, lane, inbox): (&W, usize, Inbox),
        (jobs, say): (Receiver<Job>, impl Fn(Said<W::Done>)),
    ) -> Result<(), Failure> {
        let mut studio = self.studio(lane, inbox)?;
        let mut served = Ok(());
        for job in jobs {
            match done_or_named(work, (&mut studio, &job), &say) {
                Ok(done) => say(Said::Done(job.number, done)),
                Err(failure) => {
                    served = Err(failure);
                    break;
                }
            }
        }
        let ended = studio.camera.end().map_err(Failure::Page);
        served.and(ended)
    }

    fn jobs(&self) -> Vec<Job> {
        let cookies_of = |name: &str| {
            let mut scenes = self.request.scenes.iter();
            let scene = scenes.find(|scene| scene.name == name);
            scene.map_or_default(|scene| scene.cookies.clone())
        };
        let screens = self.request.screens.iter().enumerate();
        let job = |(number, screen): (usize, &Screen)| Job {
            number,
            cookies: cookies_of(&screen.scene),
            screen: screen.clone(),
        };
        screens.map(job).collect()
    }

    pub fn carried_out<W: Work>(&self, work: &W) -> Result<Vec<W::Done>, Failure> {
        let mut jobs = self.jobs().into_iter();
        let (reports, heard) = channel();
        thread::scope(|scope| {
            let mut lanes = Vec::new();
            for (lane, first) in (0..self.lanes).zip(jobs.by_ref()) {
                let (sender, receiver) = channel();
                let (job_sender, job_receiver) = channel();
                let inbox = Inbox {
                    sender: sender.clone(),
                    receiver,
                };
                let mut started = Lane {
                    jobs: Some(job_sender),
                    inbox: sender,
                };
                started.hand(Some(first));
                lanes.push(started);
                let reports = reports.clone();
                scope.spawn(move || {
                    let say = |said| drop(reports.send(Report { lane, said }));
                    if let Err(failure) = self.serve((work, lane, inbox), (job_receiver, say)) {
                        say(Said::Failed(failure));
                    }
                });
            }
            drop(reports);
            gather(&heard, &mut lanes, jobs)
        })
    }
}

impl Lane {
    fn hand(&mut self, job: Option<Job>) {
        let is_handed = match (&self.jobs, job) {
            (Some(jobs), Some(job)) => jobs.send(job).is_ok(),
            (Some(_) | None, None) | (None, Some(_)) => false,
        };
        if !is_handed {
            self.jobs = None;
        }
    }

    fn stop(&mut self) {
        self.jobs = None;
        drop(self.inbox.send(Incoming::Stop));
    }
}

fn gather<Done>(
    heard: &Receiver<Report<Done>>,
    lanes: &mut [Lane],
    mut jobs: impl Iterator<Item = Job>,
) -> Result<Vec<Done>, Failure> {
    let mut gathered = Vec::new();
    let mut without_a_picture = 0;
    let mut failed = None;
    for Report { lane, said } in heard {
        let failure = match said {
            Said::Done(number, done) => {
                gathered.push((number, done));
                let next = if failed.is_none() { jobs.next() } else { None };
                if let Some(lane) = lanes.get_mut(lane) {
                    lane.hand(next);
                }
                continue;
            }
            Said::NoPicture(last) => {
                without_a_picture += 1;
                if without_a_picture <= MOST_PAGES_WITHOUT_A_PICTURE {
                    continue;
                }
                Failure::NoPictures { last }
            }
            Said::Failed(failure) => failure,
        };
        if failed.is_none() {
            failed = Some(failure);
            for lane in &mut *lanes {
                lane.stop();
            }
        }
    }
    gathered.sort_by_key(|(number, _)| *number);
    let gathered = gathered.into_iter().map(|(_, done)| done).collect();
    failed.map_or(Ok(gathered), Err)
}
