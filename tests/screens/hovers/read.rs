#![cfg(test)]

use std::collections::BTreeSet;

use crate::support::command::{
    asked_of_the_engine, comparing, ended, engine_that_notes_what_it_is_asked,
};
use crate::support::told::Told;
use crate::support::{Trial, folder_of};

const GREEN: [u8; 3] = [0, 255, 0];

fn under_the_pointer(told: &Told) -> Vec<String> {
    let changes = told.materials.changes.iter();
    let under = changes.filter(|change| change.state == "hover");
    let elements = under.map(|change| change.element.clone().unwrap().text);
    elements.collect()
}

fn told_with_what_the_engine_was_asked(name: &str, trial: &Trial) -> (Told, Vec<String>) {
    let folder = folder_of(name);
    let cache = engine_that_notes_what_it_is_asked(&folder);
    let run = ended(comparing(&folder, &trial.request()).env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(run.status, Some(0), "{}", run.complained);
    let asked = asked_of_the_engine(&folder);
    (Told::read(folder), asked)
}

fn pictures_of_the_load_of_the_first_hover(asked: &[String]) -> usize {
    let first = asked.iter().position(|one| one == "CSS.forcePseudoState");
    let after = asked.get(first.unwrap()..).unwrap();
    let load = after.iter().take_while(|one| *one != "Page.navigate");
    load.filter(|one| *one == "Page.captureScreenshot").count()
}

fn four_kinds(last: &str) -> String {
    format!(
        "<style>a {{ display: inline-block; height: 20px }} a:nth-of-type(1) {{ width: 60px }} a:nth-of-type(2) {{ width: 70px }} a:nth-of-type(3) {{ width: 80px }} a:nth-of-type(4) {{ width: 90px }} a:hover {{ color: rgb(0, 0, 255) }} a:nth-of-type(4):hover {{ color: {last} }}</style><a href=/1>A</a><a href=/2>B</a><a href=/3>C</a><a href=/4>D</a><p>Words</p>"
    )
}

#[test]
fn hovers_that_change_the_same_in_both_builds_take_no_picture() {
    let page = four_kinds("rgb(0, 0, 255)");
    let trial = Trial::of_bodies(&page, &page).with_hovers();
    let (told, asked) = told_with_what_the_engine_was_asked("read-the-same", &trial);
    assert_eq!(told.materials.changes, []);
    let first = asked.iter().position(|one| one == "CSS.forcePseudoState");
    let after = asked.get(first.unwrap()..).unwrap();
    assert!(!after.iter().any(|one| one == "Page.captureScreenshot"));
}

#[test]
fn of_four_hovers_the_one_that_changes_otherwise_alone_takes_pictures() {
    let trial = Trial::of_bodies(&four_kinds("rgb(0, 0, 255)"), &four_kinds("rgb(255, 0, 0)"))
        .with_hovers();
    let (told, asked) = told_with_what_the_engine_was_asked("read-one-of-four", &trial);
    assert_eq!(under_the_pointer(&told), ["D"]);
    assert_eq!(pictures_of_the_load_of_the_first_hover(&asked), 2);
}

#[test]
fn a_layer_of_a_style_sheet_whose_corner_differs_is_a_change() {
    let page = |radius: &str| {
        format!(
            "<style>a {{ display: block; position: relative; height: 30px }} .one {{ width: 100px }} .two {{ width: 120px }} .one:hover::before, .two:hover::after {{ content: ''; position: absolute; left: 0; top: 40px; height: 60px; background: rgb(0, 0, 255); border-radius: {radius} }} .one:hover::before {{ width: 100px }} .two:hover::after {{ width: 160px }} .room {{ height: 200px }}</style><a href=/1 class=one>One</a><div class=room></div><a href=/2 class=two>Two</a><div class=room></div>"
        )
    };
    let told = Trial::of_bodies(&page("16px"), &page("0"))
        .with_hovers()
        .told("read-corner-of-a-layer");
    assert_eq!(under_the_pointer(&told), ["One", "Two"]);
}

const EACH_VALUE: [(&str, &str, &str); 41] = [
    ("", "bc", "background-color: rgb(255, 0, 0)"),
    (
        "",
        "bi",
        "background-image: linear-gradient(rgb(255, 0, 0), rgb(0, 0, 255))",
    ),
    ("", "bo", "border: 4px solid rgb(255, 0, 0)"),
    ("", "br", "border-radius: 16px"),
    ("", "bs", "box-shadow: inset 0 0 0 6px rgb(255, 0, 0)"),
    ("", "op", "opacity: 0.2"),
    ("", "tr", "transform: rotate(180deg)"),
    ("", "vi", "visibility: hidden"),
    ("", "co", "color: rgb(255, 0, 0)"),
    ("", "ff", "font-family: monospace"),
    ("", "fs", "font-size: 30px"),
    ("", "fst", "font-style: italic"),
    ("", "fw", "font-weight: 900"),
    ("", "ls", "letter-spacing: 8px"),
    ("", "lh", "line-height: 40px"),
    (
        "display: list-item; list-style-position: inside",
        "lt",
        "list-style-type: square",
    ),
    ("", "ta", "text-align: right"),
    ("", "tdl", "text-decoration-line: line-through"),
    ("", "tt", "text-transform: uppercase"),
    ("", "ws a b c d e f g h i", "white-space: nowrap"),
    ("display: flex", "<span>ai</span>", "align-items: flex-end"),
    (
        "display: flex",
        "<span>cg</span><span>x</span>",
        "column-gap: 20px",
    ),
    ("", "di", "display: none"),
    (
        "display: flex",
        "<span>fd</span><span>x</span>",
        "flex-direction: column",
    ),
    (
        "display: flex",
        "<span>fwr</span><span>xxxxxxxx</span><span>yyyyyyyy</span>",
        "flex-wrap: wrap",
    ),
    (
        "display: grid",
        "<span>gt</span><span>x</span>",
        "grid-template-columns: 30px 40px",
    ),
    (
        "display: flex",
        "<span>jc</span>",
        "justify-content: flex-end",
    ),
    ("", "ma", "margin-left: 30px"),
    (
        "",
        "<span style='display: inline-block; width: 160px; background: rgb(255, 0, 0)'>ox</span>",
        "overflow-x: hidden",
    ),
    ("", "pa", "padding-left: 30px"),
    ("top: 10px", "po", "position: relative"),
    (
        "display: grid",
        "<span>rg</span><span>x</span>",
        "row-gap: 10px",
    ),
    ("", "ou", "outline: 3px solid rgb(255, 0, 0)"),
    (
        "text-decoration-line: underline",
        "td",
        "text-decoration-style: wavy; text-decoration-color: rgb(255, 0, 0)",
    ),
    ("", "ts", "text-shadow: 3px 3px rgb(255, 0, 0)"),
    (
        "",
        "fi<svg width=20 height=20><rect width=20 height=20></rect></svg>",
        "fill: rgb(255, 0, 0)",
    ),
    (
        "",
        "st<svg width=20 height=20><rect x=2 y=2 width=16 height=16 fill=none></rect></svg>",
        "stroke: rgb(255, 0, 0)",
    ),
    ("", "fil", "filter: invert(1)"),
    (
        "background: rgba(255, 255, 255, 0.2)",
        "bf",
        "backdrop-filter: invert(1)",
    ),
    ("", "cp", "clip-path: inset(0 50% 0 0)"),
    ("", "bx", "width: 200px"),
];

fn rules_of_each_value(hover: bool) -> String {
    let rules = EACH_VALUE
        .iter()
        .enumerate()
        .map(|(number, (rest, _, under))| {
            let width = 60 + 2 * number;
            let at_rest = format!(".cell > .v{number} {{ width: {width}px; {rest} }}");
            if hover {
                format!("{at_rest} .cell > .v{number}:hover {{ {under} }}")
            } else {
                at_rest
            }
        });
    rules.collect()
}

fn layers_and_text(hover: bool) -> String {
    let parts = "<div class=cell><a href=/before class=before>be</a></div><div class=cell><a href=/after class=after>af</a></div><div class=cell><a href=/text id=text>te</a></div>";
    let script = "<script>text.addEventListener('mouseenter', () => { text.firstChild.data = 'changed' }); text.addEventListener('mouseleave', () => { text.firstChild.data = 'te' })</script>";
    let rules = ".before { width: 160px } .after { width: 170px } #text { width: 180px }";
    let under = ".before:hover::before { content: 'B'; color: rgb(255, 0, 0) } .after:hover::after { content: 'A'; color: rgb(255, 0, 0) }";
    if hover {
        format!("<style>{rules} {under}</style>{parts}{script}")
    } else {
        format!("<style>{rules}</style>{parts}")
    }
}

fn page_of_each_value(hover: bool) -> String {
    let cells = EACH_VALUE
        .iter()
        .enumerate()
        .map(|(number, (_, inner, _))| {
            format!("<div class=cell><a href=/{number} class=v{number}>{inner}</a></div>")
        });
    format!(
        "<style>.cell {{ display: inline-block; vertical-align: top; width: 220px; height: 60px; padding: 10px; background: rgb(0, 128, 0) }} .cell > a {{ display: inline-block; box-sizing: border-box; height: 40px; background: rgb(200, 200, 255); color: rgb(0, 0, 0); font: 16px/20px Arial, Helvetica, sans-serif; vertical-align: top; text-decoration-line: none }} {}</style>{}{}",
        rules_of_each_value(hover),
        cells.collect::<String>(),
        layers_and_text(hover)
    )
}

#[test]
fn each_value_that_is_read_tells_a_change() {
    let told = Trial::of_bodies(&page_of_each_value(false), &page_of_each_value(true))
        .with_hovers()
        .told("read-each-value");
    let told = under_the_pointer(&told);
    assert_eq!(told.len(), EACH_VALUE.len() + 3, "{told:?}");
    assert_eq!(told.iter().collect::<BTreeSet<_>>().len(), told.len());
}

#[test]
fn a_layer_that_a_script_draws_in_one_build_alone_is_a_change() {
    let page = |script: &str| {
        format!(
            "<style>button {{ all: unset; display: block; width: 80px; height: 30px }} #layer {{ display: none; width: 100px; height: 40px; background: rgb(0, 0, 255) }} .room {{ height: 200px }}</style><button id=opens>Go</button><div id=layer></div><div class=room></div>{script}"
        )
    };
    let told = Trial::of_bodies(
        &page(""),
        &page("<script>opens.addEventListener('pointerenter', () => { layer.style.display = 'block' }); opens.addEventListener('pointerleave', () => { layer.style.display = 'none' })</script>"),
    )
    .with_hovers()
    .told("read-layer-of-a-script");
    assert_eq!(under_the_pointer(&told), ["Go"]);
}

#[test]
fn a_canvas_that_draws_otherwise_under_the_pointer_is_a_change() {
    let page = |color: &str| {
        format!(
            "<canvas id=drawn width=100 height=50 style='display: block; cursor: pointer'></canvas><p>Words</p><script>drawn.addEventListener('mouseenter', () => {{ const pen = drawn.getContext('2d'); pen.fillStyle = '{color}'; pen.fillRect(10, 10, 30, 30) }}); drawn.addEventListener('mouseleave', () => drawn.getContext('2d').clearRect(0, 0, 100, 50))</script>"
        )
    };
    let told = Trial::of_bodies(&page("rgb(255, 0, 0)"), &page("rgb(0, 0, 255)"))
        .with_hovers()
        .told("read-canvas");
    let changes = &told.materials.changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!(changes[0].state, "hover");
    assert_eq!(changes[0].element.as_ref().unwrap().tag, "canvas");
}

#[test]
fn a_mask_under_the_pointer_is_no_change() {
    let page = |rule: &str| {
        format!(
            "<style>a {{ display: block; width: 100px; height: 40px; background: rgb(0, 0, 255) }} {rule}</style><a href=/x></a><p>Words</p>"
        )
    };
    let told = Trial::of_bodies(
        &page(""),
        &page("a:hover { mask-image: linear-gradient(transparent, black) }"),
    )
    .with_hovers()
    .told("read-mask");
    assert_eq!(told.materials.changes, []);
}

#[test]
fn a_layer_that_opens_below_a_link_that_moved_is_no_change_under_the_pointer() {
    let page = |height: u32| {
        format!(
            "<style>a {{ display: block; position: relative; width: 100px; height: 30px }} .layer {{ display: none; position: absolute; left: 0; top: 38px; width: 100px; height: 30px; background: rgb(0, 0, 255) }} a:hover .layer {{ display: block }} .room {{ height: 200px }}</style><p style='height: {height}px'>Words</p><a href=/x>More<span class=layer></span></a><div class=room></div>"
        )
    };
    let told = Trial::of_bodies(&page(24), &page(64))
        .with_hovers()
        .told("read-row-moved");
    let changes = told.materials.changes.iter();
    let states = changes
        .map(|change| change.state.as_str())
        .collect::<Vec<_>>();
    assert!(
        states.contains(&"rest") && !states.contains(&"hover"),
        "{states:?}"
    );
}

#[test]
fn a_mark_that_goes_under_the_pointer_in_one_build_alone_is_a_change() {
    let page = |rule: &str| {
        format!(
            "<style>a {{ display: inline-block; width: 100px }} .mark {{ display: inline-block; width: 10px; height: 10px; background: rgb(255, 0, 0) }} {rule}</style><a href=/x>More <span class=mark></span></a><p>Words</p>"
        )
    };
    let told = Trial::of_bodies(&page(""), &page("a:hover .mark { display: none }"))
        .with_hovers()
        .told("read-mark-that-goes");
    assert_eq!(under_the_pointer(&told), ["More"]);
}

#[test]
fn the_pictures_of_a_hover_that_differs_are_taken_before_a_menu_that_stays_opens() {
    let page = |color: &str| {
        format!(
            "<style>a, button {{ all: unset; display: inline-block; width: 80px; height: 30px }} button {{ width: 90px }} a:hover {{ color: {color} }} #menu {{ display: none; width: 200px; height: 40px; background: rgb(0, 255, 0) }} #menu.open {{ display: block }}</style><a href=/1>One</a> <button id=opens>Two</button><div id=menu></div><script>opens.addEventListener('mouseenter', () => menu.classList.add('open'))</script>"
        )
    };
    let told = Trial::of_bodies(&page("rgb(0, 0, 255)"), &page("rgb(255, 0, 0)"))
        .with_hovers()
        .told("read-before-a-menu");
    assert_eq!(under_the_pointer(&told), ["One"]);
    let change = &told.materials.changes[0];
    for path in [
        &change.pictures.before,
        &change.pictures.after,
        &change.cuts.before,
        &change.cuts.after,
    ] {
        assert!(!told.picture(path).has(GREEN), "{path}");
    }
    assert_eq!(told.materials.differs_at_each_load, []);
}
