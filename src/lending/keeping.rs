use std::fmt;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::elements::{Element, names_of_the_styles};
use crate::engine::archive::VERSION;
use crate::engine::base64::bytes_in;
use crate::engine::pipe::{Answer, Heading, Incoming, Question};
use crate::kept::{self, Taken, keep};
use crate::lending::Event;
use crate::page::calling_the_reader;
use crate::page::questions::{
    CaptureOfTheWindow, Evaluate, Evaluated, FrameTree, NewWorld, NoParams, Shot, World,
};

const METHOD: &str = "ScreenRenderer.keep";

const FIRST_ID: i64 = -1_000_000_000;

const LONGEST_KEEPING: Duration = Duration::from_mins(1);

const CODE_OF_WRONG_PARAMETERS: i64 = -32_602;

const CODE_OF_A_FAILURE: i64 = -32_000;

#[derive(Debug)]
enum Failure {
    Parameters(serde_json::Error),
    NoSession,
    Empty(String),
    OfAFrame,
    OtherPixels,
    Late,
    Ended,
    Refused(String),
    Script(String),
    NotUnderstood(serde_json::Error),
    NotAPicture,
    Kept(kept::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parameters(cause) => {
                write!(formatter, "the parameters cannot be used: {cause}")
            }
            Self::NoSession => formatter.write_str("no `sessionId` names the page to keep"),
            Self::Empty(name) => write!(formatter, "the parameter `{name}` is empty"),
            Self::OfAFrame => {
                formatter.write_str("the session is that of a frame, and only a page is kept")
            }
            Self::OtherPixels => formatter.write_str(
                "the page has another number of pixels for a CSS pixel than one, and only a page with one is kept",
            ),
            Self::Late => formatter.write_str("the page gave no answer in time"),
            Self::Ended => formatter.write_str("the call ended"),
            Self::Refused(cause) => write!(formatter, "the engine refused: {cause}"),
            Self::Script(cause) => write!(formatter, "the page cannot be read: {cause}"),
            Self::NotUnderstood(cause) => write!(
                formatter,
                "the engine gave another answer than expected: {cause}"
            ),
            Self::NotAPicture => formatter.write_str("the engine gave no picture that can be read"),
            Self::Kept(cause) => cause.fmt(formatter),
        }
    }
}

impl Failure {
    fn code(&self) -> i64 {
        match self {
            Self::Parameters(_) | Self::NoSession | Self::Empty(_) => CODE_OF_WRONG_PARAMETERS,
            Self::OfAFrame
            | Self::OtherPixels
            | Self::Late
            | Self::Ended
            | Self::Refused(_)
            | Self::Script(_)
            | Self::NotUnderstood(_)
            | Self::NotAPicture
            | Self::Kept(_) => CODE_OF_A_FAILURE,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Named {
    id: i64,
    method: String,
    session_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    folder: PathBuf,
    name: String,
}

#[derive(Deserialize)]
struct With {
    params: Params,
}

#[derive(Serialize)]
struct Picture {
    picture: String,
}

#[derive(Serialize)]
struct Told {
    code: i64,
    message: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Answered {
    id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Picture>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Told>,
}

#[derive(Deserialize)]
struct Read {
    title: String,
    address: String,
    has_one_pixel_for_each: bool,
    elements: Vec<Element>,
}

pub struct Order {
    named: Named,
    message: Vec<u8>,
}

impl Order {
    pub fn read(message: Vec<u8>) -> Result<Self, Vec<u8>> {
        let word = METHOD.as_bytes();
        if !message.windows(word.len()).any(|part| part == word) {
            return Err(message);
        }
        match serde_json::from_slice::<Named>(&message) {
            Ok(named) if named.method == METHOD => Ok(Self { named, message }),
            Ok(_) | Err(_) => Err(message),
        }
    }

    fn params(&self) -> Result<(String, Params), Failure> {
        let With { params } = serde_json::from_slice(&self.message).map_err(Failure::Parameters)?;
        if params.name.is_empty() {
            return Err(Failure::Empty("name".to_string()));
        }
        if params.folder == Path::new("") {
            return Err(Failure::Empty("folder".to_string()));
        }
        let session = self.named.session_id.clone().ok_or(Failure::NoSession)?;
        Ok((session, params))
    }
}

pub struct Keeper {
    pub engine: Sender<Event>,
    pub caller: Sender<Incoming>,
    pub number: i64,
}

impl Keeper {
    fn id(&self) -> i64 {
        FIRST_ID - self.number
    }

    fn ask<Content: DeserializeOwned>(
        &self,
        (session, deadline): (&str, Instant),
        (method, params): (&str, impl Serialize),
    ) -> Result<Content, Failure> {
        let (answer, answers) = channel();
        let id = self.id();
        let question = Question {
            id,
            method: method.to_string(),
            params,
            session_id: Some(session.to_string()),
        };
        let question = serde_json::to_vec(&question).map_err(Failure::NotUnderstood)?;
        let awaited = self.caller.send(Incoming::Awaited { id, answer });
        if awaited.is_err() || self.engine.send(Event::Asked(question)).is_err() {
            return Err(Failure::Ended);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        let text = answers.recv_timeout(left).map_err(|cause| match cause {
            RecvTimeoutError::Timeout => Failure::Late,
            RecvTimeoutError::Disconnected => Failure::Ended,
        })?;
        let heading = serde_json::from_slice::<Heading>(&text).map_err(Failure::NotUnderstood)?;
        if let Some(refusal) = heading.error {
            return Err(Failure::Refused(refusal.message));
        }
        let answer = serde_json::from_slice::<Answer<Content>>(&text);
        answer
            .map(|answer| answer.result)
            .map_err(Failure::NotUnderstood)
    }

    fn read(&self, of: (&str, Instant)) -> Result<Read, Failure> {
        let FrameTree { frame_tree } = self.ask(of, ("Page.getFrameTree", NoParams {}))?;
        if frame_tree.frame.parent_id.is_some() {
            return Err(Failure::OfAFrame);
        }
        let world = NewWorld {
            frame_id: frame_tree.frame.id,
            world_name: "screen-renderer".to_string(),
        };
        let world = self.ask::<World>(of, ("Page.createIsolatedWorld", world))?;
        let names = serde_json::to_string(&names_of_the_styles());
        let names = names.map_err(Failure::NotUnderstood)?;
        let evaluate = Evaluate {
            expression: calling_the_reader(&format!("screen({names})")),
            context_id: world.execution_context_id,
            await_promise: true,
            return_by_value: true,
        };
        let evaluated = self.ask::<Evaluated<Read>>(of, ("Runtime.evaluate", evaluate))?;
        if let Some(exception) = evaluated.exception_details {
            let thrown = exception.exception.and_then(|thrown| thrown.description);
            return Err(Failure::Script(thrown.unwrap_or(exception.text)));
        }
        let read = evaluated.result.and_then(|held| held.value);
        read.ok_or_else(|| Failure::Script("it gave nothing".to_string()))
    }

    fn kept(&self, order: &Order) -> Result<String, Failure> {
        let (session, params) = order.params()?;
        let of = (session.as_str(), Instant::now() + LONGEST_KEEPING);
        let read = self.read(of)?;
        if !read.has_one_pixel_for_each {
            return Err(Failure::OtherPixels);
        }
        let capture = CaptureOfTheWindow {
            format: "png".to_string(),
        };
        let Shot { data } = self.ask(of, ("Page.captureScreenshot", capture))?;
        let taken = Taken {
            name: params.name,
            address: read.address,
            title: read.title,
            picture: bytes_in(&data).ok_or(Failure::NotAPicture)?,
            elements: read.elements,
        };
        let mark = format!("{}-{}", process::id(), self.number);
        keep(&params.folder, (taken, VERSION), &mark).map_err(Failure::Kept)
    }

    pub fn carry_out(&self, order: &Order) {
        let (result, error) = match self.kept(order) {
            Ok(picture) => (Some(Picture { picture }), None),
            Err(failure) => (
                None,
                Some(Told {
                    code: failure.code(),
                    message: failure.to_string(),
                }),
            ),
        };
        let answered = Answered {
            id: order.named.id,
            session_id: order.named.session_id.clone(),
            result,
            error,
        };
        if let Ok(text) = serde_json::to_vec(&answered) {
            drop(self.caller.send(Incoming::OfTheTool { text }));
        }
    }
}
