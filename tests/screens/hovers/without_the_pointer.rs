#![cfg(test)]

use std::fs;

use crate::support::told::Drawn;
use crate::support::{Drawing, NARROW, WIDE};

const RED: [u8; 4] = [255, 0, 0, 255];

const GREEN: [u8; 3] = [0, 255, 0];

const BLUE: [u8; 4] = [0, 0, 255, 255];

const BLACK: [u8; 4] = [0, 0, 0, 255];

const SIDE_OF_A_MARK: usize = 20;

fn in_two_looks(body: &str, name: &str) -> (Drawing, Drawn) {
    let drawing = Drawing::of_body(body).in_looks(&[WIDE, NARROW]);
    let drawn = drawing.drawn(name);
    (drawing, drawn)
}

fn loads_of(drawing: &Drawing) -> usize {
    let asked = drawing.app.asked_for();
    asked.iter().filter(|address| *address == "/").count()
}

#[test]
fn a_row_that_answers_the_hover_of_its_link_is_drawn_in_that_color() {
    let drawn = Drawing::of_body(
        "<style>.row { padding: 20px; width: 300px } .row:hover { background: rgb(255, 0, 0) } a { display: block; width: 100px }</style><div class=row><a href=/x>Go</a></div>",
    )
    .drawn("hover-row-of-a-link");
    assert_eq!(drawn.texts(), ["Go"]);
    assert_eq!(drawn.under_the_pointer(0).at(250, 10), RED);
    assert_ne!(drawn.at_rest(0).at(250, 10), RED);
}

#[test]
fn a_style_for_a_mouse_alone_is_drawn_under_the_pointer() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0) } @media (hover: hover) { a:hover { background: rgb(255, 0, 0) } }</style><a href=/x></a>",
    )
    .drawn("hover-style-for-a-mouse");
    assert_eq!(drawn.at_rest(0).at(50, 20), BLACK);
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), RED);
}

#[test]
fn a_layer_that_a_script_draws_when_a_mouse_comes_is_drawn_and_goes_when_it_leaves() {
    let (drawing, drawn) = in_two_looks(
        "<style>button { all: unset; display: block; width: 80px; height: 30px } #layer { display: none; width: 100px; height: 40px; background: rgb(0, 0, 255) } #layer.open { display: block } .room { height: 200px }</style><button id=opens>Go</button><div id=layer></div><div class=room></div><script>opens.addEventListener('pointerenter', (event) => { if (event.pointerType === 'mouse') layer.classList.add('open') }); opens.addEventListener('pointerleave', () => layer.classList.remove('open'))</script>",
        "hover-layer-of-a-mouse",
    );
    assert_eq!(drawn.texts(), ["Go", "Go"]);
    assert_eq!(drawn.under_the_pointer(0).at(50, 50), BLUE);
    assert_ne!(drawn.at_rest(1).at(50, 50), BLUE);
    assert_eq!(loads_of(&drawing), 1);
}

#[test]
fn a_script_that_asks_whether_the_event_is_of_the_user_draws_nothing() {
    let drawn = Drawing::of_body(
        "<style>button { all: unset; display: block; width: 80px; height: 30px } #layer { display: none; width: 100px; height: 40px; background: rgb(0, 0, 255) } .room { height: 200px }</style><button id=opens>Go</button><div id=layer></div><div class=room></div><script>opens.addEventListener('mouseenter', (event) => { if (event.isTrusted) layer.style.display = 'block' })</script>",
    )
    .drawn("hover-trusted");
    assert_eq!(drawn.texts(), ["Go"]);
    assert_ne!(drawn.under_the_pointer(0).at(50, 50), BLUE);
}

#[test]
fn the_hovers_move_the_pointer_of_the_engine_by_nothing() {
    let drawn = Drawing::of_body(
        "<style>a, button, span { all: unset; display: inline-block; width: 60px; height: 20px } a { width: 70px } span { width: 80px } #mark { width: 40px; height: 40px; background: rgb(0, 0, 0) } #mark.moved { background: rgb(255, 0, 0) }</style><a href=/1>One</a><button>Two</button><span role=button>Three</span><div id=mark></div><script>let moves = 0; addEventListener('mousemove', (event) => { if (event.isTrusted) { moves += 1; mark.className = 'moved' } })</script>",
    )
    .in_looks(&[WIDE, NARROW])
    .drawn("hover-moves-of-the-pointer");
    assert_eq!(drawn.texts().len(), 6);
    for entry in fs::read_dir(drawn.folder().join("pictures")).unwrap() {
        let name = format!("pictures/{}", entry.unwrap().file_name().to_str().unwrap());
        assert!(!drawn.picture(&name).has([255, 0, 0]), "{name}");
    }
}

#[test]
fn a_link_with_a_rule_of_its_own_is_drawn_in_its_color_and_left_at_rest() {
    let (drawing, drawn) = in_two_looks(
        "<style>a { display: block; width: 100px; height: 40px; background: rgb(0, 0, 0) } a:hover { background: rgb(255, 0, 0) }</style><a href=/x></a><p>Words</p>",
        "hover-rule-of-its-own",
    );
    assert_eq!(drawn.under_the_pointer(0).at(50, 20), RED);
    assert_eq!(drawn.at_rest(1).at(50, 20), BLACK);
    assert_eq!(loads_of(&drawing), 1);
}

#[test]
fn each_event_of_a_mouse_that_comes_reaches_the_element_at_its_middle() {
    let drawn = Drawing::of_body(
        "<style>button { all: unset; display: block; margin: 40px; width: 120px; height: 60px } .mark { display: inline-block; width: 20px; height: 20px; margin-right: 4px; background: rgb(0, 0, 0) } .mark.got { background: rgb(0, 255, 0) }</style><button id=target>Go</button><div id=marks></div><script>const box = target.getBoundingClientRect(); const middle = { x: box.left + box.width / 2, y: box.top + box.height / 2 }; for (const name of ['pointerover', 'pointerenter', 'mouseover', 'mouseenter', 'pointermove', 'mousemove']) { const mark = document.createElement('span'); mark.className = 'mark'; marks.append(mark); target.addEventListener(name, (event) => { if (event.type === name && event.clientX === middle.x && event.clientY === middle.y) mark.classList.add('got') }) }</script>",
    )
    .drawn("hover-events-that-come");
    let marks = drawn.under_the_pointer(0).count_of(GREEN);
    assert_eq!(marks, 6 * SIDE_OF_A_MARK * SIDE_OF_A_MARK);
}

#[test]
fn each_event_of_a_mouse_that_leaves_reaches_the_element() {
    let (drawing, drawn) = in_two_looks(
        "<style>button { all: unset; display: block; width: 80px; height: 30px } .mark { display: inline-block; width: 20px; height: 20px; margin-right: 4px; background: rgb(0, 255, 0) }</style><button id=target>Go</button><div id=marks></div><script>const names = ['pointerout', 'pointerleave', 'mouseout', 'mouseleave']; target.addEventListener('mouseenter', () => marks.replaceChildren(...names.map((name) => { const mark = document.createElement('span'); mark.className = 'mark'; target.addEventListener(name, () => mark.remove(), { once: true }); return mark }))); </script>",
        "hover-events-that-leave",
    );
    let marks = drawn.under_the_pointer(0).count_of(GREEN);
    assert_eq!(marks, 4 * SIDE_OF_A_MARK * SIDE_OF_A_MARK);
    assert!(!drawn.at_rest(1).has(GREEN));
    assert_eq!(loads_of(&drawing), 1);
}

#[test]
fn a_menu_that_the_row_of_a_link_opens_is_drawn_and_closed() {
    let (drawing, drawn) = in_two_looks(
        "<style>ul { padding: 0; list-style: none } a { display: block; width: 200px; height: 40px; text-align: center; line-height: 40px } #menu { display: none; width: 100px; height: 40px; background: rgb(0, 0, 255) } #menu.open { display: block } .room { height: 200px }</style><ul><li id=row><a href=/x><span>Go</span></a></li></ul><div id=menu></div><div class=room></div><script>row.addEventListener('mouseenter', () => menu.classList.add('open')); row.addEventListener('mouseleave', () => menu.classList.remove('open'))</script>",
        "hover-menu-of-a-row",
    );
    assert_eq!(drawn.texts(), ["Go", "Go"]);
    assert_eq!(drawn.under_the_pointer(0).at(50, 60), BLUE);
    assert_ne!(drawn.at_rest(1).at(50, 60), BLUE);
    assert_eq!(loads_of(&drawing), 1);
}
