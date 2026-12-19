use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use screen_renderer::{
    Comparison, HoverOutcome, Hovering, Outcome, VERSION_OF_THE_ENGINE, compare, hovers, install,
};

const HOW_IT_IS_CALLED: &str = "\
screen-renderer compare <request> --out <folder> [--no-sandbox]
screen-renderer hovers <request> --out <folder> [--no-sandbox]
screen-renderer install
screen-renderer --version";

enum Call {
    Compare(Comparison),
    Hovers(Hovering),
    Install,
    Version,
}

fn paths_in(words: &[String]) -> Option<(PathBuf, PathBuf, bool)> {
    let (mut request, mut out, mut without_a_sandbox) = (None, None, false);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--out" if out.is_none() => out = Some(PathBuf::from(words.next()?)),
            "--no-sandbox" => without_a_sandbox = true,
            _ if word.starts_with('-') || request.is_some() => return None,
            _ => request = Some(PathBuf::from(word)),
        }
    }
    Some((request?, out?, without_a_sandbox))
}

fn comparison_in(words: &[String]) -> Option<Comparison> {
    let (request, out, without_a_sandbox) = paths_in(words)?;
    Some(Comparison {
        without_a_sandbox,
        ..Comparison::of(request, out)
    })
}

fn hovering_in(words: &[String]) -> Option<Hovering> {
    let (request, out, without_a_sandbox) = paths_in(words)?;
    Some(Hovering {
        without_a_sandbox,
        ..Hovering::of(request, out)
    })
}

fn call_in(words: &[String]) -> Option<Call> {
    let (first, rest) = words.split_first()?;
    match first.as_str() {
        "compare" => comparison_in(rest).map(Call::Compare),
        "hovers" => hovering_in(rest).map(Call::Hovers),
        "install" if rest.is_empty() => Some(Call::Install),
        "--version" if rest.is_empty() => Some(Call::Version),
        _ => None,
    }
}

fn line_of_the_hovers(outcome: &HoverOutcome) -> String {
    let HoverOutcome {
        drawn,
        hovers,
        not_hovered,
        not_compared,
        materials,
    } = outcome;
    format!(
        "{drawn} drawn, {hovers} hovers, {not_hovered} not hovered, {not_compared} not compared\n{}",
        materials.display()
    )
}

fn line_of(outcome: &Outcome) -> String {
    let Outcome {
        compared,
        changes,
        new,
        gone,
        not_compared,
        materials,
    } = outcome;
    format!(
        "{compared} compared, {changes} changes, {new} new, {gone} gone, {not_compared} not compared\n{}",
        materials.display()
    )
}

fn main() -> ExitCode {
    let words = env::args().skip(1).collect::<Vec<_>>();
    let Some(call) = call_in(&words) else {
        eprintln!("{HOW_IT_IS_CALLED}");
        return ExitCode::from(2);
    };
    let answer = match call {
        Call::Compare(comparison) => compare(&comparison).map(|outcome| line_of(&outcome)),
        Call::Hovers(hovering) => hovers(&hovering).map(|outcome| line_of_the_hovers(&outcome)),
        Call::Install => install().map(|engine| engine.display().to_string()),
        Call::Version => Ok(format!(
            "screen-renderer {} ({})\nchrome-headless-shell {VERSION_OF_THE_ENGINE}",
            env!("CARGO_PKG_VERSION"),
            env!("SCREEN_RENDERER_COMMIT"),
        )),
    };
    match answer {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
