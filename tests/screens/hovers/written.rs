#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::support::app::App;
use crate::support::{Drawing, NARROW, Trial, WIDE, hovered, screen};

const BOXES: &str = "<style>body { padding: 40px } a, button, summary { all: unset; display: block; margin-bottom: 24px; width: var(--width); height: 40px; background: var(--rest) } a:hover, button:hover, summary:hover { background: var(--hover) }</style>";

fn pressable(tag: &str, (width, rest, hover): (u32, &str, &str)) -> String {
    let style = format!("--width: {width}px; --rest: {rest}; --hover: {hover}");
    match tag {
        "a" => format!("<a href=/x style='{style}'></a>"),
        "summary" => format!("<details><summary style='{style}'></summary></details>"),
        _ => format!("<{tag} style='{style}'></{tag}>"),
    }
}

fn page(elements: &[String]) -> String {
    format!("{BOXES}{}", elements.concat())
}

fn numbers_and_files(drawing: &Drawing, name: &str) -> Vec<(usize, String, Vec<String>)> {
    let drawn = drawing.drawn(name);
    let hovers = drawn.materials.hovers.iter();
    let told = hovers.map(|hover| {
        let files = [
            &hover.cuts.rest,
            &hover.cuts.hover,
            &hover.pictures.rest,
            &hover.pictures.hover,
        ];
        let files = files.map(ToString::to_string);
        (hover.number, hover.element.tag.clone(), files.to_vec())
    });
    told.collect()
}

fn files_of(number: usize) -> Vec<String> {
    [
        format!("cuts/hover-{number}-rest.png"),
        format!("cuts/hover-{number}-hover.png"),
        format!("pictures/hover-{number}-rest.png"),
        format!("pictures/hover-{number}-hover.png"),
    ]
    .to_vec()
}

#[test]
fn the_hovers_of_three_screens_are_numbered_by_screen_then_by_page_and_their_files_hold_the_numbers()
 {
    let link = pressable("a", (120, "rgb(0, 128, 0)", "rgb(255, 0, 0)"));
    let app = App::of_pages(&[
        (
            "/one",
            &page(&[
                pressable("button", (80, "rgb(0, 0, 255)", "rgb(255, 255, 0)")),
                link.clone(),
            ]),
        ),
        (
            "/two",
            &page(&[
                pressable("button", (80, "rgb(0, 0, 255)", "rgb(255, 255, 0)")),
                link,
                pressable("a", (200, "rgb(0, 128, 0)", "rgb(0, 0, 0)")),
            ]),
        ),
        (
            "/three",
            &page(&[pressable(
                "summary",
                (160, "rgb(128, 128, 128)", "rgb(255, 0, 255)"),
            )]),
        ),
    ]);
    let drawing = Drawing::of(app).on(&["/one", "/two", "/three"]);
    let told = numbers_and_files(&drawing, "hovers-numbered-by-screen");
    assert_eq!(
        told,
        [
            (1, "button".to_string(), files_of(1)),
            (2, "a".to_string(), files_of(2)),
            (3, "a".to_string(), files_of(3)),
            (4, "summary".to_string(), files_of(4)),
        ]
    );
}

#[test]
fn the_hovers_of_one_screen_are_numbered_by_look_before_the_next_screen() {
    let app = App::of_pages(&[
        (
            "/first",
            &page(&[pressable("a", (120, "rgb(0, 128, 0)", "rgb(255, 0, 0)"))]),
        ),
        (
            "/second",
            &page(&[pressable("a", (200, "rgb(0, 0, 255)", "rgb(0, 0, 0)"))]),
        ),
    ]);
    let drawn = Drawing::of(app)
        .on(&["/first", "/second"])
        .in_looks(&[WIDE, NARROW])
        .drawn("hovers-numbered-by-look");
    let hovers = drawn.materials.hovers.iter();
    let told = hovers.map(|hover| {
        let shown = hover.shown.address.as_str();
        (hover.number, hover.look.as_str(), shown)
    });
    assert_eq!(
        told.collect::<Vec<_>>(),
        [
            (1, "wide", "/first"),
            (2, "narrow", "/first"),
            (3, "wide", "/second"),
            (4, "narrow", "/second"),
        ]
    );
}

fn hashes_in(folder: &Path) -> BTreeMap<String, String> {
    let mut hashes = BTreeMap::new();
    for part in ["cuts", "pictures"] {
        for entry in fs::read_dir(folder.join(part)).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            let digest = Sha256::digest(fs::read(&path).unwrap());
            let hash = digest.iter().map(|byte| format!("{byte:02x}"));
            hashes.insert(format!("{part}/{name}"), hash.collect());
        }
    }
    hashes
}

fn materials_without_the_time(folder: &Path) -> String {
    let text = fs::read_to_string(folder.join("materials.json")).unwrap();
    let lines = text.lines();
    let kept = lines.filter(|line| !line.trim_start().starts_with("\"begunAt\""));
    kept.collect::<Vec<_>>().join("\n")
}

fn assert_the_same(one: &Path, other: &Path) {
    let hashes = hashes_in(one);
    assert!(hashes.len() > 2, "{hashes:?}");
    assert_eq!(hashes, hashes_in(other));
    let materials = materials_without_the_time(one);
    assert!(!materials.contains("begunAt"));
    assert_eq!(materials, materials_without_the_time(other));
}

const RESTS: [&str; 4] = [
    "rgb(0, 128, 0)",
    "rgb(0, 0, 255)",
    "rgb(128, 128, 128)",
    "rgb(255, 128, 0)",
];

fn kind_of(number: u32, hover: Option<&str>) -> String {
    let rest = RESTS[usize::try_from(number).unwrap() % RESTS.len()];
    let answer = if number.is_multiple_of(5) {
        rest.to_string()
    } else {
        format!("rgb({}, 0, {})", 255 - number * 6, number * 6)
    };
    let tag = ["a", "button", "summary"][usize::try_from(number).unwrap() % 3];
    pressable(tag, (40 + number * 4, rest, hover.unwrap_or(&answer)))
}

fn twelve_screens_of_forty_kinds(build_after: bool) -> Vec<(String, String)> {
    let mut kinds = 0..40;
    let screens = (0..12).map(|screen| {
        let count = if screen < 4 { 4 } else { 3 };
        let mut elements = kinds.by_ref().take(count).collect::<Vec<_>>().into_iter();
        let first = elements.next().unwrap();
        let other_hover = (build_after && screen < 4).then_some("rgb(0, 255, 255)");
        let mut shown = vec![kind_of(first, other_hover)];
        shown.extend(elements.map(|number| kind_of(number, None)));
        if build_after && [4, 5].contains(&screen) {
            let width = 300 + screen * 10;
            shown.push(pressable(
                "button",
                (width, "rgb(0, 0, 0)", "rgb(0, 255, 0)"),
            ));
        }
        (format!("/{screen}"), page(&shown))
    });
    screens.collect()
}

fn app_of(pages: &[(String, String)]) -> App {
    let pages = pages.iter();
    let pages = pages.map(|(path, body)| (path.as_str(), body.as_str()));
    App::of_pages(&pages.collect::<Vec<_>>())
}

#[test]
fn two_runs_of_hovers_on_twelve_screens_write_the_same_files() {
    let pages = twelve_screens_of_forty_kinds(false);
    let paths = pages.iter().map(|(path, _)| path.as_str());
    let drawing = Drawing::of(app_of(&pages)).on(&paths.collect::<Vec<_>>());
    let first = drawing.drawn("hovers-twice-first");
    let second = drawing.drawn("hovers-twice-second");
    assert_eq!(first.materials.hovers.len(), 40);
    assert_ne!(first.materials.begun_at, second.materials.begun_at);
    assert_the_same(&first.folder(), &second.folder());
}

#[test]
fn two_runs_of_a_comparison_under_the_pointer_write_the_same_files() {
    let before = twelve_screens_of_forty_kinds(false);
    let after = twelve_screens_of_forty_kinds(true);
    let paths = before.iter().map(|(path, _)| path.as_str());
    let trial = Trial::of(app_of(&before), app_of(&after))
        .on(&paths.collect::<Vec<_>>())
        .with_hovers();
    let first = trial.told("compare-twice-first");
    let second = trial.told("compare-twice-second");
    let states = first.materials.changes.iter();
    let under = states.filter(|change| change.state == "hover");
    assert_eq!(under.count(), 4);
    assert_eq!(first.materials.hovers.len(), 2);
    assert_the_same(&first.folder(), &second.folder());
}

fn boxes_of(build_after: bool) -> App {
    let (rest, under) = if build_after {
        ("rgb(255, 128, 0)", "rgb(0, 0, 0)")
    } else {
        ("rgb(128, 128, 128)", "rgb(255, 0, 0)")
    };
    let mut elements = vec![
        pressable("a", (120, "rgb(0, 128, 0)", under)),
        pressable("button", (80, "rgb(0, 0, 255)", "rgb(255, 255, 0)")),
        pressable("a", (160, "rgb(0, 0, 0)", "rgb(0, 0, 0)")),
        format!("<div style='width: 200px; height: 40px; background: {rest}'></div>"),
    ];
    if build_after {
        elements.push(pressable(
            "summary",
            (100, "rgb(0, 255, 0)", "rgb(255, 0, 255)"),
        ));
    }
    let new = format!("<div style='width: 300px; height: 80px; background: {rest}'></div>");
    App::of_pages(&[("/boxes", &page(&elements)), ("/new", &page(&[new]))])
}

const KEPT: &str = include_str!("boxes.sha256");

#[test]
fn the_files_of_pages_of_colored_boxes_have_the_hashes_that_are_kept() {
    let drawn = Drawing::of(boxes_of(true))
        .on(&["/boxes"])
        .drawn("hovers-of-boxes");
    let mut trial = Trial::of(boxes_of(false), boxes_of(true));
    trial.screens = vec![
        hovered(&screen("/boxes", ("plain", true, true))),
        screen("/new", ("plain", false, true)),
    ];
    let told = trial.told("compare-of-boxes");
    let mut found = BTreeMap::new();
    for (call, folder) in [("hovers", drawn.folder()), ("compare", told.folder())] {
        let hashes = hashes_in(&folder).into_iter();
        found.extend(hashes.map(|(name, hash)| (format!("{call}/{name}"), hash)));
    }
    let kept = KEPT.lines().map(|line| {
        let (hash, name) = line.split_once("  ").unwrap();
        (name.to_string(), hash.to_string())
    });
    assert_eq!(found, kept.collect());
}
