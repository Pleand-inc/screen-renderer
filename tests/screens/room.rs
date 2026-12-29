#![cfg(test)]

use std::env;
use std::fs;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::Command;
use std::thread;

use screen_renderer::{Comparison, Hovering, Room, compare, hovers};

use crate::support::app::{Answer, App};
use crate::support::command::{Ended, comparing, hovering, most_engines_started_in, started};
use crate::support::{Drawing, Trial, beside_other_runs, folder_of};

const ROOM_FOR_TWO: Room = Room {
    cores: NonZeroUsize::new(10).unwrap(),
    idle_cores: 1.5,
    free_bytes: 20_000_000_000,
};

fn app() -> App {
    App::that_answers(|_| Answer::page("<p>one</p>").after(500))
}

fn engines_of_a_comparison(name: &str, addresses: &[&str]) -> usize {
    let _beside = beside_other_runs();
    let folder = folder_of(name);
    let trial = Trial::of(app(), app()).on(addresses);
    let request = folder.join("request.json");
    fs::write(&request, trial.request()).unwrap();
    let comparison = Comparison {
        without_a_sandbox: env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some(),
        room: Some(ROOM_FOR_TWO),
        ..Comparison::of(request, folder.join("out"))
    };
    let run = thread::spawn(move || compare(&comparison).unwrap());
    let engines = most_engines_started_in(&folder, || run.is_finished());
    assert_eq!(run.join().unwrap().compared, addresses.len());
    engines
}

fn engines_of_a_drawing(name: &str, addresses: &[&str]) -> usize {
    let _beside = beside_other_runs();
    let folder = folder_of(name);
    let drawing = Drawing::of(app()).on(addresses);
    let request = folder.join("request.json");
    fs::write(&request, drawing.request()).unwrap();
    let settings = Hovering {
        without_a_sandbox: env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some(),
        room: Some(ROOM_FOR_TWO),
        ..Hovering::of(request, folder.join("out"))
    };
    let run = thread::spawn(move || hovers(&settings).unwrap());
    let engines = most_engines_started_in(&folder, || run.is_finished());
    assert_eq!(run.join().unwrap().drawn, addresses.len());
    engines
}

#[test]
fn a_run_starts_the_engines_that_there_is_room_for_and_none_without_a_screen() {
    let four = ["/1", "/2", "/3", "/4"];
    assert_eq!(engines_of_a_comparison("room-compare-four", &four), 2);
    assert_eq!(engines_of_a_comparison("room-compare-one", &["/1"]), 1);
    assert_eq!(engines_of_a_drawing("room-hovers-four", &four), 2);
    assert_eq!(engines_of_a_drawing("room-hovers-one", &["/1"]), 1);
}

fn line_and_engines_agree(folder: &Path, command: &mut Command) {
    let _beside = beside_other_runs();
    let cores = thread::available_parallelism().unwrap().get();
    let mut run = started(command);
    let engines = most_engines_started_in(folder, || run.try_wait().unwrap().is_some());
    let run = Ended::of(run.wait_with_output().unwrap());
    assert_eq!(run.status, Some(0), "{}", run.complained);
    let told = format!("engines at once: {engines}, for {cores} cores ");
    assert_eq!(
        (
            run.complained.contains("engines at once: "),
            run.complained.contains(&told)
        ),
        (engines < cores, engines < cores),
        "{engines} engines, {}",
        run.complained
    );
}

#[test]
fn each_command_tells_the_engines_that_it_started_when_they_are_fewer_than_the_cores() {
    let cores = thread::available_parallelism().unwrap().get();
    let addresses = (1..=cores)
        .map(|number| format!("/{number}"))
        .collect::<Vec<_>>();
    let addresses = addresses.iter().map(String::as_str).collect::<Vec<_>>();
    let folder = folder_of("line-of-compare");
    let trial = Trial::of(app(), app()).on(&addresses);
    line_and_engines_agree(&folder, &mut comparing(&folder, &trial.request()));
    let folder = folder_of("line-of-hovers");
    let drawing = Drawing::of(app()).on(&addresses);
    line_and_engines_agree(&folder, &mut hovering(&folder, &drawing.request()));
}
