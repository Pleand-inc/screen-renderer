#![cfg(test)]

use std::fs;

use crate::support::app::{Answer, App};
use crate::support::told::{Drawn, Picture};
use crate::support::{Drawing, NARROW, WIDE};

const RED: [u8; 4] = [255, 0, 0, 255];

const GREEN: [u8; 4] = [0, 255, 0, 255];

const BLUE: [u8; 4] = [0, 0, 255, 255];

fn tags_and_lefts(drawn: &Drawn) -> Vec<(String, i64)> {
    let hovers = drawn.materials.hovers.iter();
    hovers
        .map(|hover| (hover.element.tag.clone(), hover.element.place.left))
        .collect()
}

fn under_the_pointer(drawn: &Drawn, hover: usize) -> Picture {
    drawn.picture(&drawn.materials.hovers[hover].pictures.hover)
}

fn at_rest(drawn: &Drawn, hover: usize) -> Picture {
    drawn.picture(&drawn.materials.hovers[hover].pictures.rest)
}

#[test]
fn the_first_of_three_links_of_one_kind_and_the_button_are_hovered() {
    let drawn = Drawing::of_body(
        "<style>a:hover, button:hover { color: rgb(255, 0, 0) } button { all: unset }</style><a href=/1>Go</a> <a href=/2>Go</a> <a href=/3>Go</a> <button>Go</button>",
    )
    .drawn("hovers-three-links");
    let found = tags_and_lefts(&drawn);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0], ("a".to_string(), 0));
    assert_eq!(found[1].0, "button");
}

#[test]
fn each_element_that_can_be_pressed_is_hovered_and_no_other() {
    let pressed = [
        "<a href=/a>a</a>",
        "<button>b</button>",
        "<input value=c>",
        "<select><option>d</option></select>",
        "<textarea>e</textarea>",
        "<details><summary>f</summary></details>",
        "<label>g</label>",
        "<span role=button>button</span>",
        "<span role=link>link</span>",
        "<span role=tab>tab</span>",
        "<span role=menuitem>menuitem</span>",
        "<span role=option>option</span>",
        "<span role=checkbox>checkbox</span>",
        "<span role=radio>radio</span>",
        "<span role=switch>switch</span>",
        "<span tabindex=0>tabindex</span>",
        "<div style='cursor: pointer'>pointer <span>inside</span></div>",
    ];
    let others = [
        "<div>plain</div>",
        "<a>without</a>",
        "<div tabindex=-1>minus</div>",
    ];
    let sized = pressed
        .iter()
        .chain(&others)
        .enumerate()
        .map(|(number, one)| {
            let width = 40 + 6 * number;
            format!("<div class=row style='--width: {width}px'>{one}</div>")
        });
    let body = format!(
        "<style>.row > *, summary {{ display: inline-block; width: var(--width); height: 20px; margin: 0; padding: 0; border: 0 }} .row {{ height: 22px }}</style>{}",
        sized.collect::<String>()
    );
    let drawn = Drawing::of_body(&body).drawn("hovers-each-element");
    let texts = drawn.texts();
    assert_eq!(
        texts,
        [
            "a",
            "b",
            "c",
            "d",
            "e",
            "f",
            "g",
            "button",
            "link",
            "tab",
            "menuitem",
            "option",
            "checkbox",
            "radio",
            "switch",
            "tabindex",
            "pointer inside"
        ]
    );
}

#[test]
fn a_disabled_button_and_an_empty_link_are_not_hovered() {
    let drawn = Drawing::of_body("<button disabled>Off</button><a href=/empty></a>")
        .drawn("hovers-disabled");
    assert_eq!(drawn.materials.drawn, 1);
    assert_eq!(drawn.texts(), Vec::<String>::new());
}

#[test]
fn a_tag_a_style_a_width_and_a_height_each_make_another_kind() {
    let drawn = Drawing::of_body(
        "<style>a, button { all: unset; display: inline-block; color: rgb(0, 0, 0); text-decoration-line: underline }</style><a href=/1>Go</a><br><a href=/2>Gone</a><br><a href=/3>Go <br>on</a><br><a href=/4 style='color: rgb(0, 0, 255)'>Go</a><br><button>Go</button><br><a href=/5>Go</a>",
    )
    .drawn("hovers-kinds");
    assert_eq!(drawn.texts(), ["Go", "Gone", "Go on", "Go", "Go"]);
    let tags = drawn
        .materials
        .hovers
        .iter()
        .map(|hover| hover.element.tag.as_str());
    assert_eq!(tags.collect::<Vec<_>>(), ["a", "a", "a", "a", "button"]);
}

#[test]
fn two_links_that_differ_under_the_pointer_alone_are_one_kind() {
    let drawn = Drawing::of_body(
        "<style>.one:hover { color: rgb(255, 0, 0) } .two:hover { color: rgb(0, 255, 0) }</style><a href=/1 class=one>Go</a> <a href=/2 class=two>Go</a>",
    )
    .drawn("hovers-alike-at-rest");
    assert_eq!(tags_and_lefts(&drawn), [("a".to_string(), 0)]);
}

#[test]
fn a_kind_is_hovered_on_each_screen_in_each_look() {
    let page =
        "<style>a { display: block } a:hover { color: rgb(255, 0, 0) }</style><a href=/x>Go</a>";
    let drawn = Drawing::of(App::of_pages(&[("/a", page), ("/b", page)]))
        .on(&["/a", "/b"])
        .in_looks(&[WIDE, NARROW])
        .drawn("hovers-each-screen-and-look");
    let hovers = drawn.materials.hovers.iter();
    let told = hovers.map(|hover| (hover.look.as_str(), hover.screens));
    assert_eq!(told.collect::<Vec<_>>(), [("wide", 2), ("narrow", 2)]);
    let widths = drawn
        .materials
        .hovers
        .iter()
        .enumerate()
        .map(|(number, hover)| {
            let (rest, under) = (at_rest(&drawn, number), under_the_pointer(&drawn, number));
            (hover.element.place.width, rest.width, under.width)
        });
    assert_eq!(
        widths.collect::<Vec<_>>(),
        [(1440, 1440, 1440), (360, 360, 360)]
    );
}

#[test]
fn the_pointer_stands_at_the_middle_of_the_element() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; position: relative; width: 200px; height: 40px } .fifth { position: absolute; left: 80px; top: 0; width: 40px; height: 40px } .fifth:hover { background: rgb(255, 0, 0) }</style><a href=/x><span class=fifth></span></a><p>Words</p>",
    )
    .drawn("hovers-middle");
    assert_eq!(under_the_pointer(&drawn, 0).at(100, 20), RED);
    assert_ne!(at_rest(&drawn, 0).at(100, 20), RED);
}

#[test]
fn a_color_that_changes_over_300_ms_is_taken_at_its_end() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0); transition: background-color 300ms linear } a:hover { background: rgb(0, 0, 255) }</style><a href=/x></a>",
    )
    .drawn("hovers-transition");
    assert_eq!(under_the_pointer(&drawn, 0).at(50, 20), BLUE);
}

#[test]
fn a_picture_that_the_pointer_loads_is_waited_for() {
    let app = App::that_answers(|asked| {
        match asked.path() {
        "/late.svg" => Answer::of(
            "image/svg+xml",
            b"<svg xmlns='http://www.w3.org/2000/svg' width='100' height='40'><rect width='100' height='40' fill='rgb(0,255,0)'/></svg>".to_vec(),
        )
        .after(400),
        _ => Answer::page(
            "<style>a { display: block; width: 100px; height: 40px } a:hover { background-image: url(/late.svg) }</style><a href=/x></a><p>Words</p>",
        ),
    }
    });
    let drawn = Drawing::of(app).drawn("hovers-late-picture");
    assert_eq!(under_the_pointer(&drawn, 0).at(50, 20), GREEN);
}

#[test]
fn an_animation_without_end_under_the_pointer_is_taken_the_same_at_each_run() {
    let body = "<style>@keyframes turn { to { transform: rotate(360deg) } } a { display: inline-block; margin: 40px; width: 100px; height: 20px; background: linear-gradient(90deg, rgb(255, 0, 0), rgb(0, 0, 255)) } a:hover { animation: turn 700ms linear infinite }</style><a href=/x></a>";
    let pictures = ["hovers-turning-first", "hovers-turning-second"].map(|name| {
        let drawn = Drawing::of_body(body).drawn(name);
        under_the_pointer(&drawn, 0)
    });
    assert_eq!(pictures[0], pictures[1]);
}

#[test]
fn a_menu_that_stays_leaves_the_first_of_each_later_kind_not_hovered() {
    let drawn = Drawing::of_body(
        "<style>a, button, span { all: unset; display: inline-block; width: 80px; height: 20px }</style><a href=/1 id=opens>Menu</a> <a href=/2>Next</a> <button>Two</button> <button>Second</button> <span role=button>Three</span> <span role=button>Third</span><div id=menu style='display: none'>Opened</div><script>opens.onmouseenter = () => { menu.style.display = 'block' }</script>",
    )
    .drawn("hovers-menu");
    assert_eq!(drawn.texts(), ["Menu"]);
    let not_hovered = drawn.materials.not_hovered.iter();
    let named = not_hovered.map(|one| (one.text.as_str(), one.reason.as_str()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [("Two", "page changed"), ("Three", "page changed")]
    );
}

#[test]
fn a_layer_that_goes_with_the_pointer_stands_in_its_own_hover_alone() {
    let drawn = Drawing::of_body(
        "<style>button { all: unset } .k:hover::after { content: ''; position: absolute; left: 0; top: 200px; width: 100px; height: 100px } a.k:hover::after { background: rgb(255, 0, 0) } button.k:hover::after { background: rgb(0, 255, 0) } span.k:hover::after { background: rgb(0, 0, 255) } .room { height: 400px }</style><a href=/1 class=k>One</a> <button class=k>Two</button> <span role=button class=k>Three</span><div class=room></div>",
    )
    .drawn("hovers-layers");
    assert_eq!(drawn.texts(), ["One", "Two", "Three"]);
    for (hover, own) in [RED, GREEN, BLUE].into_iter().enumerate() {
        let picture = under_the_pointer(&drawn, hover);
        assert_eq!(picture.at(50, 250), own, "{hover}");
    }
}

#[test]
fn a_link_whose_middle_is_covered_is_not_hovered() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 200px; height: 40px } .layer { position: absolute; left: 80px; top: 0; width: 40px; height: 40px; background: rgb(0, 0, 0) } .layer:hover { background: rgb(255, 0, 0) } button { all: unset; display: block; margin-top: 100px }</style><a href=/x>Covered</a><div class=layer></div><button>Other</button>",
    )
    .drawn("hovers-covered");
    assert_eq!(drawn.texts(), ["Other"]);
    let not_hovered = &drawn.materials.not_hovered;
    assert_eq!(not_hovered.len(), 1);
    assert_eq!(
        (not_hovered[0].text.as_str(), not_hovered[0].reason.as_str()),
        ("Covered", "covered")
    );
    for folder in ["pictures", "cuts"] {
        for entry in fs::read_dir(drawn.folder.join(folder)).unwrap() {
            let name = format!("{folder}/{}", entry.unwrap().file_name().to_str().unwrap());
            assert!(!drawn.picture(&name).has([255, 0, 0]), "{name}");
        }
    }
}

#[test]
fn a_link_whose_middle_shows_its_own_text_is_hovered() {
    let drawn = Drawing::of_body(
        "<style>a { display: flex; justify-content: center; align-items: center; width: 200px; height: 40px } a:hover { color: rgb(255, 0, 0) }</style><a href=/x><span>More</span></a>",
    )
    .drawn("hovers-own-text");
    assert_eq!(drawn.texts(), ["More"]);
}
