#![cfg(test)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

pub const VERSION: &str = "159.0.8154.112";

pub fn program_at(path: &Path, script: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

pub fn engine_that_runs(cache: &Path, script: &str) {
    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "mac-arm64",
        ("macos", _) => "mac-x64",
        (_, "aarch64") => "linux-arm64",
        (_, _) => "linux64",
    };
    let program = cache.join(format!(
        "{VERSION}-{platform}/chrome-headless-shell-{platform}/chrome-headless-shell"
    ));
    program_at(&program, script);
}

pub fn children_of(pids: &[String]) -> Vec<String> {
    let listed = Command::new("pgrep")
        .args(["-P", &pids.join(",")])
        .output()
        .unwrap();
    let listed = String::from_utf8(listed.stdout).unwrap();
    listed.lines().map(str::to_string).collect()
}

pub fn those_that_run_of(pids: &[String]) -> Vec<String> {
    let listed = Command::new("ps")
        .args(["-o", "pid=", "-p", &pids.join(",")])
        .output()
        .unwrap();
    let listed = String::from_utf8(listed.stdout).unwrap();
    listed.lines().map(str::to_string).collect()
}

pub fn connections_of(pids: &[String]) -> Vec<String> {
    let listed = Command::new("lsof")
        .args(["-nP", "-i", "-a", "-Fn", "-p", &pids.join(",")])
        .output()
        .unwrap();
    let names = String::from_utf8(listed.stdout).unwrap();
    names
        .lines()
        .filter_map(|line| line.strip_prefix('n'))
        .map(str::to_string)
        .collect()
}

#[cfg(target_os = "macos")]
pub fn what_appears_of(pids: &[String]) -> String {
    let script = concat!(env!("OUT_DIR"), "/what-appears.js");
    let listed = Command::new("osascript")
        .args(["-l", "JavaScript", script])
        .args(pids)
        .output()
        .unwrap();
    assert!(listed.status.success());
    String::from_utf8(listed.stdout).unwrap().trim().to_string()
}

#[cfg(target_os = "macos")]
pub fn the_finder_is_seen_in_the_dock() -> bool {
    let finder = Command::new("pgrep")
        .args(["-x", "Finder"])
        .output()
        .unwrap();
    let finder = String::from_utf8(finder.stdout).unwrap().trim().to_string();
    finder.is_empty() || what_appears_of(&[finder]).contains(" 1 ")
}
