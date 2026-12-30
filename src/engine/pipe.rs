use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Instant;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::engine::traffic::{Event, Traffic};

const GIVE_THE_ENGINE_ITS_PIPE_ITS_HOLD_AND_THE_FILE_OF_WHAT_IT_SAYS: &str =
    r#"said="$1"; shift; exec "$0" "$@" 3<&0 4>&1 </dev/null >&2 2>"$said""#;

const FLAGS: [&str; 16] = [
    "--remote-debugging-pipe",
    "--no-first-run",
    "--hide-scrollbars",
    "--mute-audio",
    "--force-color-profile=srgb",
    "--disable-lcd-text",
    "--font-render-hinting=none",
    "--disable-partial-raster",
    "--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4",
    "--disable-background-networking",
    "--disable-background-timer-throttling",
    "--disable-backgrounding-occluded-windows",
    "--disable-renderer-backgrounding",
    "--disable-component-update",
    "--disable-default-apps",
    "--disable-sync",
];

const SCALES: [&str; 3] = ["1", "2", "3"];

#[derive(Debug)]
pub enum Failure {
    NotStarted(io::Error),
    EndedAtItsStart(String),
    Ended,
    NotTold(io::Error),
    Late,
    Stopped,
    Refused(String),
    NotUnderstood(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(cause) => write!(formatter, "the engine cannot be started: {cause}"),
            Self::EndedAtItsStart(said) => write!(
                formatter,
                "the engine ended at its start. Where the system gives it no sandbox, `--no-sandbox` starts it without one. It said:\n{said}"
            ),
            Self::Ended => formatter.write_str("the engine ended"),
            Self::NotTold(cause) => write!(formatter, "the engine hears nothing: {cause}"),
            Self::Late => formatter.write_str("the engine gave no answer in time"),
            Self::Stopped => formatter.write_str("the run was stopped"),
            Self::Refused(cause) => write!(formatter, "the engine refused: {cause}"),
            Self::NotUnderstood(cause) => {
                write!(
                    formatter,
                    "the engine gave another answer than expected: {cause}"
                )
            }
        }
    }
}

pub enum Incoming {
    Said { engine: u32, text: Vec<u8> },
    Ended { engine: u32 },
    Awaited { id: i64, answer: Sender<Vec<u8>> },
    OfTheTool { text: Vec<u8> },
    Stop,
}

#[derive(Clone, Debug)]
pub struct Scale(String);

impl Scale {
    #[must_use]
    pub fn named(text: &str) -> Option<Self> {
        SCALES.contains(&text).then(|| Self(text.to_string()))
    }
}

pub enum Purpose {
    HoldingTheTime,
    Lending { scale: Option<Scale> },
}

impl Purpose {
    fn flags(&self) -> Vec<String> {
        match self {
            Self::HoldingTheTime => vec!["--run-all-compositor-stages-before-draw".to_string()],
            Self::Lending { scale } => {
                let mut flags = vec!["--site-per-process".to_string()];
                if let Some(Scale(named)) = scale {
                    flags.push(format!("--force-device-scale-factor={named}"));
                }
                flags
            }
        }
    }
}

pub struct Start {
    pub purpose: Purpose,
    pub program: PathBuf,
    pub hosts: Vec<String>,
    pub without_a_sandbox: bool,
    pub lock: PathBuf,
}

impl Start {
    fn flags(&self, profile: &Path) -> Vec<String> {
        let reached = self.hosts.iter().map(|host| format!(", EXCLUDE {host}"));
        let rules = format!("MAP * ^NOTFOUND{}", reached.collect::<String>());
        let mut flags = FLAGS.map(str::to_string).to_vec();
        flags.extend(self.purpose.flags());
        flags.push(format!("--user-data-dir={}", profile.display()));
        flags.push(format!("--host-resolver-rules={rules}"));
        if self.without_a_sandbox {
            flags.push("--no-sandbox".to_string());
        }
        flags
    }
}

pub struct Inbox {
    pub sender: Sender<Incoming>,
    pub receiver: Receiver<Incoming>,
}

pub struct Engine {
    child: Child,
    said: PathBuf,
    number: u32,
    asked: i64,
    traffic: BTreeMap<String, Traffic>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question<Params> {
    pub id: i64,
    pub method: String,
    pub params: Params,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Deserialize)]
pub struct Refusal {
    pub message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Heading {
    pub id: Option<i64>,
    session_id: Option<String>,
    pub error: Option<Refusal>,
}

#[derive(Deserialize)]
pub struct Answer<Content> {
    pub result: Content,
}

#[derive(Deserialize)]
pub struct Nothing {}

#[derive(Serialize)]
struct Dialog {
    accept: bool,
}

fn hand_on(from: ChildStdout, engine: u32, sender: &Sender<Incoming>) {
    let mut from = BufReader::new(from);
    loop {
        let mut text = Vec::new();
        let is_whole = from.read_until(0, &mut text).is_ok() && text.pop() == Some(0);
        let incoming = if is_whole {
            Incoming::Said { engine, text }
        } else {
            Incoming::Ended { engine }
        };
        if sender.send(incoming).is_err() || !is_whole {
            return;
        }
    }
}

fn number_of_the_next(folder: &Path) -> io::Result<u32> {
    let mut number = 0;
    for entry in fs::read_dir(folder)? {
        entry?;
        number += 1;
    }
    Ok(number)
}

impl Engine {
    pub fn started(start: &Start, folder: &Path, inbox: &Inbox) -> Result<Self, Failure> {
        let number = number_of_the_next(folder).map_err(Failure::NotStarted)?;
        let folder = folder.join(number.to_string());
        fs::create_dir(&folder).map_err(Failure::NotStarted)?;
        let said = folder.join("said");
        let hold = File::open(&start.lock).map_err(Failure::NotStarted)?;
        hold.lock_shared().map_err(Failure::NotStarted)?;
        let mut child = Command::new("/bin/sh")
            .args([
                "-c",
                GIVE_THE_ENGINE_ITS_PIPE_ITS_HOLD_AND_THE_FILE_OF_WHAT_IT_SAYS,
            ])
            .arg(&start.program)
            .arg(&said)
            .args(start.flags(&folder.join("profile")))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(hold)
            .spawn()
            .map_err(Failure::NotStarted)?;
        if let Some(from) = child.stdout.take() {
            let sender = inbox.sender.clone();
            thread::spawn(move || hand_on(from, number, &sender));
        }
        Ok(Self {
            child,
            said,
            number,
            asked: 0,
            traffic: BTreeMap::new(),
        })
    }

    pub fn said(&self) -> String {
        match fs::read_to_string(&self.said) {
            Ok(said) => said.trim().to_string(),
            Err(cause) => format!("what it said cannot be read: {cause}"),
        }
    }

    pub fn end(&mut self) -> Result<(), Failure> {
        self.child.kill().map_err(Failure::NotStarted)?;
        self.child.wait().map_err(Failure::NotStarted)?;
        Ok(())
    }

    pub fn traffic_of(&mut self, session: &str) -> &mut Traffic {
        self.traffic.entry(session.to_string()).or_default()
    }

    pub fn forget(&mut self, session: &str) {
        self.traffic.remove(session);
    }

    pub fn tell(&mut self, mut message: Vec<u8>) -> Result<(), Failure> {
        message.push(0);
        let to = self.child.stdin.as_mut().ok_or(Failure::Ended)?;
        to.write_all(&message).map_err(Failure::NotTold)
    }

    fn send(&mut self, question: &impl Serialize) -> Result<(), Failure> {
        self.tell(serde_json::to_vec(question).map_err(Failure::NotUnderstood)?)
    }
}

pub struct Line {
    pub engine: Engine,
    pub inbox: Inbox,
}

impl Line {
    pub fn hear_until(&mut self, deadline: Instant) -> Result<Vec<u8>, Failure> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.inbox.receiver.recv_timeout(left) {
                Ok(Incoming::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(Failure::Stopped);
                }
                Err(RecvTimeoutError::Timeout) => return Err(Failure::Late),
                Ok(Incoming::Said { engine, text }) if engine == self.engine.number => {
                    self.note(&text)?;
                    return Ok(text);
                }
                Ok(Incoming::Ended { engine }) if engine == self.engine.number => {
                    return Err(Failure::Ended);
                }
                Ok(
                    Incoming::Said { .. }
                    | Incoming::Ended { .. }
                    | Incoming::Awaited { .. }
                    | Incoming::OfTheTool { .. },
                ) => {}
            }
        }
    }

    pub fn wait_until(&mut self, moment: Instant) -> Result<(), Failure> {
        loop {
            match self.hear_until(moment) {
                Ok(_) => {}
                Err(Failure::Late) => return Ok(()),
                Err(failure) => return Err(failure),
            }
        }
    }

    fn note(&mut self, text: &[u8]) -> Result<(), Failure> {
        let Some((session, event)) = Event::read(text).map_err(Failure::NotUnderstood)? else {
            return Ok(());
        };
        if matches!(event, Event::DialogOpened) {
            self.engine.asked += 1;
            let question = Question {
                id: self.engine.asked,
                method: "Page.handleJavaScriptDialog".to_string(),
                params: Dialog { accept: false },
                session_id: Some(session),
            };
            return self.engine.send(&question);
        }
        self.engine.traffic_of(&session).note(event);
        Ok(())
    }
}

pub struct Asking {
    pub method: String,
    pub session: Option<String>,
    pub deadline: Instant,
}

impl Line {
    pub fn ask<Content: DeserializeOwned>(
        &mut self,
        asking: &Asking,
        params: impl Serialize,
    ) -> Result<Content, Failure> {
        self.engine.asked += 1;
        let id = self.engine.asked;
        self.engine.send(&Question {
            id,
            method: asking.method.clone(),
            params,
            session_id: asking.session.clone(),
        })?;
        loop {
            let text = self.hear_until(asking.deadline)?;
            let heading =
                serde_json::from_slice::<Heading>(&text).map_err(Failure::NotUnderstood)?;
            if heading.id != Some(id) || heading.session_id != asking.session {
                continue;
            }
            if let Some(refusal) = heading.error {
                return Err(Failure::Refused(refusal.message));
            }
            let answer = serde_json::from_slice::<Answer<Content>>(&text);
            return answer
                .map(|answer| answer.result)
                .map_err(Failure::NotUnderstood);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use super::{Engine, File, Inbox, Instant, Path, PathBuf, Purpose, Scale, Start, fs};
    use crate::folder_of_a_test::folder_of;

    #[test]
    fn an_engine_that_goes_on_when_its_pipe_is_closed_is_ended_at_once() {
        let folder = folder_of("goes-on");
        let program = folder.join("engine");
        fs::write(&program, "#!/bin/sh\nexec sleep 60\n").unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        let lock = folder.join("lock");
        File::create(&lock).unwrap();
        let engines = folder.join("engines");
        fs::create_dir(&engines).unwrap();
        let start = Start {
            purpose: Purpose::HoldingTheTime,
            program,
            hosts: Vec::new(),
            without_a_sandbox: false,
            lock,
        };
        let (sender, receiver) = channel();
        let mut engine = Engine::started(&start, &engines, &Inbox { sender, receiver }).unwrap();
        let begun = Instant::now();
        engine.end().unwrap();
        assert!(begun.elapsed() < Duration::from_secs(2));
        assert!(engine.child.try_wait().unwrap().is_some());
    }

    fn flags_for(purpose: Purpose) -> Vec<String> {
        let start = Start {
            purpose,
            program: PathBuf::new(),
            hosts: vec!["127.0.0.1".to_string()],
            without_a_sandbox: false,
            lock: PathBuf::new(),
        };
        start.flags(Path::new("/profile"))
    }

    fn only_in(these: &[String], others: &[String]) -> Vec<String> {
        let only = these.iter().filter(|flag| !others.contains(flag));
        only.cloned().collect()
    }

    #[test]
    fn a_start_that_holds_the_time_and_a_lending_differ_in_one_flag_each() {
        let held = flags_for(Purpose::HoldingTheTime);
        let lent = flags_for(Purpose::Lending { scale: None });
        assert_eq!(
            only_in(&held, &lent),
            ["--run-all-compositor-stages-before-draw"]
        );
        assert_eq!(only_in(&lent, &held), ["--site-per-process"]);
        let scale = Scale::named("2");
        let scaled = flags_for(Purpose::Lending { scale });
        assert_eq!(only_in(&scaled, &lent), ["--force-device-scale-factor=2"]);
    }

    #[test]
    fn the_engine_is_started_without_its_sandbox_only_when_it_is_asked_for() {
        let mut start = Start {
            purpose: Purpose::HoldingTheTime,
            program: PathBuf::new(),
            hosts: vec!["127.0.0.1".to_string(), "localhost".to_string()],
            without_a_sandbox: false,
            lock: PathBuf::new(),
        };
        let flags = start.flags(Path::new("/profile"));
        assert!(!flags.contains(&"--no-sandbox".to_string()));
        for flag in [
            "--disable-partial-raster",
            "--mute-audio",
            "--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4",
            "--run-all-compositor-stages-before-draw",
            "--user-data-dir=/profile",
            "--host-resolver-rules=MAP * ^NOTFOUND, EXCLUDE 127.0.0.1, EXCLUDE localhost",
        ] {
            assert!(flags.contains(&flag.to_string()), "{flag}");
        }
        start.without_a_sandbox = true;
        assert!(
            start
                .flags(Path::new("/profile"))
                .contains(&"--no-sandbox".to_string())
        );
    }
}
