use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use screen_renderer::{
    Comparison, ComparisonOfKept, Host, HoverOutcome, Hovering, Lending, Outcome, Scale,
    VERSION_OF_THE_ENGINE, compare, compare_kept, hovers, install, lend,
};

const HOW_IT_IS_CALLED: &str = "\
screen-renderer compare <request> --out <folder> [--no-sandbox]
screen-renderer compare-kept <before> <after> --out <folder>
screen-renderer hovers <request> --out <folder> [--no-sandbox]
screen-renderer engine --reach <host>... [--scale <scale>] [--no-sandbox]
screen-renderer install
screen-renderer --version

`--reach` is given once for each host, a name or an IP address of version 4 without a port.
`*.` before a name stands for each name under that name.
`--scale` is 1, 2 or 3: how many pixels a page has for each CSS pixel.
`<before>` and `<after>` are folders of screens that the message `ScreenRenderer.keep` of `engine` kept.";

enum Call {
    Compare(Comparison),
    CompareKept(ComparisonOfKept),
    Hovers(Hovering),
    Engine(Lending),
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

fn comparison_of_kept_in(words: &[String]) -> Option<ComparisonOfKept> {
    let (mut folders, mut out) = (Vec::new(), None);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--out" if out.is_none() => out = Some(PathBuf::from(words.next()?)),
            _ if word.starts_with('-') => return None,
            _ => folders.push(PathBuf::from(word)),
        }
    }
    let [before, after] = <[PathBuf; 2]>::try_from(folders).ok()?;
    Some(ComparisonOfKept {
        before,
        after,
        out: out?,
    })
}

fn hovering_in(words: &[String]) -> Option<Hovering> {
    let (request, out, without_a_sandbox) = paths_in(words)?;
    Some(Hovering {
        without_a_sandbox,
        ..Hovering::of(request, out)
    })
}

fn lending_in(words: &[String]) -> Option<Lending> {
    let (mut hosts, mut scale, mut without_a_sandbox) = (Vec::new(), None, false);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--reach" => hosts.push(Host::named(words.next()?)?),
            "--scale" if scale.is_none() => scale = Some(Scale::named(words.next()?)?),
            "--no-sandbox" => without_a_sandbox = true,
            _ => return None,
        }
    }
    if hosts.is_empty() {
        return None;
    }
    Some(Lending {
        hosts,
        scale,
        without_a_sandbox,
    })
}

fn call_in(words: &[String]) -> Option<Call> {
    let (first, rest) = words.split_first()?;
    match first.as_str() {
        "compare" => comparison_in(rest).map(Call::Compare),
        "compare-kept" => comparison_of_kept_in(rest).map(Call::CompareKept),
        "hovers" => hovering_in(rest).map(Call::Hovers),
        "engine" => lending_in(rest).map(Call::Engine),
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
        Call::Compare(comparison) => compare(&comparison).map(|outcome| Some(line_of(&outcome))),
        Call::CompareKept(comparison) => {
            compare_kept(&comparison).map(|outcome| Some(line_of(&outcome)))
        }
        Call::Hovers(hovering) => {
            hovers(&hovering).map(|outcome| Some(line_of_the_hovers(&outcome)))
        }
        Call::Engine(lending) => lend(&lending).map(|()| None),
        Call::Install => install().map(|engine| Some(engine.display().to_string())),
        Call::Version => Ok(Some(format!(
            "screen-renderer {} ({})\nchrome-headless-shell {VERSION_OF_THE_ENGINE}",
            env!("CARGO_PKG_VERSION"),
            env!("SCREEN_RENDERER_COMMIT"),
        ))),
    };
    match answer {
        Ok(text) => {
            if let Some(text) = text {
                println!("{text}");
            }
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}
