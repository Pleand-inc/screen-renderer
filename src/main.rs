use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use screen_renderer::{Comparison, Outcome, VERSION_OF_THE_ENGINE, compare, install};

const HOW_IT_IS_CALLED: &str = "\
screen-renderer compare <request> --out <folder> [--no-sandbox]
screen-renderer install
screen-renderer --version";

enum Call {
    Compare(Comparison),
    Install,
    Version,
}

fn comparison_in(words: &[String]) -> Option<Comparison> {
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
    Some(Comparison {
        without_a_sandbox,
        ..Comparison::of(request?, out?)
    })
}

fn call_in(words: &[String]) -> Option<Call> {
    let (first, rest) = words.split_first()?;
    match first.as_str() {
        "compare" => comparison_in(rest).map(Call::Compare),
        "install" if rest.is_empty() => Some(Call::Install),
        "--version" if rest.is_empty() => Some(Call::Version),
        _ => None,
    }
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
