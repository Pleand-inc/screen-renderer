#![cfg(test)]

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::path::Path;

use crate::support::app::{Answer, App, Asked};
use crate::support::told::Told;
use crate::support::{NARROW, Trial, WIDE, folder_of};

const RED: [u8; 3] = [255, 0, 0];

fn states_of(told: &Told) -> Vec<&str> {
    let changes = told.materials.changes.iter();
    changes.map(|change| change.state.as_str()).collect()
}

fn loads_of(app: &App) -> usize {
    let asked = app.asked_for();
    asked.iter().filter(|address| *address == "/").count()
}

fn number_of_the_load(marks: &Path) -> usize {
    let mut marked = (1..).filter(|load: &usize| {
        let mark = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(marks.join(load.to_string()));
        mark.is_ok()
    });
    marked.next().unwrap()
}

fn by_load(
    name: &str,
    page: impl Fn(usize) -> String + Clone + Send + 'static,
) -> impl Fn(&Asked) -> Answer + Clone + Send + 'static {
    let marks = folder_of(name);
    move |asked| {
        if asked.path() != "/" {
            return Answer::text("");
        }
        Answer::page(&page(number_of_the_load(&marks)))
    }
}

pub fn covered_in_the_build_before_alone(name: &str) -> Told {
    let page = |layer: &str| {
        format!(
            "<style>a {{ display: block; width: 200px; height: 40px }} a:hover {{ background: rgb(255, 0, 0) }} .layer {{ position: absolute; left: 80px; top: 0; width: 40px; height: 40px; background: rgb(0, 0, 0) }}</style><a href=/x>Covered</a>{layer}<p>Words</p>"
        )
    };
    Trial::of_bodies(&page("<div class=layer></div>"), &page(""))
        .with_hovers()
        .told(name)
}

#[test]
fn the_pictures_at_rest_of_each_look_show_no_pointer() {
    let page = |word: &str, more: &str| {
        format!(
            "<style>a {{ display: block; width: 100px; height: 40px; background: rgb(0, 0, 0) }} a:hover {{ background: rgb(255, 0, 0) }} button {{ all: unset }}</style><a href=/x></a><p>{word}</p>{more}"
        )
    };
    let told = Trial::of_bodies(&page("One", ""), &page("Two", "<button>Added</button>"))
        .in_looks(&[WIDE, NARROW])
        .with_hovers()
        .told("hover-rest-pictures");
    assert_eq!(states_of(&told), ["rest", "rest"]);
    let hovers = told.materials.hovers.iter();
    let looks = hovers.map(|hover| hover.look.as_str());
    assert_eq!(looks.collect::<Vec<_>>(), ["wide", "narrow"]);
    let mut at_rest = Vec::new();
    for change in &told.materials.changes {
        at_rest.extend([&change.pictures.before, &change.pictures.after]);
    }
    for hover in &told.materials.hovers {
        at_rest.push(&hover.pictures.rest);
    }
    for path in at_rest {
        assert!(!told.picture(path).has(RED), "{path}");
    }
}

#[test]
fn a_link_covered_in_the_build_before_alone_is_hovered_in_neither() {
    let told = covered_in_the_build_before_alone("hover-covered-before");
    assert!(!states_of(&told).contains(&"hover"));
    assert_eq!(told.materials.hovers, []);
    let named = told.materials.not_hovered.iter();
    let named = named.map(|one| (one.text.as_str(), one.reason.as_str(), one.build.as_deref()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [("Covered", "covered", Some("before"))]
    );
}

#[test]
fn a_corner_that_differs_under_the_pointer_alone_is_a_change_under_the_pointer() {
    let page = |radius: &str| {
        format!(
            "<style>a {{ display: block; margin: 20px; width: 300px; height: 40px }} a:hover {{ background: rgb(0, 0, 255); border-radius: {radius} }}</style><a href=/x>Row</a>"
        )
    };
    let told = Trial::of_bodies(&page("12px"), &page("0"))
        .with_hovers()
        .told("hover-corner");
    assert_eq!(states_of(&told), ["hover"]);
}

#[test]
fn a_link_that_a_longer_text_moved_answers_the_pointer_as_before() {
    let page = |text: &str| {
        format!(
            "<style>p {{ width: 200px }} a {{ display: block; width: 100px }} a:hover {{ color: rgb(255, 0, 0) }}</style><p>{text}</p><a href=/x>More</a>"
        )
    };
    let told = Trial::of_bodies(&page("Short"), &page("A text that takes one more line"))
        .with_hovers()
        .told("hover-moved");
    assert_eq!(states_of(&told), ["rest"]);
}

#[test]
fn a_number_that_the_server_writes_anew_beside_a_link_is_no_change_under_the_pointer() {
    let app = |ahead: usize| {
        let marks = format!("hover-number-beside-loads-{ahead}");
        App::that_answers(by_load(&marks, move |load| {
            format!(
                "<style>a:hover {{ color: rgb(255, 0, 0) }}</style><p>{}</p><a href=/x>More</a>",
                load + ahead
            )
        }))
    };
    let told = Trial::of(app(0), app(10))
        .with_hovers()
        .told("hover-number-beside");
    assert!(
        !states_of(&told).contains(&"hover"),
        "{:?}",
        states_of(&told)
    );
}

#[test]
fn a_difference_under_the_pointer_too_small_to_be_seen_is_no_change() {
    let page = |red: u8| {
        format!(
            "<style>a:hover {{ color: rgb({red}, 0, 0) }}</style><a href=/x>More</a><p>Words</p>"
        )
    };
    let told = Trial::of_bodies(&page(255), &page(250))
        .with_hovers()
        .told("hover-too-small");
    assert_eq!(told.materials.changes, []);
}

#[test]
fn a_pair_that_leaves_its_kind_in_the_build_after_is_hovered_by_itself() {
    let page = |second: &str| {
        format!(
            "<style>a {{ display: inline-block; width: 100px }} a:hover {{ color: rgb(0, 0, 255) }}</style><a href=/1>One</a> {second}"
        )
    };
    let told = Trial::of_bodies(
        &page("<a href=/2>Two</a>"),
        &page("<a href=/2 style='width: 150px' class=wide>Two</a><style>a.wide:hover { color: rgb(255, 0, 0) }</style>"),
    )
    .with_hovers()
    .told("hover-leaves-its-kind");
    let changes = told.materials.changes.iter();
    let under = changes.filter(|change| change.state == "hover");
    let elements = under.map(|change| change.element.as_ref().map(|one| one.text.as_str()));
    assert_eq!(elements.collect::<Vec<_>>(), [Some("Two")]);
}

#[test]
fn two_links_whose_texts_are_swapped_are_paired_by_their_texts() {
    let link = |text: &str| format!("<a href=/{text} class={text}>{text}</a>");
    let page = |first: &str, second: &str| {
        format!(
            "<style>a {{ display: inline-block }} .One {{ width: 60px }} .Two {{ width: 90px }} .One:hover {{ color: rgb(255, 0, 0) }} .Two:hover {{ color: rgb(0, 0, 255) }}</style>{}{}",
            link(first),
            link(second)
        )
    };
    let told = Trial::of_bodies(&page("One", "Two"), &page("Two", "One"))
        .with_hovers()
        .told("hover-swapped");
    assert!(
        !states_of(&told).contains(&"hover"),
        "{:?}",
        states_of(&told)
    );
}

#[test]
fn of_three_alike_buttons_that_the_build_after_adds_one_is_drawn_and_compared_with_nothing() {
    let buttons = "<button>Add</button>".repeat(3);
    let style = "<style>button { all: unset; margin: 4px } button:hover { color: rgb(255, 0, 0) }</style><p>Words</p>";
    let told = Trial::of_bodies(style, &format!("{style}{buttons}"))
        .with_hovers()
        .told("hover-three-buttons");
    assert!(!states_of(&told).contains(&"hover"));
    let hovers = &told.materials.hovers;
    assert_eq!(hovers.len(), 1);
    for path in [&hovers[0].cuts.rest, &hovers[0].cuts.hover] {
        assert!(told.folder.join(path).is_file(), "{path}");
    }
}

#[test]
fn a_screen_whose_hovers_do_not_differ_is_loaded_twice() {
    let page = "<style>a:hover { color: rgb(255, 0, 0) }</style><a href=/x>More</a>";
    let trial = Trial::of_bodies(page, page)
        .in_looks(&[WIDE, NARROW])
        .with_hovers();
    assert_eq!(trial.told("hover-two-loads").materials.changes, []);
    assert_eq!((loads_of(&trial.before), loads_of(&trial.after)), (2, 2));
}

fn link_beside(word: &str) -> String {
    format!(
        "<style>a:hover {{ color: rgb(255, 0, 0) }} p {{ margin-top: 100px }}</style><a href=/x>More</a><p>{word}</p>"
    )
}

#[test]
fn a_screen_that_differs_at_rest_is_hovered_on_the_pages_of_its_second_load() {
    let trial = Trial::of_bodies(&link_beside("one"), &link_beside("two")).with_hovers();
    let told = trial.told("hover-differs-at-rest");
    assert_eq!(states_of(&told), ["rest"]);
    assert_eq!(told.materials.changes[0].texts[0].after, "two");
    assert_eq!((loads_of(&trial.before), loads_of(&trial.after)), (2, 2));
}

#[test]
fn a_screen_that_differs_at_rest_in_one_of_two_looks_is_loaded_three_times() {
    let page = |narrow: &str| {
        format!(
            "{}<script>const write = () => {{ document.querySelector('p').textContent = innerWidth < 500 ? '{narrow}' : 'one' }}; write(); addEventListener('resize', write)</script>",
            link_beside("one")
        )
    };
    let trial = Trial::of_bodies(&page("one"), &page("two"))
        .in_looks(&[WIDE, NARROW])
        .with_hovers();
    let told = trial.told("hover-differs-in-one-look");
    let changes = told.materials.changes.iter();
    let told_in = changes.map(|change| (change.state.as_str(), change.look.as_str()));
    assert_eq!(told_in.collect::<Vec<_>>(), [("rest", "narrow")]);
    assert_eq!((loads_of(&trial.before), loads_of(&trial.after)), (3, 3));
}

#[test]
fn a_new_screen_with_hovers_is_loaded_once_more_than_without() {
    let loads = |hovered: bool| {
        let mut trial = Trial::of_bodies("", &link_beside("new"));
        let alone = r#"{ "address": "/", "scene": "plain", "before": false, "after": true }"#;
        trial.screens = vec![alone.to_string()];
        if hovered {
            trial = trial.with_hovers();
        }
        trial.told(&format!("hover-new-{hovered}"));
        loads_of(&trial.after)
    };
    assert_eq!(loads(true), loads(false) + 1);
}

#[test]
fn of_two_pairs_of_one_kind_the_first_alone_is_hovered() {
    let page = |rule: &str| {
        format!(
            "<style>a {{ display: inline-block; width: 80px }} a:hover {{ color: rgb(0, 0, 255) }} {rule}</style><a href=/1>One</a> <a href=/2>Two</a>"
        )
    };
    let told = Trial::of_bodies(&page(""), &page("a + a:hover { color: rgb(255, 0, 0) }"))
        .with_hovers()
        .told("hover-two-pairs-of-one-kind");
    assert!(!states_of(&told).contains(&"hover"));
}

#[test]
fn two_pictures_of_other_heights_that_the_pointer_loads_are_a_change() {
    let app = |height: u32| {
        App::that_answers(move |asked| {
            match asked.path() {
            "/late.svg" => Answer::of(
                "image/svg+xml",
                format!("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='{height}'><rect width='100' height='{height}' fill='rgb(0,255,0)'/></svg>").into_bytes(),
            )
            .after(400),
            _ => Answer::page(
                "<style>a { display: block; width: 100px } a:hover::after { content: url(/late.svg); display: block }</style><a href=/x>More</a><p>Words</p>",
            ),
        }
        })
    };
    let told = Trial::of(app(40), app(80))
        .with_hovers()
        .told("hover-two-late-pictures");
    assert_eq!(states_of(&told), ["hover"]);
}

#[test]
fn a_layer_that_one_load_draws_by_chance_is_no_change() {
    let page = |layer: bool| {
        let drawn = if layer {
            "a:hover::after { content: ''; position: absolute; left: 0; top: 100px; width: 100px; height: 100px; background: rgb(255, 0, 0) }"
        } else {
            ""
        };
        format!("<style>{drawn}</style><a href=/x>More</a>")
    };
    let after = App::that_answers(by_load("hover-by-chance-loads", move |load| {
        page(load == 2)
    }));
    let told = Trial::of(App::of_pages(&[("/", &page(false))]), after)
        .with_hovers()
        .told("hover-by-chance");
    assert_eq!(told.materials.changes, []);
}

#[test]
fn a_load_of_the_hovers_that_shows_one_color_in_one_build_gives_no_hover() {
    let page = "<style>a:hover { color: rgb(255, 0, 0) }</style><a href=/x>More</a>";
    let before = App::that_answers(by_load("hover-one-color-loads", move |load| {
        if load == 2 {
            String::new()
        } else {
            page.to_string()
        }
    }));
    let told = Trial::of(before, App::of_pages(&[("/", page)]))
        .with_hovers()
        .told("hover-one-color");
    assert_eq!(told.materials.changes, []);
    assert_eq!(told.materials.hovers, []);
}

fn noted_where_the_pointer_enters(load: usize, links: &str) -> String {
    format!(
        "{links}<script>for (const [kind, link] of document.querySelectorAll('a').entries()) link.addEventListener('mouseenter', () => fetch(`/entered?load={load}&kind=${{kind}}`))</script>"
    )
}

#[test]
fn a_hover_that_differs_is_hovered_alone_in_a_third_load_that_is_told() {
    let style = "<style>a { display: inline-block; height: 20px } a:nth-of-type(1) { width: 60px } a:nth-of-type(2) { width: 70px } a:nth-of-type(3) { width: 80px } a:nth-of-type(4) { width: 90px } .word { display: none } a:hover .word { display: inline } a:hover { color: rgb(0, 0, 255) }</style>";
    let before = App::that_answers(by_load("hover-third-load-before", move |load| {
        noted_where_the_pointer_enters(
            load,
            &format!("{style}<a href=/1>A</a><a href=/2>B</a><a href=/3>C</a><a href=/4>D</a>"),
        )
    }));
    let after = App::that_answers(by_load("hover-third-load-after", move |load| {
        let word = if load == 1 { "first" } else { "second" };
        noted_where_the_pointer_enters(
            load,
            &format!(
                "{style}<style>a.other:hover {{ color: rgb(255, 0, 0) }}</style><a href=/1>A</a><a href=/2>B</a><a href=/3>C</a><a href=/4 class=other>D <span class=word>{word}</span></a>"
            ),
        )
    }));
    let trial = Trial::of(before, after).with_hovers();
    let told = trial.told("hover-third-load");
    let changes = &told.materials.changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    let element = changes[0].element.as_ref().unwrap();
    assert!(element.text.contains("second"), "{element:?}");
    for app in [&trial.before, &trial.after] {
        let asked = app.asked_for();
        let pages = asked.iter().filter(|address| *address == "/");
        assert_eq!(pages.count(), 3);
        let entered = asked
            .iter()
            .filter(|address| address.starts_with("/entered?load=3&"));
        assert_eq!(entered.collect::<BTreeSet<_>>().len(), 1, "{asked:?}");
    }
}

#[test]
fn a_number_under_the_pointer_that_the_server_writes_anew_differs_at_each_load() {
    let app = |ahead: usize| {
        let marks = format!("hover-number-under-loads-{ahead}");
        App::that_answers(by_load(&marks, move |load| {
            format!(
                "<style>a {{ display: block; width: 200px }} a:hover::after {{ content: '{}' }}</style><a href=/x>More </a><p>Words</p>",
                load + ahead
            )
        }))
    };
    let told = Trial::of(app(0), app(10))
        .with_hovers()
        .told("hover-number-under");
    assert_eq!(told.materials.changes, []);
    let anew = &told.materials.differs_at_each_load;
    assert_eq!(anew.len(), 1, "{anew:?}");
    assert_eq!(
        (anew[0].address.as_str(), anew[0].look.as_str()),
        ("/", "wide")
    );
    assert!(
        anew[0].places.iter().any(|place| place.top < 24),
        "{anew:?}"
    );
}

const MENU_THAT_STAYS: &str = "<style>button { all: unset } #menu { display: none; background: rgb(255, 0, 0) } #menu.open { display: block }</style><a href=/1 id=opens>Menu</a> <button>Two</button><div id=menu>Opened</div><script>opens.onmouseenter = () => menu.classList.add('open')</script>";

#[test]
fn a_menu_that_stays_in_both_builds_is_gone_from_the_pages_of_the_next_look() {
    let told = Trial::of_bodies(MENU_THAT_STAYS, MENU_THAT_STAYS)
        .in_looks(&[WIDE, NARROW])
        .with_hovers()
        .told("hover-menu-in-two-looks");
    let not_hovered = told.materials.not_hovered.iter();
    let named = not_hovered.map(|one| (one.look.as_str(), one.text.as_str()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [("wide", "Two"), ("narrow", "Two")]
    );
}

#[test]
fn a_menu_that_stays_is_gone_from_the_page_of_the_next_look() {
    let drawn = crate::support::Drawing::of_body(MENU_THAT_STAYS)
        .in_looks(&[WIDE, NARROW])
        .drawn("hovers-menu-in-two-looks");
    let not_hovered = drawn.materials.not_hovered.iter();
    let named = not_hovered.map(|one| (one.look.as_str(), one.text.as_str()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [("wide", "Two"), ("narrow", "Two")]
    );
    for hover in &drawn.materials.hovers {
        let rest = &hover.pictures.rest;
        assert!(!drawn.picture(rest).has(RED), "{rest}");
    }
    let pictures = fs::read_dir(drawn.folder.join("pictures")).unwrap();
    assert_eq!(pictures.count(), 4);
}
