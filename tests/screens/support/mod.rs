#![cfg(test)]

pub mod app;
pub mod command;
pub mod engines;
pub mod kept;
pub mod lent;
pub mod told;

use std::env;
use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;

use screen_renderer::{Comparison, Failure, HoverOutcome, Hovering, Outcome, compare, hovers};

use crate::folder_of_a_test::FolderOfATest;
use crate::support::app::App;
use crate::support::told::{Drawn, Told};

pub use crate::folder_of_a_test::folder_of;

pub const WIDE: &str =
    r#"{ "name": "wide", "width": 1440, "height": 900, "touch": false, "scheme": "light" }"#;

pub const NARROW: &str =
    r#"{ "name": "narrow", "width": 360, "height": 900, "touch": false, "scheme": "light" }"#;

pub const WHAT_POINTS: &str = "['hover: hover', 'any-hover: hover', 'pointer: fine', 'any-pointer: fine', 'pointer: coarse', 'any-pointer: coarse'].filter(asked => matchMedia(`(${asked})`).matches).join(', ')";

pub const A_MOUSE_ALONE: &str = "hover: hover, any-hover: hover, pointer: fine, any-pointer: fine";

pub const A_TOUCH_SCREEN_ALONE: &str = "pointer: coarse, any-pointer: coarse";

pub struct Trial {
    pub before: App,
    pub after: App,
    pub looks: Vec<String>,
    pub scenes: String,
    pub screens: Vec<String>,
    pub longest_wait: Duration,
}

pub fn screen(address: &str, (scene, before, after): (&str, bool, bool)) -> String {
    format!(
        r#"{{ "address": "{address}", "scene": "{scene}", "before": {before}, "after": {after} }}"#
    )
}

pub fn hovered(screen: &str) -> String {
    let asked = screen.replacen(" }", r#", "hover": true }"#, 1);
    assert_ne!(asked, screen);
    asked
}

impl Trial {
    pub fn of(before: App, after: App) -> Self {
        Self {
            before,
            after,
            looks: vec![WIDE.to_string()],
            scenes: r#"{ "name": "plain", "cookies": [] }"#.to_string(),
            screens: vec![screen("/", ("plain", true, true))],
            longest_wait: Duration::from_mins(1),
        }
    }

    pub fn of_bodies(before: &str, after: &str) -> Self {
        Self::of(
            App::of_pages(&[("/", before)]),
            App::of_pages(&[("/", after)]),
        )
    }

    pub fn on(self, addresses: &[&str]) -> Self {
        let screens = addresses
            .iter()
            .map(|address| screen(address, ("plain", true, true)));
        Self {
            screens: screens.collect(),
            ..self
        }
    }

    pub fn in_looks(self, looks: &[&str]) -> Self {
        Self {
            looks: looks.iter().map(ToString::to_string).collect(),
            ..self
        }
    }

    pub fn with_hovers(self) -> Self {
        Self {
            screens: self.screens.iter().map(|one| hovered(one)).collect(),
            ..self
        }
    }

    pub fn request(&self) -> String {
        format!(
            r#"{{ "before": "{}", "after": "{}", "looks": [{}], "scenes": [{}], "screens": [{}] }}"#,
            self.before.origin,
            self.after.origin,
            self.looks.join(", "),
            self.scenes,
            self.screens.join(", ")
        )
    }

    pub fn tried_in(&self, folder: &Path) -> Result<Outcome, Failure> {
        let _beside = beside_other_runs();
        let request = folder.join("request.json");
        fs::write(&request, self.request()).unwrap();
        compare(&Comparison {
            longest_wait: self.longest_wait,
            without_a_sandbox: env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some(),
            ..Comparison::of(request, folder.join("out"))
        })
    }

    pub fn told(&self, name: &str) -> Told {
        let folder = folder_of(name);
        let outcome = self
            .tried_in(&folder)
            .unwrap_or_else(|failure| panic!("{failure}"));
        assert_eq!(outcome.materials, folder.join("out/materials.json"));
        Told::read(folder)
    }
}

pub struct Drawing {
    pub app: App,
    pub looks: Vec<String>,
    pub scenes: String,
    pub screens: Vec<String>,
}

pub fn screen_of_one_build(address: &str, scene: &str) -> String {
    format!(r#"{{ "address": "{address}", "scene": "{scene}" }}"#)
}

impl Drawing {
    pub fn of(app: App) -> Self {
        Self {
            app,
            looks: vec![WIDE.to_string()],
            scenes: r#"{ "name": "plain", "cookies": [] }"#.to_string(),
            screens: vec![screen_of_one_build("/", "plain")],
        }
    }

    pub fn of_body(body: &str) -> Self {
        Self::of(App::of_pages(&[("/", body)]))
    }

    pub fn on(self, addresses: &[&str]) -> Self {
        let screens = addresses
            .iter()
            .map(|address| screen_of_one_build(address, "plain"));
        Self {
            screens: screens.collect(),
            ..self
        }
    }

    pub fn in_looks(self, looks: &[&str]) -> Self {
        Self {
            looks: looks.iter().map(ToString::to_string).collect(),
            ..self
        }
    }

    pub fn request(&self) -> String {
        format!(
            r#"{{ "app": "{}", "looks": [{}], "scenes": [{}], "screens": [{}] }}"#,
            self.app.origin,
            self.looks.join(", "),
            self.scenes,
            self.screens.join(", ")
        )
    }

    pub fn tried_in(&self, folder: &Path) -> Result<HoverOutcome, Failure> {
        let _beside = beside_other_runs();
        self.run_in(folder)
    }

    fn run_in(&self, folder: &Path) -> Result<HoverOutcome, Failure> {
        let request = folder.join("request.json");
        fs::write(&request, self.request()).unwrap();
        hovers(&Hovering {
            without_a_sandbox: env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some(),
            ..Hovering::of(request, folder.join("out"))
        })
    }

    pub fn drawn(&self, name: &str) -> Drawn {
        drawn_by(folder_of(name), |folder| self.tried_in(folder))
    }

    pub fn drawn_without_other_runs(&self, name: &str) -> Drawn {
        let _alone = without_other_runs();
        drawn_by(folder_of(name), |folder| self.run_in(folder))
    }
}

fn drawn_by(folder: FolderOfATest, run: impl Fn(&Path) -> Result<HoverOutcome, Failure>) -> Drawn {
    let outcome = run(&folder).unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(outcome.materials, folder.join("out/materials.json"));
    Drawn::read(folder)
}

fn lock_of_the_runs() -> File {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("runs.lock");
    File::create(path).unwrap()
}

pub fn beside_other_runs() -> File {
    let lock = lock_of_the_runs();
    lock.lock_shared().unwrap();
    lock
}

fn without_other_runs() -> File {
    let lock = lock_of_the_runs();
    lock.lock().unwrap();
    lock
}

pub fn that_writes(words: &str) -> String {
    format!("<p id=said></p><script>document.querySelector('#said').textContent = {words}</script>")
}
