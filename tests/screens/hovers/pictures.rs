#![cfg(test)]

use std::fs;
use std::time::{Duration, Instant};

use crate::support::app::{Answer, App};
use crate::support::told::Drawn;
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
            let (rest, under) = (drawn.at_rest(number), drawn.under_the_pointer(number));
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
    assert_eq!(drawn.under_the_pointer(0).at(100, 20), RED);
    assert_ne!(drawn.at_rest(0).at(100, 20), RED);
}

#[test]
fn a_color_that_changes_over_300_ms_is_taken_at_its_end() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0); transition: background-color 300ms linear } a:hover { background: rgb(0, 0, 255) }</style><a href=/x></a>",
    )
    .drawn("hovers-transition");
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), BLUE);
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
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), GREEN);
}

#[test]
fn an_animation_without_end_under_the_pointer_is_taken_the_same_at_each_run() {
    let body = "<style>@keyframes turn { to { transform: rotate(360deg) } } a { display: inline-block; margin: 40px; width: 100px; height: 20px; background: linear-gradient(90deg, rgb(255, 0, 0), rgb(0, 0, 255)) } a:hover { animation: turn 700ms linear infinite }</style><a href=/x></a>";
    let pictures = ["hovers-turning-first", "hovers-turning-second"].map(|name| {
        let drawn = Drawing::of_body(body).drawn(name);
        drawn.under_the_pointer(0)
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
        let picture = drawn.under_the_pointer(hover);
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
        for entry in fs::read_dir(drawn.folder().join(folder)).unwrap() {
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

#[test]
fn each_style_that_the_materials_tell_makes_another_kind() {
    let differing = [
        "background-color: rgb(250, 250, 250)",
        "background-image: linear-gradient(rgb(0, 0, 0), rgb(0, 0, 0))",
        "border: 1px solid rgb(0, 0, 0)",
        "border-radius: 4px",
        "box-shadow: rgb(0, 0, 0) 1px 1px",
        "opacity: 0.5",
        "transform: translateX(1px)",
        "visibility: hidden",
        "color: rgb(0, 0, 255)",
        "font-family: serif",
        "font-size: 12px",
        "font-style: italic",
        "font-weight: 700",
        "letter-spacing: 1px",
        "line-height: 30px",
        "list-style-type: square",
        "text-align: right",
        "text-decoration-line: line-through",
        "text-transform: uppercase",
        "white-space: nowrap",
        "align-items: center",
        "column-gap: 4px",
        "display: inline-flex",
        "flex-direction: column",
        "flex-wrap: wrap",
        "grid-template-columns: 10px",
        "justify-content: center",
        "margin: 2px",
        "overflow-x: hidden",
        "padding: 2px",
        "position: relative",
        "row-gap: 4px",
    ];
    let links = differing.iter().enumerate().map(|(number, style)| {
        format!("<div class=row><a href=/{number} style='{style}'><span>{number}</span></a></div>")
    });
    let body = format!(
        "<style>.row {{ height: 26px }} a {{ display: inline-block; box-sizing: border-box; width: 60px; height: 24px; vertical-align: top }} span {{ display: block; height: 24px; visibility: visible }}</style><div class=row><a href=/first><span>first</span></a></div>{}",
        links.collect::<String>()
    );
    let drawn = Drawing::of_body(&body).drawn("hovers-each-style");
    let mut expected = vec!["first".to_string()];
    expected.extend((0..differing.len()).map(|number| number.to_string()));
    assert_eq!(drawn.texts(), expected);
}

const LAYER_BESIDE_A_BUTTON: &str = "<style>button { all: unset; display: block; width: 80px; height: 30px } #layer { display: none; width: 100px; height: 40px; background: rgb(0, 0, 255) } .room { height: 200px }</style><button id=opens>Go</button><div id=layer></div><div class=room></div>";

fn layer_under_the_pointer(name: &str, script: &str) -> bool {
    let drawn = Drawing::of_body(&format!("{LAYER_BESIDE_A_BUTTON}<script>{script}</script>"))
        .drawn_without_other_runs(name);
    assert_eq!(drawn.texts(), ["Go"]);
    drawn.under_the_pointer(0).at(50, 50) == BLUE
}

#[test]
fn a_layer_that_a_script_draws_in_the_next_frame_is_taken() {
    let shown = layer_under_the_pointer(
        "hovers-next-frame",
        "opens.addEventListener('pointerenter', () => requestAnimationFrame(() => { layer.style.display = 'block' })); opens.addEventListener('pointerleave', () => { layer.style.display = 'none' })",
    );
    assert!(shown);
}

fn layer_after(late: u32) -> String {
    format!(
        "let timer; opens.addEventListener('pointerenter', () => {{ timer = setTimeout(() => {{ layer.style.display = 'block' }}, {late}) }}); opens.addEventListener('pointerleave', () => {{ clearTimeout(timer); layer.style.display = 'none' }})"
    )
}

#[test]
fn a_layer_that_a_timer_draws_in_half_a_second_is_taken() {
    assert!(layer_under_the_pointer("hovers-timer", &layer_after(500)));
}

#[test]
fn a_layer_that_a_timer_draws_in_four_seconds_is_not_waited_for() {
    assert!(!layer_under_the_pointer(
        "hovers-timer-late",
        &layer_after(4000)
    ));
}

#[test]
fn a_color_that_changes_over_ten_seconds_is_taken_at_its_end() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0); transition: background-color 10s linear } a:hover { background: rgb(0, 0, 255) }</style><a href=/x></a>",
    )
    .drawn("hovers-long-transition");
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), BLUE);
}

#[test]
fn a_tip_that_a_timer_takes_away_is_gone_before_the_next_kind() {
    let drawn = Drawing::of_body(
        "<style>a, button { all: unset; display: inline-block; width: 80px; height: 30px } button { width: 90px } .tip { position: fixed; top: 100px; left: 0; width: 60px; height: 20px; background: rgb(0, 0, 255) }</style><a href=/1 id=tipped>One</a> <button>Two</button><script>let tip; tipped.addEventListener('mouseenter', () => { tip = document.createElement('div'); tip.className = 'tip'; document.body.append(tip) }); tipped.addEventListener('mouseleave', () => { const leaving = tip; setTimeout(() => leaving.remove(), 300) })</script>",
    )
    .drawn("hovers-tip-of-a-timer");
    assert_eq!(drawn.texts(), ["One", "Two"]);
    let blue = [0, 0, 255];
    assert!(drawn.under_the_pointer(0).has(blue));
    assert!(!drawn.under_the_pointer(1).has(blue));
}

#[test]
fn a_banner_that_turns_every_three_seconds_names_the_later_kinds_as_not_hovered() {
    let drawn = Drawing::of_body(
        "<style>a, button, span { all: unset; display: inline-block; width: 80px; height: 20px } button { width: 90px } span { width: 100px }</style><a href=/1>One</a> <button>Two</button> <span role=button>Three</span><p id=banner>0</p><script>let turns = 0; setInterval(() => { turns += 1; banner.textContent = turns }, 3000)</script>",
    )
    .drawn("hovers-banner");
    assert_eq!(drawn.texts(), ["One"]);
    assert_eq!(
        drawn.reasons(),
        [
            ("Two".to_string(), "page changed".to_string()),
            ("Three".to_string(), "page changed".to_string())
        ]
    );
}

#[test]
fn a_request_that_a_timer_begins_under_the_pointer_is_waited_for() {
    let app = App::that_answers(|asked| match asked.path() {
        "/word" => Answer::text("word").after(400),
        _ => Answer::page(
            "<style>button { all: unset; display: block; width: 80px; height: 30px } #said { width: 100px; height: 20px } #said.told { background: rgb(0, 0, 255) }</style><button id=asks>Go</button><div id=said></div><script>asks.addEventListener('mouseenter', () => setTimeout(async () => { const answer = await fetch('/word'); said.textContent = await answer.text(); said.className = 'told' }, 1200)); asks.addEventListener('mouseleave', () => { said.className = '' })</script>",
        ),
    });
    let drawn = Drawing::of(app).drawn("hovers-request-of-a-timer");
    assert_eq!(drawn.under_the_pointer(0).at(90, 40), BLUE);
}

fn app_with_a_request_that_does_not_end(body: String) -> App {
    App::that_answers(move |asked| match asked.path() {
        "/never" => Answer::text("").after(60_000),
        _ => Answer::page(&body),
    })
}

const LINK_OF_ANOTHER_COLOR: &str = "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0) } a:hover { background: rgb(255, 0, 0) }</style><a href=/x id=link></a><p>Words</p>";

#[test]
fn a_request_that_the_hover_begins_and_that_does_not_end_is_waited_for_five_seconds() {
    let body = format!(
        "{LINK_OF_ANOTHER_COLOR}<script>link.addEventListener('mouseenter', () => fetch('/never'))</script>"
    );
    let app = app_with_a_request_that_does_not_end(body);
    let begun = Instant::now();
    let drawn = Drawing::of(app).drawn("hovers-request-without-end");
    let took = begun.elapsed();
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), RED);
    assert!(
        took >= Duration::from_secs(5) && took < Duration::from_secs(10),
        "{took:?}"
    );
}

#[test]
fn a_request_that_began_before_the_hover_is_not_waited_for() {
    let body = format!("{LINK_OF_ANOTHER_COLOR}<script>fetch('/never')</script>");
    let app = app_with_a_request_that_does_not_end(body);
    let begun = Instant::now();
    let drawn = Drawing::of(app).drawn("hovers-request-before");
    let took = begun.elapsed();
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), RED);
    assert!(took < Duration::from_secs(9), "{took:?}");
}

#[test]
fn a_list_that_a_script_writes_from_an_answer_is_taken() {
    let app = App::that_answers(|asked| match asked.path() {
        "/list" => Answer::text("One,Two").after(400),
        _ => Answer::page(
            "<style>button { all: unset; display: block; width: 80px; height: 30px } ul { padding: 0; list-style: none } li { width: 100px; height: 20px; background: rgb(0, 0, 255) }</style><button id=asks>Go</button><ul id=list></ul><script>asks.addEventListener('mouseenter', async () => { const answer = await fetch('/list'); const words = (await answer.text()).split(','); list.replaceChildren(...words.map((word) => Object.assign(document.createElement('li'), { textContent: word }))) }); asks.addEventListener('mouseleave', () => list.replaceChildren())</script>",
        ),
    });
    let drawn = Drawing::of(app).drawn("hovers-list-from-an-answer");
    assert_eq!(drawn.under_the_pointer(0).at(50, 40), BLUE);
}

#[test]
fn a_color_that_a_script_leaves_names_the_next_kind_as_not_hovered() {
    let drawn = Drawing::of_body(
        "<style>button, a { all: unset; display: inline-block; width: 80px; height: 30px; background: rgb(0, 0, 0) } a { width: 90px }</style><button id=colored>One</button> <a href=/2>Two</a><script>colored.addEventListener('mouseenter', () => { colored.style.background = 'rgb(255, 0, 0)' })</script>",
    )
    .drawn("hovers-color-that-stays");
    assert_eq!(drawn.texts(), ["One"]);
    assert_eq!(
        drawn.reasons(),
        [("Two".to_string(), "page changed".to_string())]
    );
}

#[test]
fn a_color_that_goes_over_300_ms_leaves_the_page_at_rest() {
    let drawn = Drawing::of_body(
        "<style>a, button { all: unset; display: inline-block; width: 80px; height: 30px; color: rgb(0, 0, 0); transition: color 300ms linear } a:hover { color: rgb(255, 0, 0) } button { width: 90px }</style><a href=/1>One</a> <button>Two</button>",
    )
    .drawn("hovers-color-that-goes");
    assert_eq!(drawn.texts(), ["One", "Two"]);
    assert_eq!(drawn.reasons(), []);
}

#[test]
fn a_tip_that_goes_when_its_animation_ends_leaves_the_page_at_rest() {
    let drawn = Drawing::of_body(
        "<style>a, button { all: unset; display: inline-block; width: 80px; height: 30px } button { width: 90px } .tip { position: fixed; top: 100px; left: 0; width: 60px; height: 20px; background: rgb(0, 0, 255) } .leaving { animation: fade 150ms forwards } @keyframes fade { to { opacity: 0 } }</style><a href=/1 id=tipped>One</a> <button>Two</button><script>let tip; tipped.addEventListener('mouseenter', () => { tip = document.createElement('div'); tip.className = 'tip'; document.body.append(tip) }); tipped.addEventListener('mouseleave', () => { const leaving = tip; setTimeout(() => { leaving.classList.add('leaving'); leaving.addEventListener('animationend', () => leaving.remove()) }) })</script>",
    )
    .drawn("hovers-tip-that-goes");
    assert_eq!(drawn.texts(), ["One", "Two"]);
    assert_eq!(drawn.reasons(), []);
}

#[test]
fn the_kind_after_a_menu_that_stays_is_drawn_in_no_picture() {
    let drawn = Drawing::of_body(
        "<style>a, button { all: unset; display: inline-block; width: 80px; height: 30px } button { width: 90px } #menu { display: none; height: 40px; background: rgb(0, 0, 255) } #menu.open { display: block } button:hover::after { content: ''; position: absolute; left: 0; top: 200px; width: 100px; height: 100px; background: rgb(255, 0, 0) } .room { height: 400px }</style><a href=/1 id=opens>One</a> <button>Two</button><div id=menu></div><div class=room></div><script>opens.addEventListener('mouseenter', () => menu.classList.add('open'))</script>",
    )
    .drawn("hovers-after-a-menu");
    assert_eq!(drawn.texts(), ["One"]);
    for folder in ["pictures", "cuts"] {
        for entry in fs::read_dir(drawn.folder().join(folder)).unwrap() {
            let name = format!("{folder}/{}", entry.unwrap().file_name().to_str().unwrap());
            assert!(!drawn.picture(&name).has([255, 0, 0]), "{name}");
        }
    }
}
