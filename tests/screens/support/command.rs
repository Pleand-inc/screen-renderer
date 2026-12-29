#![cfg(test)]

use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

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
    let _beside = super::beside_other_runs();
    Ended::of(command.output().unwrap())
}

pub fn engine_that_notes_what_it_is_asked(folder: &Path) -> PathBuf {
    let installed = Ended::of(command(&["install"]).output().unwrap());
    let engine = PathBuf::from(installed.said.trim());
    let in_the_cache = engine.iter().rev().take(3).collect::<Vec<_>>();
    let cache = folder.join("cache");
    let program = in_the_cache
        .into_iter()
        .rev()
        .fold(cache.clone(), |path, part| path.join(part));
    let notes = folder.join("asked");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::create_dir_all(&notes).unwrap();
    fs::write(
        &program,
        format!(
            "#!/bin/sh\ntee \"{}/$$\" <&3 | \"{}\" \"$@\" 3<&0\n",
            notes.display(),
            engine.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    cache
}

pub fn asked_of_the_engine(folder: &Path) -> Vec<String> {
    let notes = fs::read_dir(folder.join("asked")).unwrap();
    let asked = notes.map(|note| {
        let text = fs::read(note.unwrap().path()).unwrap();
        let questions = text.split(|byte| *byte == 0).filter(|one| !one.is_empty());
        let methods = questions.map(|one| serde_json::from_slice::<Question>(one).unwrap().method);
        methods.collect::<Vec<_>>()
    });
    let mut loaded = asked.filter(|methods| methods.iter().any(|one| one == "Page.navigate"));
    let methods = loaded.next().unwrap();
    assert!(loaded.next().is_none());
    methods
}

#[derive(Deserialize)]
struct Question {
    method: String,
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

fn engines_started_in(folder: &Path) -> usize {
    let runs = unfinished_in(folder).into_iter();
    let started = runs.filter_map(|run| fs::read_dir(run.join("engines")).ok());
    started.map(Iterator::count).sum()
}

pub fn most_engines_started_in(folder: &Path, has_ended: impl FnMut() -> bool) -> usize {
    let mut has_ended = has_ended;
    let mut most = 0;
    while !has_ended() {
        most = most.max(engines_started_in(folder));
        thread::sleep(Duration::from_millis(20));
    }
    most
}

pub fn nothing_holds_what_is_left_in(folder: &Path) -> bool {
    let is_free = |left: &PathBuf| {
        let lock = File::open(left.join("lock"));
        lock.is_ok_and(|lock| lock.try_lock().is_ok())
    };
    unfinished_in(folder).iter().all(is_free)
}
