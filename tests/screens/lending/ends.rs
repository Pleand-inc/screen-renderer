#![cfg(test)]

use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use crate::support::app::App;
use crate::support::command::{Ended, ended, pids_of_the_engines_of, send, started, wait_until};
use crate::support::engines::{VERSION, children_of, engine_that_runs};
use crate::support::lent::{Lent, ended_while_the_input_is_open, lending};
use crate::support::{beside_other_runs, folder_of};

fn is_without_an_engine(folder: &Path) -> bool {
    wait_until(|| pids_of_the_engines_of(folder).is_empty())
}

#[test]
fn an_input_that_ends_ends_the_engine_and_the_call_without_a_word() {
    let folder = folder_of("lent-input-ends");
    let mut lent = Lent::beside(&folder);
    assert!(lent.answers());
    assert_ne!(pids_of_the_engines_of(&folder), Vec::<String>::new());
    let ended = lent.ended();
    assert_eq!((ended.status, ended.complained.as_str()), (Some(0), ""));
    assert!(is_without_an_engine(&folder));
}

#[test]
fn an_input_that_ends_ends_the_call_of_a_caller_that_leaves_the_output_unread() {
    let _beside = beside_other_runs();
    let folder = folder_of("lent-unread");
    let mut call = started(&mut lending(&folder, &["127.0.0.1"]));
    let asked = "{\"id\": 1, \"method\": \"Browser.getVersion\"}\n".repeat(2000);
    let mut input = call.stdin.take().unwrap();
    input.write_all(asked.as_bytes()).unwrap();
    thread::sleep(Duration::from_secs(1));
    assert_eq!(call.try_wait().unwrap(), None);
    drop(input);
    let limit = Instant::now() + Duration::from_secs(20);
    while call.try_wait().unwrap().is_none() {
        assert!(Instant::now() < limit);
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(call.wait().unwrap().code(), Some(0));
}

#[test]
fn an_input_that_ends_waits_for_no_answer() {
    let folder = folder_of("lent-no-answer");
    let mut lent = Lent::beside(&folder);
    let page = lent.empty_page();
    let id = lent.say(
        "Runtime.evaluate",
        &page.that_evaluates("new Promise((tell) => setTimeout(() => tell('late'), 5000))"),
    );
    let closed = Instant::now();
    let ended = lent.ended();
    let late = closed.elapsed();
    assert_eq!(ended.status, Some(0), "{}", ended.complained);
    assert!(late < Duration::from_secs(2), "{late:?}");
    assert!(!ended.said.contains(&format!("\"id\":{id},")));
}

#[test]
fn an_input_that_is_closed_from_the_start_lets_the_engine_be_installed() {
    let folder = folder_of("lent-closed-input");
    let cache = folder.join("cache");
    let ended = ended(
        lending(&folder, &["127.0.0.1"])
            .env("SCREEN_RENDERER_CACHE", &cache)
            .stdin(Stdio::null()),
    );
    assert_eq!(ended.status, Some(0), "{}", ended.complained);
    let installed = cache
        .read_dir()
        .unwrap()
        .map(|one| one.unwrap().file_name());
    let installed = installed.collect::<Vec<_>>();
    assert!(
        installed.len() == 1 && installed[0].to_str().unwrap().starts_with(VERSION),
        "{installed:?}"
    );
}

fn assert_that_the_end_of_the_engine_ends_the_call(end: impl Fn(&mut Lent)) {
    let folder = folder_of("lent-engine-ends");
    let mut lent = Lent::beside(&folder);
    assert!(lent.answers());
    end(&mut lent);
    let ended = lent.ended_by_itself();
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("the engine ended"),
        "{}",
        ended.complained
    );
}

#[test]
fn an_engine_that_is_killed_or_told_to_close_ends_the_call_with_1() {
    assert_that_the_end_of_the_engine_ends_the_call(|lent| {
        let [engine] = &children_of(&[lent.call.id().to_string()])[..] else {
            panic!("not one engine")
        };
        send("-KILL", engine);
    });
    assert_that_the_end_of_the_engine_ends_the_call(|lent| {
        lent.say("Browser.close", "");
    });
}

#[test]
fn what_an_engine_said_before_it_ended_is_told() {
    let folder = folder_of("lent-engine-said");
    let cache = folder.join("cache");
    engine_that_runs(&cache, "echo 'no such library' >&2\nexit 1");
    let ended = ended_while_the_input_is_open(
        lending(&folder, &["127.0.0.1"]).env("SCREEN_RENDERER_CACHE", &cache),
    );
    assert_eq!((ended.status, ended.said.as_str()), (Some(1), ""));
    assert!(
        ended.complained.contains("the engine ended")
            && ended.complained.contains("no such library"),
        "{}",
        ended.complained
    );
    assert!(!ended.complained.contains("--no-sandbox"));
}

#[test]
fn a_caller_that_closes_the_output_ends_the_engine_and_the_call() {
    let _beside = beside_other_runs();
    let folder = folder_of("lent-closed-output");
    let mut call = started(&mut lending(&folder, &["127.0.0.1"]));
    drop(call.stdout.take());
    assert!(wait_until(|| !pids_of_the_engines_of(&folder).is_empty()));
    let mut input = call.stdin.take().unwrap();
    input
        .write_all(b"{\"id\": 1, \"method\": \"Browser.getVersion\"}\n")
        .unwrap();
    let ended = Ended::of(call.wait_with_output().unwrap());
    drop(input);
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("cannot be written"),
        "{}",
        ended.complained
    );
    assert!(is_without_an_engine(&folder));
}

#[test]
fn no_lent_engine_runs_on_after_any_end_of_the_call() {
    let app = App::of_pages(&[("/", "<p>a page</p>")]);
    for signal in ["", "-INT", "-TERM", "-HUP", "-KILL"] {
        let folder = folder_of("lent-ends");
        let mut lent = Lent::beside(&folder);
        lent.page_at(&app.origin);
        assert!(!pids_of_the_engines_of(&folder).is_empty(), "{signal}");
        let ended = if signal.is_empty() {
            lent.ended()
        } else {
            send(signal, &lent.call.id().to_string());
            lent.ended_by_itself()
        };
        assert!(is_without_an_engine(&folder), "{signal}");
        assert_eq!(ended.status == Some(0), signal.is_empty(), "{signal}");
    }
}
