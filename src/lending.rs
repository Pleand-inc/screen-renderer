mod keeping;

use std::collections::BTreeMap;
use std::env;
use std::fmt;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::engine::pipe::{self, Engine, Heading, Inbox, Incoming, Purpose, Scale, Start};
use crate::unfinished::{self, Unfinished};
use keeping::{Keeper, Order};

const NAME_OF_THE_PROFILES: &str = "screen-renderer-engine";

const EACH_NAME_UNDER: &str = "*.";

const LONGEST_LAST_WRITE: Duration = Duration::from_secs(1);

const BETWEEN_LOOKS_AT_THE_LAST_WRITE: Duration = Duration::from_millis(5);

#[derive(Debug)]
pub enum Failure {
    Engine(pipe::Failure),
    EngineEnded(String),
    NotRead(io::Error),
    NotWritten(io::Error),
    Folder(unfinished::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine(cause) => cause.fmt(formatter),
            Self::EngineEnded(said) => {
                formatter.write_str("the engine ended before the input did.")?;
                if said.to_lowercase().contains("sandbox") {
                    formatter.write_str(
                        " Where the system gives it no sandbox, `--no-sandbox` starts it without one.",
                    )?;
                }
                if said.is_empty() {
                    formatter.write_str(" It said nothing")
                } else {
                    write!(formatter, " It said:\n{said}")
                }
            }
            Self::NotRead(cause) => write!(formatter, "the input cannot be read: {cause}"),
            Self::NotWritten(cause) => write!(
                formatter,
                "a message of the engine cannot be written: {cause}"
            ),
            Self::Folder(cause) => cause.fmt(formatter),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Host(String);

fn is_a_name_or_an_address(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_alphanumeric())
        && text
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || one == '.' || one == '-')
}

fn ends_as_a_name(text: &str) -> bool {
    let last_part = text.rsplit('.').next();
    last_part.is_some_and(|part| part.contains(|one: char| one.is_ascii_alphabetic()))
}

impl Host {
    #[must_use]
    pub fn named(text: &str) -> Option<Self> {
        let is_a_host = match text.strip_prefix(EACH_NAME_UNDER) {
            Some(name) => is_a_name_or_an_address(name) && ends_as_a_name(name),
            None => is_a_name_or_an_address(text),
        };
        is_a_host.then(|| Self(text.to_string()))
    }
}

#[derive(Clone, Debug)]
pub struct Lending {
    pub hosts: Vec<Host>,
    pub scale: Option<Scale>,
    pub without_a_sandbox: bool,
}

pub enum End {
    OfTheInput,
    OfTheEngine,
    NotRead(io::Error),
    NotWritten(io::Error),
}

pub enum Event {
    Asked(Vec<u8>),
    Ended(End),
}

fn next_in(from: &mut impl BufRead) -> Event {
    let mut line = Vec::new();
    if let Err(cause) = from.read_until(b'\n', &mut line) {
        return Event::Ended(End::NotRead(cause));
    }
    if line.pop() == Some(b'\n') {
        Event::Asked(line)
    } else {
        Event::Ended(End::OfTheInput)
    }
}

fn read_the_input(mut from: impl BufRead, events: &Sender<Event>) {
    loop {
        let event = next_in(&mut from);
        let is_the_last = matches!(event, Event::Ended(_));
        if events.send(event).is_err() || is_the_last {
            return;
        }
    }
}

#[derive(Default)]
struct Awaited {
    answers: BTreeMap<i64, Sender<Vec<u8>>>,
}

impl Awaited {
    fn taken_by(&mut self, text: &[u8]) -> Option<Sender<Vec<u8>>> {
        if self.answers.is_empty() {
            return None;
        }
        let heading = serde_json::from_slice::<Heading>(text).ok()?;
        self.answers.remove(&heading.id?)
    }
}

fn written_until_an_end(messages: &Receiver<Incoming>, mut to: impl Write) -> End {
    let mut awaited = Awaited::default();
    for incoming in messages {
        let mut text = match incoming {
            Incoming::Said { text, .. } => match awaited.taken_by(&text) {
                Some(answer) => {
                    drop(answer.send(text));
                    continue;
                }
                None => text,
            },
            Incoming::OfTheTool { text } => text,
            Incoming::Awaited { id, answer } => {
                awaited.answers.insert(id, answer);
                continue;
            }
            Incoming::Ended { .. } | Incoming::Stop => return End::OfTheEngine,
        };
        text.push(b'\n');
        if let Err(cause) = to.write_all(&text).and_then(|()| to.flush()) {
            return End::NotWritten(cause);
        }
    }
    End::OfTheEngine
}

struct Desk {
    events: Receiver<Event>,
    engine: Sender<Event>,
    caller: Sender<Incoming>,
}

impl Desk {
    fn keeper(&self, number: i64) -> Keeper {
        Keeper {
            engine: self.engine.clone(),
            caller: self.caller.clone(),
            number,
        }
    }

    fn served_until_an_end(&self, engine: &mut Engine) -> End {
        let mut kept = 0;
        for event in &self.events {
            let message = match event {
                Event::Asked(message) => message,
                Event::Ended(end) => return end,
            };
            match Order::read(message) {
                Ok(order) => {
                    kept += 1;
                    let keeper = self.keeper(kept);
                    thread::spawn(move || keeper.carry_out(&order));
                }
                Err(message) => {
                    if engine.tell(message).is_err() {
                        return End::OfTheEngine;
                    }
                }
            }
        }
        End::OfTheEngine
    }
}

fn let_the_last_messages_out(writer: &JoinHandle<()>) {
    let limit = Instant::now() + LONGEST_LAST_WRITE;
    while !writer.is_finished() && Instant::now() < limit {
        thread::sleep(BETWEEN_LOOKS_AT_THE_LAST_WRITE);
    }
}

fn lent_in(folder: &Unfinished, start: &Start) -> Result<(), Failure> {
    let (sender, receiver) = channel();
    let inbox = Inbox { sender, receiver };
    let mut engine = Engine::started(start, &folder.result(), &inbox).map_err(Failure::Engine)?;
    let (events, noted) = channel();
    let desk = Desk {
        events: noted,
        engine: events.clone(),
        caller: inbox.sender.clone(),
    };
    let ends = events.clone();
    let writer = thread::spawn(move || {
        let end = written_until_an_end(&inbox.receiver, io::stdout().lock());
        drop(ends.send(Event::Ended(end)));
    });
    thread::spawn(move || read_the_input(io::stdin().lock(), &events));
    let end = desk.served_until_an_end(&mut engine);
    engine.end().map_err(Failure::Engine)?;
    let_the_last_messages_out(&writer);
    match end {
        End::OfTheInput => Ok(()),
        End::OfTheEngine => Err(Failure::EngineEnded(engine.said())),
        End::NotRead(cause) => Err(Failure::NotRead(cause)),
        End::NotWritten(cause) => Err(Failure::NotWritten(cause)),
    }
}

pub fn lend(program: PathBuf, lending: &Lending) -> Result<(), Failure> {
    let profiles = env::temp_dir().join(NAME_OF_THE_PROFILES);
    let folder = Unfinished::beside(&profiles).map_err(Failure::Folder)?;
    let hosts = lending.hosts.iter().map(|Host(name)| name.clone());
    let scale = lending.scale.clone();
    let start = Start {
        purpose: Purpose::Lending { scale },
        program,
        hosts: hosts.collect(),
        without_a_sandbox: lending.without_a_sandbox,
        lock: folder.lock(),
    };
    let lent = lent_in(&folder, &start);
    let discarded = folder.discard().map_err(Failure::Folder);
    lent.and(discarded)
}

#[cfg(test)]
mod tests {
    use super::{End, Event, channel, read_the_input};

    #[test]
    fn a_line_without_its_end_at_the_end_of_the_input_is_no_message() {
        let (events, noted) = channel();
        read_the_input(&b"{\"id\": 1}\n{\"id\": 2}"[..], &events);
        drop(events);
        let [Event::Asked(first), Event::Ended(End::OfTheInput)] =
            &noted.iter().collect::<Vec<_>>()[..]
        else {
            panic!("another number of messages than one")
        };
        assert_eq!(first, b"{\"id\": 1}");
    }
}
