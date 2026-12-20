#![cfg(test)]

use std::fs;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::support::app::{Answer, App};
use crate::support::command::{
    Ended, command, comparing, ended, hovering, pids_of_the_engines_of, send, started,
    unfinished_in, wait_until,
};
use crate::support::{Drawing, Trial, folder_of, that_writes};

const VERSION: &str = "159.0.8154.112";

fn installing(cache: &Path) -> Command {
    let mut command = command(&["install"]);
    command.env("SCREEN_RENDERER_CACHE", cache);
    command
}

fn engine_said_in(said: &str) -> PathBuf {
    let path = PathBuf::from(said.trim());
    assert!(path.is_file(), "{said}");
    path
}

#[test]
fn an_engine_is_installed_whole_after_two_that_were_cut_off_and_by_two_runs_at_once() {
    let cache = folder_of("install").join("cache");
    let has_unpacked = || {
        let unfinished = if cache.exists() {
            unfinished_in(&cache)
        } else {
            Vec::new()
        };
        unfinished.iter().any(|one| {
            fs::read_dir(one.join("result")).is_ok_and(|mut files| files.next().is_some())
        })
    };
    let has_begun = || cache.exists() && !unfinished_in(&cache).is_empty();
    for waits_for_the_files in [false, true] {
        let mut cut_off = started(&mut installing(&cache));
        assert!(wait_until(
            || has_begun() && (!waits_for_the_files || has_unpacked())
        ));
        cut_off.kill().unwrap();
        cut_off.wait().unwrap();
    }
    let both = [
        started(&mut installing(&cache)),
        started(&mut installing(&cache)),
    ];
    for run in both {
        let run = Ended::of(run.wait_with_output().unwrap());
        assert_eq!(run.status, Some(0), "{}", run.complained);
        assert!(
            run.complained.contains("downloading") && run.complained.contains(VERSION),
            "{}",
            run.complained
        );
        let version = Command::new(engine_said_in(&run.said))
            .arg("--version")
            .output()
            .unwrap();
        assert!(String::from_utf8(version.stdout).unwrap().contains(VERSION));
    }
    let again = ended(&mut installing(&cache));
    assert_eq!((again.status, again.complained.as_str()), (Some(0), ""));
    engine_said_in(&again.said);
    assert_eq!(fs::read_dir(&cache).unwrap().count(), 1);
    fs::remove_dir_all(cache).unwrap();
}

#[test]
fn a_comparison_downloads_the_engine_that_its_cache_does_not_hold() {
    let folder = folder_of("without-the-engine");
    let cache = folder.join("cache");
    fs::create_dir_all(cache.join("1.0.0.0-mac-arm64")).unwrap();
    let written = "<p id=said></p><script>navigator.userAgentData.getHighEntropyValues(['fullVersionList']).then((told) => { document.querySelector('#said').textContent = told.fullVersionList.map(({ version }) => version).join(' ') })</script>";
    let trial = Trial::of_bodies("<p>-</p>", written);
    let ended = ended(comparing(&folder, &trial.request()).env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(ended.status, Some(0), "{}", ended.complained);
    assert!(
        ended.complained.contains(&format!(
            "downloading the engine chrome-headless-shell {VERSION}"
        )),
        "{}",
        ended.complained
    );
    assert!(
        fs::read_to_string(folder.join("out/materials.json"))
            .unwrap()
            .contains(&format!("{VERSION}\""))
    );
    assert_eq!(fs::read_dir(&cache).unwrap().count(), 2);
    fs::remove_dir_all(cache).unwrap();
}

#[test]
fn a_screen_that_plays_a_sound_is_compared() {
    let body = "<p>sound</p><audio autoplay loop src='data:audio/wav;base64,UklGRiQAAABXQVZFZm10IBAAAAABAAEARKwAAIhYAQACABAAZGF0YQAAAAA='></audio><script>const sound = new AudioContext(); const tone = sound.createOscillator(); tone.connect(sound.destination); tone.start()</script>";
    assert_eq!(
        Trial::of_bodies(body, body)
            .told("sound")
            .materials
            .compared,
        1
    );
}

#[test]
fn each_load_starts_with_the_cookies_of_its_scene_and_empty_storage() {
    let counts = that_writes(
        "(() => { const cookie = document.cookie; const visits = Number(localStorage.visits ?? 0) + 1; localStorage.visits = visits; const of = (name) => Number(cookie.match(new RegExp(name + '=(\\\\d+)'))?.[1] ?? 0) + 1; document.cookie = 'visits=' + of('visits') + '; path=/'; return [of('visits'), visits, cookie].join(' ') })()",
    );
    let app = |word: &str| {
        App::of_pages(&[
            ("/one", &format!("{counts}<p>{word}</p>")),
            ("/two", &format!("{counts}<p>{word}</p>")),
        ])
    };
    let mut trial = Trial::of(
        App::of_pages(&[("/one", "<p>-</p>"), ("/two", "<p>-</p>")]),
        app("two"),
    )
    .on(&["/one", "/two"]);
    trial.scenes =
        r#"{ "name": "plain", "cookies": [{ "name": "of", "value": "scene" }] }"#.to_string();
    let told = trial.told("visits");
    let change = &told.materials.changes[0];
    assert_eq!((told.materials.changes.len(), change.screens), (1, 2));
    assert_eq!(told.materials.differs_at_each_load, []);
    assert!(
        change.texts.iter().any(|text| text.after == "1 1 of=scene"),
        "{:?}",
        change.texts
    );
}

#[test]
fn the_profile_of_the_engine_is_in_a_folder_of_the_run_that_is_gone_at_its_end() {
    let folder = folder_of("profile");
    let app = || App::that_answers(|_| Answer::page("<p>slow</p>").after(1500));
    let trial = Trial::of(app(), app());
    let run = started(&mut comparing(&folder, &trial.request()));
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    let [unfinished] = &unfinished_in(&folder)[..] else {
        panic!("none")
    };
    assert!(
        fs::read_dir(unfinished.join("engines/0/0/profile"))
            .unwrap()
            .count()
            > 0
    );
    let run = Ended::of(run.wait_with_output().unwrap());
    assert_eq!(run.status, Some(0), "{}", run.complained);
    let mut left = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<Vec<_>>();
    left.sort();
    assert_eq!(left, ["out", "request.json"]);
}

fn word_at(address: &str) -> TcpListener {
    let listener = TcpListener::bind(address).unwrap();
    listener.set_nonblocking(true).unwrap();
    listener
}

#[test]
fn another_host_is_not_asked_and_the_screen_is_compared() {
    let (address, name) = (word_at("[::1]:0"), word_at("127.0.0.1:0"));
    let ports = [&address, &name].map(|one| one.local_addr().unwrap().port());
    let body = format!(
        "<p>same</p><img src='http://[::1]:{}/picture' alt=''><script src='http://localhost:{}/script'></script><script src='http://example.com/script'></script>",
        ports[0], ports[1]
    );
    assert_eq!(
        Trial::of_bodies(&body, &body)
            .told("another-host")
            .materials
            .compared,
        1
    );
    assert!(address.accept().is_err() && name.accept().is_err());
}

#[test]
fn another_port_of_the_host_is_asked() {
    let other = App::that_answers(|_| Answer::text("from another port"));
    let body = format!(
        "<p>-</p><script>fetch('{}/word').then((answer) => answer.text()).then((word) => {{ document.querySelector('p').textContent = word }})</script>",
        other.origin
    );
    let told = Trial::of_bodies("<p>-</p>", &body).told("another-port");
    assert_eq!(
        told.materials.changes[0].texts[0].after,
        "from another port"
    );
}

fn children_of(pids: &[String]) -> Vec<String> {
    let listed = Command::new("pgrep")
        .args(["-P", &pids.join(",")])
        .output()
        .unwrap();
    let listed = String::from_utf8(listed.stdout).unwrap();
    listed.lines().map(str::to_string).collect()
}

fn connections_of(pids: &[String]) -> Vec<String> {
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

#[test]
fn the_engine_listens_on_no_port_and_connects_to_the_two_apps_alone() {
    let folder = folder_of("connections");
    let app = |name: &str| {
        let seen = folder.join(name);
        App::that_answers(move |_| {
            assert!(wait_until(|| seen.exists()));
            Answer::page("<p>seen</p>")
        })
    };
    let trial = Trial::of(app("before"), app("after")).on(&["/1", "/2", "/3", "/4"]);
    let apps = [
        ("before", &trial.before.origin),
        ("after", &trial.after.origin),
    ]
    .map(|(name, origin)| (folder.join(name), origin.replace("http://", "->")));
    let mut run = started(&mut comparing(&folder, &trial.request()));
    while run.try_wait().unwrap().is_none() {
        let pids = pids_of_the_engines_of(&folder);
        if pids.is_empty() {
            continue;
        }
        for one in connections_of(&[children_of(&pids), pids].concat()) {
            let of = apps.iter().find(|(_, app)| one.ends_with(app.as_str()));
            let (seen, _) = of.unwrap_or_else(|| panic!("{one}"));
            fs::write(seen, "").unwrap();
        }
        thread::sleep(Duration::from_millis(50));
    }
    assert!(run.wait().unwrap().success());
    assert!(apps.iter().all(|(seen, _)| seen.exists()));
}

#[cfg(target_os = "macos")]
fn what_appears_of(pids: &[String]) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/screens/what-appears.js");
    let listed = Command::new("osascript")
        .args(["-l", "JavaScript", script])
        .args(pids)
        .output()
        .unwrap();
    assert!(listed.status.success());
    String::from_utf8(listed.stdout).unwrap().trim().to_string()
}

#[cfg(target_os = "macos")]
#[test]
fn no_window_no_icon_in_the_dock_and_no_question_appears_while_pictures_are_taken() {
    let folder = folder_of("appears");
    let body = "<p>asks</p><script>
        navigator.geolocation.getCurrentPosition(() => {}, () => {});
        navigator.mediaDevices.getUserMedia({ audio: true, video: true }).catch(() => {});
        Notification.requestPermission();
        </script>";
    let app = || App::that_answers(move |_| Answer::page(body).after(1000));
    let trial = Trial::of(app(), app()).on(&["/1", "/2", "/3", "/4"]);
    let nothing = what_appears_of(&[]);
    let finder = Command::new("pgrep")
        .args(["-x", "Finder"])
        .output()
        .unwrap();
    let finder = String::from_utf8(finder.stdout).unwrap().trim().to_string();
    assert!(finder.is_empty() || what_appears_of(&[finder]).contains(" 1 "));
    let mut run = started(&mut comparing(&folder, &trial.request()));
    let mut looked = 0;
    while run.try_wait().unwrap().is_none() {
        let pids = pids_of_the_engines_of(&folder);
        if !pids.is_empty() {
            let pids = [children_of(&pids), pids].concat();
            assert_eq!(what_appears_of(&pids), nothing);
            looked += 1;
        }
    }
    assert!(run.wait().unwrap().success());
    assert!(looked > 1, "{looked}");
}

fn engine_that_runs(cache: &Path, script: &str) {
    let platform = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "mac-arm64",
        ("macos", _) => "mac-x64",
        (_, "aarch64") => "linux-arm64",
        (_, _) => "linux64",
    };
    let program = cache.join(format!(
        "{VERSION}-{platform}/chrome-headless-shell-{platform}/chrome-headless-shell"
    ));
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn both_calls_start_the_engine_without_its_sandbox_when_they_are_told_to() {
    let folder = folder_of("told-no-sandbox");
    let cache = folder.join("cache");
    engine_that_runs(&cache, "echo \"started with $*\" >&2\nexit 1");
    let comparison = Trial::of_bodies("<p>one</p>", "<p>two</p>").request();
    let drawing = Drawing::of_body("<p>one</p>").request();
    let started_without_a_sandbox = |mut command: Command| {
        command
            .arg("--no-sandbox")
            .env("SCREEN_RENDERER_CACHE", &cache);
        let ended = ended(&mut command);
        let started = ended
            .complained
            .lines()
            .find(|line| line.starts_with("started with"));
        assert!(
            started.is_some_and(|line| line.contains("--no-sandbox")),
            "{}",
            ended.complained
        );
    };
    started_without_a_sandbox(comparing(&folder, &comparison));
    started_without_a_sandbox(hovering(&folder, &drawing));
}

#[test]
fn an_engine_that_ends_at_its_start_is_told_with_what_it_said() {
    let folder = folder_of("no-sandbox");
    let cache = folder.join("cache");
    engine_that_runs(&cache, "echo 'No usable sandbox!' >&2\nexit 1");
    let trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    let ended = ended(comparing(&folder, &trial.request()).env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("No usable sandbox!")
            && ended.complained.contains("--no-sandbox"),
        "{}",
        ended.complained
    );
    assert!(!folder.join("out").exists());
}

#[test]
fn an_engine_that_is_killed_is_started_anew_and_its_screen_compared() {
    let folder = folder_of("killed-once");
    let app = |word: &'static str| {
        App::that_answers(move |_| Answer::page(&format!("<p>{word}</p>")).after(800))
    };
    let trial = Trial::of(app("one"), app("two")).on(&["/1", "/2"]);
    let run = started(&mut comparing(&folder, &trial.request()));
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    let out = folder.join("out");
    let first = pids_of_the_engines_of(&out).into_iter().next();
    assert_eq!(first, None);
    for pid in pids_of_the_engines_of(&folder) {
        let is_the_engine = Command::new("ps")
            .args(["-o", "ppid=", "-p", &pid])
            .output()
            .unwrap();
        if String::from_utf8(is_the_engine.stdout).unwrap().trim() == run.id().to_string() {
            send("-KILL", &pid);
        }
    }
    let run = Ended::of(run.wait_with_output().unwrap());
    assert_eq!(run.status, Some(0), "{}", run.complained);
    assert!(
        run.complained.contains("gave no picture: the engine ended"),
        "{}",
        run.complained
    );
    assert!(
        run.said.starts_with("2 compared, 1 changes"),
        "{}",
        run.said
    );
}

#[test]
fn a_screen_that_ends_each_engine_is_named_and_the_others_are_compared() {
    let folder = folder_of("ends-each");
    let of_the_run = folder.clone();
    let app = move |word: &'static str| {
        let of_the_run = of_the_run.clone();
        App::that_answers(move |asked| {
            if asked.path() == "/ends" {
                let pattern = format!("user-data-dir={}.*engines/0/", of_the_run.display());
                Command::new("pkill")
                    .args(["-KILL", "-f", &pattern])
                    .status()
                    .unwrap();
            }
            Answer::page(&format!("<p>{word}</p>"))
        })
    };
    let trial = Trial::of(app("one"), app("two")).on(&["/ends", "/word", "/other"]);
    let outcome = trial
        .tried_in(&folder)
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!((outcome.compared, outcome.not_compared), (2, 1));
    let told = fs::read_to_string(folder.join("out/materials.json")).unwrap();
    assert!(told.contains("noPicture"));
}
