#![cfg(test)]

use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::support::beside_other_runs;
use crate::support::command::{Ended, command, started};
use crate::support::told::{Picture, picture_in};

const LONGEST_WAIT_FOR_A_MESSAGE: Duration = Duration::from_mins(1);

pub const HOW_IT_IS_CALLED: &str =
    "screen-renderer engine --reach <host>... [--scale <scale>] [--no-sandbox]";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Heading {
    pub id: Option<u64>,
    pub method: Option<String>,
    session_id: Option<String>,
}

pub fn heading_of(message: &str) -> Heading {
    serde_json::from_str(message).unwrap_or_else(|cause| panic!("{cause}: {message}"))
}

#[derive(Deserialize)]
struct Answer<Content> {
    result: Content,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Made {
    target_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Attached {
    session_id: String,
}

#[derive(Deserialize)]
struct Evaluated {
    result: Value,
}

#[derive(Deserialize)]
struct Value {
    value: String,
}

#[derive(Deserialize)]
struct Noted {
    params: AttachedTarget,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttachedTarget {
    session_id: String,
    target_info: Target,
}

#[derive(Deserialize)]
struct Target {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct Screenshot {
    data: String,
}

#[derive(Deserialize)]
pub struct Nothing {}

pub fn lending(folder: &Path, hosts: &[&str]) -> Command {
    let mut command = command(&["engine"]);
    for host in hosts {
        command.args(["--reach", host]);
    }
    if env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some() {
        command.arg("--no-sandbox");
    }
    command.env("TMPDIR", folder).stdin(Stdio::piped());
    command
}

pub fn ended_while_the_input_is_open(command: &mut Command) -> Ended {
    let _beside = beside_other_runs();
    let mut call = started(command.stdin(Stdio::piped()));
    let input = call.stdin.take();
    let ended = Ended::of(call.wait_with_output().unwrap());
    drop(input);
    ended
}

pub struct Lent {
    pub call: Child,
    input: Option<ChildStdin>,
    output: Receiver<String>,
    pub heard: Vec<String>,
    asked: u64,
    _beside: File,
}

impl Lent {
    pub fn of(command: &mut Command) -> Self {
        let beside = beside_other_runs();
        let mut call = started(command);
        let lines = BufReader::new(call.stdout.take().unwrap()).lines();
        let (sender, output) = channel();
        thread::spawn(move || {
            for line in lines {
                sender.send(line.unwrap()).unwrap();
            }
        });
        Self {
            input: call.stdin.take(),
            call,
            output,
            heard: Vec::new(),
            asked: 0,
            _beside: beside,
        }
    }

    pub fn beside(folder: &Path) -> Self {
        Self::of(&mut lending(folder, &["127.0.0.1"]))
    }

    pub fn write(&mut self, text: &str) {
        let input = self.input.as_mut().unwrap();
        input.write_all(text.as_bytes()).unwrap();
    }

    pub fn hear_until(&mut self, is_awaited: impl Fn(&Heading) -> bool) -> String {
        loop {
            let message = self.output.recv_timeout(LONGEST_WAIT_FOR_A_MESSAGE);
            let message = message.unwrap();
            let heading = heading_of(&message);
            self.heard.push(message.clone());
            if is_awaited(&heading) {
                return message;
            }
        }
    }

    pub fn say(&mut self, method: &str, parts: &str) -> u64 {
        self.asked += 1;
        let id = self.asked;
        self.write(&format!(
            "{{\"id\": {id}, \"method\": \"{method}\"{parts}}}\n"
        ));
        id
    }

    pub fn ask<Content: DeserializeOwned>(&mut self, method: &str, parts: &str) -> Content {
        let id = self.say(method, parts);
        let answer = self.hear_until(|heading| heading.id == Some(id));
        serde_json::from_str::<Answer<Content>>(&answer)
            .unwrap_or_else(|cause| panic!("{cause}: {answer}"))
            .result
    }

    pub fn empty_page(&mut self) -> Page {
        let made = self.ask::<Made>(
            "Target.createTarget",
            r#", "params": {"url": "about:blank"}"#,
        );
        let target = made.target_id;
        let attached = self.ask::<Attached>(
            "Target.attachToTarget",
            &format!(r#", "params": {{"targetId": "{target}", "flatten": true}}"#),
        );
        let page = Page {
            session: attached.session_id,
        };
        self.ask::<Nothing>("Page.enable", &page.parts("{}"));
        page
    }

    pub fn page_at(&mut self, address: &str) -> Page {
        let page = self.empty_page();
        let params = format!(r#"{{"url": "{address}"}}"#);
        self.ask::<Nothing>("Page.navigate", &page.parts(&params));
        self.hear_until(|heading| {
            heading.method.as_deref() == Some("Page.loadEventFired")
                && heading.session_id.as_ref() == Some(&page.session)
        });
        page
    }

    pub fn evaluated(&mut self, parts: &str) -> String {
        self.ask::<Evaluated>("Runtime.evaluate", parts)
            .result
            .value
    }

    pub fn told_by(&mut self, page: &Page, expression: &str) -> String {
        self.evaluated(&page.that_evaluates(expression))
    }

    pub fn frames_of(&mut self, holder: &Page) -> Vec<Page> {
        let before = self.heard.len();
        self.ask::<Nothing>(
            "Target.setAutoAttach",
            &holder
                .parts(r#"{"autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true}"#),
        );
        self.told_by(holder, "''");
        let noted = self.heard[before..].iter().filter(|message| {
            let heading = heading_of(message);
            heading.method.as_deref() == Some("Target.attachedToTarget")
                && heading.session_id.as_ref() == Some(&holder.session)
        });
        let noted = noted.map(|message| serde_json::from_str::<Noted>(message).unwrap().params);
        noted
            .filter(|noted| noted.target_info.kind == "iframe")
            .map(|noted| Page {
                session: noted.session_id,
            })
            .collect()
    }

    pub fn picture_of(&mut self, page: &Page, folder: &Path) -> Picture {
        let taken = self.ask::<Screenshot>("Page.captureScreenshot", &page.parts("{}"));
        fs::write(folder.join("picture.txt"), taken.data).unwrap();
        let decoded = Command::new("base64")
            .arg("-d")
            .stdin(File::open(folder.join("picture.txt")).unwrap())
            .stdout(File::create(folder.join("picture.png")).unwrap())
            .status()
            .unwrap();
        assert!(decoded.success());
        picture_in(folder, "picture.png")
    }

    pub fn answers(&mut self) -> bool {
        self.ask::<Nothing>("Browser.getVersion", "");
        true
    }

    pub fn ended(mut self) -> Ended {
        drop(self.input.take());
        self.ended_by_itself()
    }

    pub fn ended_by_itself(mut self) -> Ended {
        let mut complained = String::new();
        let mut errors = self.call.stderr.take().unwrap();
        errors.read_to_string(&mut complained).unwrap();
        Ended {
            status: self.call.wait().unwrap().code(),
            said: self.output.iter().map(|line| line + "\n").collect(),
            complained,
        }
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        drop(self.input.take());
        self.call.wait().unwrap();
    }
}

pub struct Page {
    session: String,
}

impl Page {
    pub fn parts(&self, params: &str) -> String {
        let session = &self.session;
        format!(r#", "sessionId": "{session}", "params": {params}"#)
    }

    pub fn that_evaluates(&self, expression: &str) -> String {
        let expression = serde_json::to_string(expression).unwrap();
        self.parts(&format!(
            r#"{{"expression": {expression}, "awaitPromise": true, "returnByValue": true}}"#
        ))
    }
}
