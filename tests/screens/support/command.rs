#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub struct Ended {
    pub status: Option<i32>,
    pub said: String,
    pub complained: String,
}

impl Ended {
    pub fn of(output: Output) -> Self {
        Self {
            status: output.status.code(),
            said: String::from_utf8(output.stdout).unwrap(),
            complained: String::from_utf8(output.stderr).unwrap(),
        }
    }
}

pub fn command(words: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_screen-renderer"));
    command.args(words).stdin(Stdio::null());
    command
}

pub fn comparing(folder: &Path, request: &str) -> Command {
    calling("compare", (folder, request))
}

pub fn hovering(folder: &Path, request: &str) -> Command {
    calling("hovers", (folder, request))
}

fn calling(call: &str, (folder, request): (&Path, &str)) -> Command {
    let path = folder.join("request.json");
    fs::write(&path, request).unwrap();
    let out = folder.join("out");
    let mut command = command(&[call, path.to_str().unwrap(), "--out", out.to_str().unwrap()]);
    if std::env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some() {
        command.arg("--no-sandbox");
    }
    command
}

pub fn ended(command: &mut Command) -> Ended {
    Ended::of(command.output().unwrap())
}

pub fn started(command: &mut Command) -> Child {
    command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

pub fn pids_of_the_engines_of(folder: &Path) -> Vec<String> {
    let found = Command::new("pgrep")
        .arg("-f")
        .arg(format!("user-data-dir={}/", folder.display()))
        .output()
        .unwrap();
    let pids = String::from_utf8(found.stdout).unwrap();
    pids.lines().map(str::to_string).collect()
}

pub fn wait_until(is_so: impl Fn() -> bool) -> bool {
    let limit = Instant::now() + Duration::from_secs(20);
    while Instant::now() < limit {
        if is_so() {
            return true;
        }
        thread::sleep(Duration::from_millis(20));
    }
    false
}

pub fn send(signal: &str, pid: &str) {
    let sent = Command::new("kill").args([signal, pid]).status().unwrap();
    assert!(sent.success());
}

pub fn unfinished_in(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    entries
        .filter(|path| path.to_str().unwrap().ends_with(".unfinished"))
        .collect()
}
