#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use miniz_oxide::inflate::decompress_to_vec;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::folder_of_a_test::{FolderOfATest, folder_of};
use crate::support::app::Answer;
use crate::support::command::{Ended, command, ended};
use crate::support::lent::{Lent, Nothing, Page};
use crate::support::told::Told;

pub const KEEP: &str = "ScreenRenderer.keep";

const NOTE: &str = ".screen.json";

#[derive(Deserialize)]
struct Kept {
    picture: String,
}

#[derive(Deserialize)]
pub struct Cause {
    pub code: i64,
    pub message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refused {
    id: u64,
    pub session_id: Option<String>,
    pub error: Cause,
}

#[derive(Deserialize)]
struct Note {
    name: String,
}

pub fn sum_of(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let digits = digest.iter().map(|byte| format!("{byte:02x}"));
    digits.collect()
}

pub fn params_of((folder, name): (&Path, &str)) -> String {
    let folder = serde_json::to_string(folder).unwrap();
    let name = serde_json::to_string(name).unwrap();
    format!(r#"{{"folder": {folder}, "name": {name}}}"#)
}

impl Lent {
    pub fn keep(&mut self, page: &Page, of: (&Path, &str)) -> String {
        self.ask::<Kept>(KEEP, &page.parts(&params_of(of))).picture
    }

    pub fn refused(&mut self, parts: &str) -> Refused {
        let id = self.say(KEEP, parts);
        let answer = self.hear_until(|heading| heading.id == Some(id));
        let refused = serde_json::from_str::<Refused>(&answer)
            .unwrap_or_else(|cause| panic!("{cause}: {answer}"));
        assert_eq!(refused.id, id);
        refused
    }

    pub fn page_of(&mut self, body: &str) -> Page {
        let page = self.empty_page();
        self.write_into(&page, body);
        page
    }

    pub fn write_into(&mut self, page: &Page, body: &str) {
        let text = String::from_utf8(Answer::page(body).body).unwrap();
        let text = serde_json::to_string(&text).unwrap();
        let expression =
            format!("document.open(); document.write({text}); document.close(); document.title");
        assert_eq!(self.told_by(page, &expression), "A page");
    }

    pub fn resize(&mut self, page: &Page, (width, scale): (u32, u32)) {
        let params = format!(
            r#"{{"width": {width}, "height": 600, "deviceScaleFactor": {scale}, "mobile": false}}"#
        );
        self.ask::<Nothing>("Emulation.setDeviceMetricsOverride", &page.parts(&params));
    }
}

pub fn files_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let entries = fs::read_dir(folder).unwrap();
    let paths = entries.map(|entry| entry.unwrap().path());
    let files = paths.filter(|path| path.is_file());
    files
        .map(|path| (path.clone(), fs::read(path).unwrap()))
        .collect()
}

fn stems_in(folder: &Path) -> BTreeMap<String, String> {
    let files = files_in(folder).into_iter();
    let screens = files.filter_map(|(path, text)| {
        let stem = path.to_str().unwrap().strip_suffix(NOTE)?.to_string();
        let note = serde_json::from_slice::<Note>(&text).unwrap();
        Some((note.name, stem))
    });
    screens.collect()
}

pub fn names_in(folder: &Path) -> Vec<String> {
    stems_in(folder).into_keys().collect()
}

pub fn file_of((folder, name): (&Path, &str), ending: &str) -> PathBuf {
    let stem = stems_in(folder).remove(name).unwrap();
    PathBuf::from(format!("{stem}.screen.{ending}"))
}

pub fn reading_of(of: (&Path, &str)) -> String {
    let deflated = fs::read(file_of(of, "elements")).unwrap();
    String::from_utf8(decompress_to_vec(&deflated).unwrap()).unwrap()
}

pub struct Folders {
    pub root: FolderOfATest,
}

impl Folders {
    pub fn of(name: &str) -> Self {
        Self {
            root: folder_of(name),
        }
    }

    pub fn of_bodies(name: &str, before: &[(&str, &str)], after: &[(&str, &str)]) -> Self {
        let folders = Self::of(name);
        let mut lent = Lent::beside(&folders.root);
        for (side, bodies) in [(folders.before(), before), (folders.after(), after)] {
            for (name, body) in bodies {
                let page = lent.page_of(body);
                lent.keep(&page, (&side, name));
            }
        }
        folders
    }

    pub fn before(&self) -> PathBuf {
        self.root.join("before")
    }

    pub fn after(&self) -> PathBuf {
        self.root.join("after")
    }

    pub fn out(&self) -> PathBuf {
        self.root.join("out")
    }

    pub fn comparing(&self) -> Command {
        let mut command = command(&["compare-kept"]);
        command.args([self.before(), self.after()]);
        command.arg("--out").arg(self.out());
        command
    }

    pub fn told(self) -> Told {
        let ended = ended(&mut self.comparing());
        assert_eq!(ended.status, Some(0), "{}", ended.complained);
        Told::read(self.root)
    }

    pub fn refused(&self) -> Ended {
        let ended = ended(&mut self.comparing());
        assert_eq!(ended.status, Some(1), "{}", ended.said);
        assert!(!self.out().exists());
        ended
    }
}
