#![cfg(test)]

use std::fs;

use crate::support::app::{Answer, App};
use crate::support::told::{Change, Difference, Place, Sides, Told, Value};
use crate::support::{NARROW, Trial, WIDE, folder_of, screen};

const CLEAR: [u8; 4] = [0; 4];

fn told_of(name: &str, before: &str, after: &str) -> Told {
    Trial::of_bodies(before, after).told(name)
}

fn only_change(told: &Told) -> &Change {
    let [change] = &told.materials.changes[..] else {
        panic!("{:#?}", told.materials.changes)
    };
    change
}

fn difference(told: &Told, kind: &str) -> Option<Difference> {
    let mut differences = told.materials.differences.iter();
    let found = differences.find(|one| one.kind == kind || one.style.as_deref() == Some(kind));
    found.cloned()
}

fn values(difference: &Difference) -> (String, String) {
    let text = |value: &Option<Value>| match value {
        Some(Value::Text(text)) => text.clone(),
        Some(Value::Pixels(pixels)) => pixels.to_string(),
        Some(Value::Of(parts)) => format!("{parts:?}"),
        None => "none".to_string(),
    };
    (text(&difference.before), text(&difference.after))
}

fn pair(before: &str, after: &str) -> (String, String) {
    (before.to_string(), after.to_string())
}

#[test]
fn a_change_holds_its_pages_with_their_titles_and_the_screen_that_is_shown() {
    let app = |word: &'static str, title: &'static str| {
        App::that_answers(move |asked| {
            let title = if asked.path() == "/about" {
                title
            } else {
                "Goods"
            };
            Answer::page(&format!(
                "<script>document.title = '{title}'</script><p>{word}</p>"
            ))
        })
    };
    let trial = Trial::of(app("one", "About"), app("two", "About us")).on(&[
        "/list?page=1",
        "/about",
        "/list?page=2",
    ]);
    let told = trial.told("pages");
    let change = only_change(&told);
    assert_eq!(
        (
            change.number,
            change.look.as_str(),
            change.screens,
            change.places
        ),
        (1, "wide", 3, 3)
    );
    let [list, about] = &change.pages[..] else {
        panic!("{:?}", change.pages)
    };
    assert_eq!(
        (list.path.as_str(), list.address.as_str(), list.screens),
        ("/list", "/list?page=1", 2)
    );
    assert_eq!(
        (about.path.as_str(), about.address.as_str(), about.screens),
        ("/about", "/about", 1)
    );
    let titles = |before: &str, after: &str| Sides {
        before: Some(before.to_string()),
        after: Some(after.to_string()),
    };
    assert_eq!(
        (&list.titles, &about.titles),
        (&titles("Goods", "Goods"), &titles("About", "About us"))
    );
    assert_eq!(
        (&list.scenes[..], &about.scenes[..]),
        (&["plain".to_string()][..], &["plain".to_string()][..])
    );
    assert_eq!(
        (change.shown.address.as_str(), change.shown.scene.as_str()),
        ("/list?page=1", "plain")
    );
}

#[test]
fn each_path_leads_to_its_file_after_the_folder_moved_and_each_file_is_named() {
    let mut trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    trial.screens.push(screen("/new", ("plain", false, true)));
    let told = trial.told("moved");
    let moved_to = folder_of("moved-to");
    let moved = moved_to.join("out");
    fs::rename(told.folder(), &moved).unwrap();
    let change = only_change(&told);
    let mut names = vec![
        change.cuts.before.clone(),
        change.cuts.after.clone(),
        change.pictures.before.clone(),
        change.pictures.after.clone(),
    ];
    names.extend(
        told.materials.new[0]
            .pictures
            .iter()
            .map(|one| one.picture.clone()),
    );
    let mut files = Vec::new();
    for folder in ["cuts", "pictures"] {
        for entry in fs::read_dir(moved.join(folder)).unwrap() {
            files.push(format!(
                "{folder}/{}",
                entry.unwrap().file_name().into_string().unwrap()
            ));
        }
    }
    names.sort();
    files.sort();
    assert_eq!(names, files);
}

#[test]
fn the_changes_have_the_same_numbers_at_each_run() {
    let app = |menu: &str, first: &str, second: &str| {
        let of = |more: &str| format!("<p>{menu}</p><p style='margin-top: 300px'>{more}</p>");
        App::of_pages(&[("/a", &of("same")), ("/b", &of(second)), ("/c", &of(first))])
    };
    let trial =
        || Trial::of(app("menu", "one", "one"), app("MENU", "two", "three")).on(&["/b", "/c"]);
    let (first, second) = (trial().told("numbers-1"), trial().told("numbers-2"));
    assert_eq!(first.materials.changes, second.materials.changes);
    let changes = first.materials.changes.iter();
    let told = changes.map(|change| {
        (
            change.number,
            change.texts[0].after.as_str(),
            change.screens,
            change.cuts.before.as_str(),
        )
    });
    assert_eq!(
        told.collect::<Vec<_>>(),
        [
            (1, "MENU", 2, "cuts/1-before.png"),
            (2, "three", 1, "cuts/2-before.png"),
            (3, "two", 1, "cuts/3-before.png")
        ]
    );
}

#[test]
fn a_cut_holds_a_small_part_whole_and_700_pixels_of_a_high_one() {
    let app = |word: &str, color: &str| {
        let foot = "<p style='margin-top: 800px'>The foot</p>";
        let small = format!(
            "<div style='position: absolute; top: 300px; left: 480px; width: 100px; height: 24px; background: {color}'></div>{foot}"
        );
        let lines = format!("<p>{word}</p>").repeat(62);
        App::of_pages(&[
            ("/small", &small),
            (
                "/list",
                &format!("<div style='padding: 100px'>{lines}</div>"),
            ),
        ])
    };
    let high = WIDE.replace("900", "4000");
    let told = Trial::of(app("one", "#0f0"), app("two", "#00f"))
        .in_looks(&[&high])
        .on(&["/small", "/list"])
        .told("cuts");
    let [small, list] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    let place = small.cuts.place;
    assert!(small.cuts.holds_the_part);
    assert!(
        place.top <= 252
            && place.left <= 432
            && place.left + place.width >= 628
            && place.top + place.height >= 372,
        "{place:?}"
    );
    let cut = told.picture(&small.cuts.after);
    assert_eq!(
        (cut.width, cut.height),
        (
            place.width.try_into().unwrap(),
            place.height.try_into().unwrap()
        )
    );
    assert!(!list.cuts.holds_the_part);
    assert_eq!(
        (list.cuts.place.height, list.part.top - list.cuts.place.top),
        (700, 48)
    );
}

#[test]
fn a_cut_below_the_end_of_the_screen_before_is_transparent() {
    let of = |height: u32, color: &str| {
        format!(
            "<div style='height: {height}px'></div><div style='height: 50px; background: {color}'></div>"
        )
    };
    let told = told_of(
        "below",
        "<div style='height: 200px; background: #eee'></div>",
        &format!(
            "<div style='height: 200px; background: #eee'></div>{}",
            of(250, "#00f")
        ),
    );
    let change = only_change(&told);
    let (before, after) = (
        told.picture(&change.cuts.before),
        told.picture(&change.cuts.after),
    );
    assert_eq!((before.width, before.height), (after.width, after.height));
    assert!(after.has([0, 0, 255]));
    assert_eq!(before.at(0, before.height - 1), CLEAR);
}

#[test]
fn one_style_on_many_screens_is_told_once() {
    let app = |size: u32| {
        App::that_answers(move |asked| {
            let style = format!(
                "<style>.big {{ font-size: {size}px }} button {{ display: block }}</style>"
            );
            let body = match asked.path() {
                "/list" => format!(
                    "<h2>Goods</h2>{}",
                    (1..=6)
                        .map(|number| format!("<p class=big>Thing {number}</p>"))
                        .collect::<Vec<_>>()
                        .concat()
                ),
                _ => "<p class=big>We</p><p class=big>You</p><button class=big>Ask</button>"
                    .to_string(),
            };
            Answer::page(&format!("{style}{body}"))
        })
    };
    let mut trial = Trial::of(app(16), app(18)).in_looks(&[WIDE, NARROW]);
    trial.scenes =
        r#"{ "name": "first", "cookies": [] }, { "name": "second", "cookies": [] }"#.to_string();
    trial.screens = ["/list", "/about"]
        .iter()
        .flat_map(|address| {
            [
                screen(address, ("first", true, true)),
                screen(address, ("second", true, true)),
            ]
        })
        .collect();
    let told = trial.told("one-style");
    let size = difference(&told, "font-size").unwrap();
    assert_eq!(values(&size), pair("16px", "18px"));
    assert_eq!((size.kind.as_str(), size.elements), ("style", 9));
    assert_eq!(
        (&size.pages[..], &size.looks[..], &size.scenes[..]),
        (
            &["/list".to_string(), "/about".to_string()][..],
            &["wide".to_string(), "narrow".to_string()][..],
            &["first".to_string(), "second".to_string()][..]
        )
    );
    let named = size
        .named
        .iter()
        .map(|one| (one.tag.as_str(), one.text.as_str(), one.heading.as_str()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [
            ("p", "Thing 1", "Goods"),
            ("p", "Thing 2", "Goods"),
            ("p", "Thing 3", "Goods"),
            ("p", "Thing 4", "Goods"),
            ("button", "Ask", "")
        ]
    );
}

#[test]
fn the_text_of_a_field_is_its_value_or_its_placeholder() {
    let told = told_of(
        "fields",
        "<input placeholder=Name><input value=one><textarea>long</textarea>",
        "<input placeholder=Title><input value=two><textarea>short</textarea>",
    );
    let texts = told.materials.differences.iter().map(|one| {
        assert_eq!(one.kind, "text");
        values(one)
    });
    assert_eq!(
        texts.collect::<Vec<_>>(),
        [
            pair("Name", "Title"),
            pair("one", "two"),
            pair("long", "short")
        ]
    );
}

#[test]
fn a_picture_that_became_wider_is_told_with_its_size() {
    let of = |width: u32| {
        format!(
            "<div style='height: 60px'><canvas width={width} height=50 style='background: #00f'></canvas></div>"
        )
    };
    let told = told_of("wider", &of(100), &of(120));
    assert_eq!(told.kinds(), ["size"]);
    let size = &told.materials.differences[0];
    assert_eq!(
        (size.named[0].tag.as_str(), values(size)),
        (
            "canvas",
            pair(
                r#"{"height": 50, "width": 100}"#,
                r#"{"height": 50, "width": 120}"#
            )
        )
    );
}

#[test]
fn an_element_that_only_moved_has_no_difference() {
    let of = |gap: u32| {
        format!(
            "<div style='display: flex; column-gap: {gap}px'><b>First</b><button>Move</button></div>"
        )
    };
    let told = told_of("only-moved", &of(10), &of(50));
    assert_eq!(told.kinds(), ["column-gap"]);
    assert_eq!(values(&told.materials.differences[0]), pair("10px", "50px"));
}

#[test]
fn a_color_that_is_taken_over_is_told_of_the_element_above() {
    let of = |color: &str| {
        format!(
            "<section style='color: {color}'>{}</section>",
            "<p>line</p>".repeat(10)
        )
    };
    let told = told_of("taken-over", &of("#000"), &of("#00f"));
    assert_eq!(told.kinds(), ["color"]);
    let color = &told.materials.differences[0];
    assert_eq!(
        (color.elements, color.named[0].tag.as_str()),
        (1, "section")
    );
}

#[test]
fn a_gap_is_told_without_the_size_of_what_holds_it() {
    let of = |gap: u32| {
        format!(
            "<main><div style='display: grid; row-gap: {gap}px'><h2>Goods</h2><ul><li>One</ul></div></main>"
        )
    };
    let told = told_of("gap", &of(8), &of(12));
    assert_eq!(told.kinds(), ["row-gap"]);
    assert_eq!(values(&told.materials.differences[0]), pair("8px", "12px"));
}

#[test]
fn what_has_no_elements_of_its_own_is_told_with_its_cuts_alone() {
    let of = |color: &str, word: &str| {
        format!(
            "<style>.said::before {{ content: '{word} ' }} body > :not(style, script) {{ display: block; margin: 0 0 80px; height: 40px }}</style>
            <svg width=40 height=40><rect width=40 height=40 fill='{color}'></rect></svg>
            <iframe srcdoc='<p>{word}</p>' width=200 style='border: 0'></iframe>
            <div id=host></div><script>document.querySelector('#host').attachShadow({{ mode: 'open' }}).innerHTML = '<p>{word}</p>'</script>
            <p class=said>same</p>
            <p style='color: {color}'>colored</p>"
        )
    };
    let told = told_of("four", &of("#000", "one"), &of("#00f", "two"));
    assert_eq!(
        told.materials.changes.len(),
        5,
        "{:#?}",
        told.materials.changes
    );
    assert_eq!(told.kinds(), ["color"]);
    assert!(
        told.materials
            .changes
            .iter()
            .all(|change| told.picture(&change.cuts.before) != told.picture(&change.cuts.after))
    );
}

fn card(style: &str, inside: &str) -> String {
    format!(
        "<style>.card {{ position: relative; margin: 100px; width: 200px; height: 100px; border: 0 }} button {{ display: block; box-sizing: border-box; border: 1px solid; padding: 0; width: 100px; height: 30px; {style} }}</style><div class=card>{inside}</div>"
    )
}

#[test]
fn a_new_button_that_stands_out_of_its_card_is_told_on_each_side() {
    for (name, style) in [
        ("right", "margin-left: 141px"),
        ("left", "margin-left: -41px"),
    ] {
        let told = told_of(
            &format!("out-{name}"),
            &card(style, ""),
            &card(style, "<button>Buy</button>"),
        );
        let overflows = told
            .materials
            .differences
            .iter()
            .filter(|one| one.kind == "overflow")
            .collect::<Vec<_>>();
        let of_the_button = overflows
            .iter()
            .find(|one| one.named[0].tag == "button")
            .unwrap_or_else(|| panic!("{name} {overflows:?}"));
        assert_eq!(values(of_the_button), pair("0", "41"), "{name}");
        assert_eq!(overflows.len(), 1, "{name} {overflows:?}");
    }
}

#[test]
fn an_overflow_is_told_when_it_became_another_one() {
    let wide = |pixels: u32, color: &str, width: u32| {
        format!(
            "<p style='width: {width}px; color: {color}; white-space: nowrap; overflow: hidden'><span style='display: inline-block; width: {pixels}px'>text</span></p>"
        )
    };
    let of = |color: &str, width: u32| {
        format!(
            "{}<div style='height: 200px'></div>{}",
            wide(141, color, 100),
            wide(112, "#000", width)
        )
    };
    let told = told_of("before-and-after", &of("#000", 100), &of("#00f", 112));
    assert_eq!(
        difference(&told, "color").map(|color| color.elements),
        Some(1)
    );
    let overflows = told
        .materials
        .differences
        .iter()
        .filter(|one| one.kind == "overflow")
        .collect::<Vec<_>>();
    assert!(
        overflows.iter().all(|one| values(one) == pair("12", "0")),
        "{overflows:?}"
    );
    assert!(!overflows.is_empty(), "{:?}", told.materials.differences);
}

#[test]
fn a_text_that_is_higher_than_its_box_does_not_overflow() {
    let of = |size: u32| {
        format!(
            "<p style='height: 24px; width: 300px; font-size: {size}px; line-height: 44px'>text</p>"
        )
    };
    let told = told_of("higher-than-its-box", &of(16), &of(30));
    assert_eq!(told.kinds(), ["font-size"]);
}

#[test]
fn a_text_that_is_one_pixel_wider_than_its_box_does_not_overflow() {
    let of = |one: u32, two: u32| {
        let line = |inner: u32| {
            format!(
                "<p style='width: 200px'><i style='display: block; width: {inner}px'>text {inner}</i></p>"
            )
        };
        format!("{}{}", line(one), line(two))
    };
    let told = told_of("one-pixel", &of(200, 200), &of(201, 202));
    let overflows = told.materials.differences.iter();
    let overflows = overflows.filter(|one| one.kind == "overflow");
    let overflows = overflows.map(|one| (one.named[0].text.as_str(), values(one)));
    assert_eq!(
        overflows.collect::<Vec<_>>(),
        [("text 202", pair("0", "2"))]
    );
}

#[test]
fn what_does_not_fit_in_a_new_screen_is_told_with_its_look() {
    let body = "<style>.card { width: 400px } b { display: block; width: 100px } @media (max-width: 400px) { .card { width: 59px } }</style><div class=card><b>1,200</b></div>";
    let mut trial = Trial::of_bodies("", body).in_looks(&[WIDE, NARROW]);
    trial.screens = vec![screen("/", ("plain", false, true))];
    let told = trial.told("new-out");
    let of_the_amount = told
        .materials
        .differences
        .iter()
        .find(|one| one.named[0].tag == "b")
        .unwrap();
    assert_eq!(
        (of_the_amount.kind.as_str(), values(of_the_amount)),
        ("overflow", pair("0", "41"))
    );
    assert_eq!(
        (&of_the_amount.looks[..], &of_the_amount.pages[..]),
        (&["narrow".to_string()][..], &["/".to_string()][..])
    );
}

#[test]
fn a_text_that_broke_into_short_lines_is_told_at_the_bound_alone() {
    let of = |broken: &str, width: u32| {
        format!(
            "<style>br {{ display: {broken} }}</style>
            <p>ab<br>cd<br>ef</p><p>ab<br>cd<br>efg</p><p>ab<br>cd</p>
            <div style='width: {width}px'>a <b>bold word</b> <b>another one</b> <b>third words</b></div>"
        )
    };
    let told = told_of("lines", &of("none", 900), &of("inline", 100));
    let lines = told
        .materials
        .differences
        .iter()
        .filter(|one| one.kind == "lines")
        .collect::<Vec<_>>();
    let [one] = &lines[..] else {
        panic!("{lines:?}")
    };
    assert_eq!((one.named[0].text.as_str(), one.elements), ("abcdef", 1));
    assert_eq!(values(one).1, r#"{"characters": 6, "lines": 3}"#);
}

#[test]
fn a_text_that_was_broken_before_is_not_told() {
    let of = |color: &str| {
        format!(
            "<p style='width: 22px; word-break: break-all; font: 20px/24px monospace; color: {color}'>가나다라마</p>"
        )
    };
    assert_eq!(
        told_of("was-broken", &of("#000"), &of("#00f")).kinds(),
        ["color"]
    );
}

#[test]
fn a_new_button_and_a_new_screen_tell_their_broken_text() {
    let button = "<style>button { display: block; width: 24px; padding: 0; border: 0; word-break: break-all; font: 20px/24px monospace }</style><button>가나다라마</button>";
    let app =
        |body: &str| App::of_pages(&[("/old", &format!("<p>same</p>{body}")), ("/new", button)]);
    let mut trial = Trial::of(app(""), app(button));
    trial.screens = vec![
        screen("/old", ("plain", true, true)),
        screen("/new", ("plain", false, true)),
    ];
    let told = trial.told("broken-new");
    let lines = difference(&told, "lines").unwrap();
    assert_eq!(values(&lines).1, r#"{"characters": 5, "lines": 5}"#);
    assert_eq!(lines.pages, ["/old", "/new"]);
}

#[test]
fn each_of_two_changes_names_the_difference_that_explains_it() {
    let of = |gap: u32, color: &str| {
        format!(
            "<div style='display: grid; row-gap: {gap}px; height: 100px; align-content: start'><h2>Goods</h2><p>First</p></div><p style='margin-top: 300px; color: {color}'>A line at the foot</p>"
        )
    };
    let told = told_of("two-differences", &of(8, "#000"), &of(20, "#00f"));
    let [heading, foot] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    let (gap, color) = (
        difference(&told, "row-gap").unwrap().number,
        difference(&told, "color").unwrap().number,
    );
    let named = |change: &Change| {
        change
            .differences
            .iter()
            .map(|one| one.difference)
            .collect::<Vec<_>>()
    };
    assert_eq!((named(heading), named(foot)), (vec![gap], vec![color]));
    let place = Some(Place {
        top: 0,
        left: 0,
        width: 1440,
        height: 100,
    });
    assert_eq!(
        heading.differences[0].places,
        Sides {
            before: place,
            after: place
        }
    );
}

#[test]
fn an_element_that_is_new_has_no_place_before_and_one_that_is_gone_none_after() {
    let of = |first: &str, last: &str| {
        format!("<div style='height: 300px'>{first}</div><div style='height: 100px'>{last}</div>")
    };
    let told = told_of(
        "new-and-gone",
        &of("", "<p>gone</p>"),
        &of("<button>new</button>", ""),
    );
    let [new, gone] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    let places = |change: &Change| {
        (
            change.differences[0].places.before.is_some(),
            change.differences[0].places.after.is_some(),
        )
    };
    assert_eq!((places(new), places(gone)), ((false, true), (true, false)));
    assert_eq!(
        values(&difference(&told, "new").unwrap()),
        pair("none", "new")
    );
    assert_eq!(
        values(&difference(&told, "gone").unwrap()),
        pair("gone", "none")
    );
}

#[test]
fn a_picture_that_was_replaced_names_no_difference_and_its_screen_is_told() {
    let app = |color: &'static str, padding: u32| {
        App::that_answers(move |asked| {
            match asked.path() {
            "/picture.svg" => Answer::of("image/svg+xml", format!("<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'><rect width='100' height='100' fill='{color}'/></svg>").into_bytes()),
            _ => Answer::page(&format!("<section style='height: 400px; box-sizing: border-box; padding: 0 0 {padding}px'><img src=/picture.svg></section>")),
        }
        })
    };
    let told = Trial::of(app("#0f0", 0), app("#00f", 20)).told("replaced");
    let change = only_change(&told);
    assert_eq!(change.differences, []);
    assert_eq!(change.without_a_difference.len(), 1);
    assert_eq!(
        difference(&told, "padding").map(|one| one.elements),
        Some(1)
    );
}

#[test]
fn of_two_screens_the_one_without_a_difference_is_named() {
    let app = |style: &'static str, text: &'static str| {
        App::that_answers(move |asked| match asked.path() {
            "/first" => Answer::page(&format!(
                "<div style='height: 48px; background: {style}'></div><p>foot</p>"
            )),
            _ => Answer::page(&format!(
                "<svg width=1440 height=48 style='display: block'><rect width=1440 height=48 fill='{text}'></rect></svg><p>foot</p>"
            )),
        })
    };
    let told = Trial::of(app("#0f0", "#0f0"), app("#00f", "#00f"))
        .on(&["/second", "/first"])
        .told("one-of-two");
    let change = only_change(&told);
    let without = change
        .without_a_difference
        .iter()
        .map(|one| one.address.as_str());
    assert_eq!(without.collect::<Vec<_>>(), ["/second"]);
    assert_eq!(change.shown.address, "/first");
    assert_eq!(change.differences.len(), 1);
}

#[test]
fn a_changed_word_has_its_place_and_one_that_stayed_has_none() {
    let of = |word: &str| {
        format!(
            "<p style='margin: 60px'>행사나 새 <b style='font-weight: 400; background: #00f; color: #00f'>{word}</b> 알리기</p><p>{word} <i></i></p>"
        )
    };
    let told = told_of(
        "word",
        "<p style='margin: 60px'>행사나 새 상품 알리기</p>",
        "<p style='margin: 60px'>행사나 새 제품 알리기</p>",
    );
    let text = &only_change(&told).texts[0];
    assert_eq!(
        (text.before.as_str(), text.after.as_str()),
        ("행사나 새 상품 알리기", "행사나 새 제품 알리기")
    );
    let marked = told_of("word-marked", "<p>-</p>", &of("제품"));
    let picture = marked.picture(&only_change(&marked).pictures.after);
    let [place] = &text.places.after[..] else {
        panic!("{text:?}")
    };
    let (left, right) = (
        usize::try_from(place.left).unwrap(),
        usize::try_from(place.left + place.width).unwrap(),
    );
    let top = usize::try_from(place.top + 1).unwrap();
    assert!(picture.at(left + 1, top)[2] == 255 && picture.at(right - 2, top)[2] == 255);
    assert_eq!(
        (picture.at(left - 2, top), picture.at(right + 2, top)),
        ([255; 4], [255; 4])
    );
    assert_eq!(text.places.before.len(), 1);
}

#[test]
fn words_that_were_added_have_one_place_in_each_line() {
    let told = told_of("added", "<p>Tell</p>", "<p>Tell them now</p>");
    let text = &only_change(&told).texts[0];
    assert_eq!((text.places.before.len(), text.places.after.len()), (0, 1));
    let broken = told_of(
        "broken",
        "<p style='width: 120px'>Tell</p>",
        "<p style='width: 120px; word-break: break-all'>Tell themallofthemnow</p>",
    );
    let text = &only_change(&broken).texts[0];
    let [first, second] = &text.places.after[..] else {
        panic!("{text:?}")
    };
    assert!(
        second.top >= first.top + 24 && first.left > 0 && second.left == 0,
        "{text:?}"
    );
}

#[test]
fn a_word_below_the_end_of_the_cut_has_a_place_on_the_whole_picture() {
    let of = |word: &str, color: &str| {
        let line = |number: u32| format!("<p>{}</p>", if number == 37 { word } else { "line" });
        format!(
            "<div style='background: {color}'>{}</div>",
            (0..62).map(line).collect::<Vec<_>>().concat()
        )
    };
    let high = WIDE.replace("900", "4000");
    let told = Trial::of_bodies(&of("one", "#fff"), &of("two", "#def"))
        .in_looks(&[&high])
        .told("below-the-cut");
    let change = only_change(&told);
    let place = change.texts[0].places.after[0];
    assert_eq!(place.top, 37 * 24 + 3);
    assert!(place.top > change.cuts.place.top + change.cuts.place.height);
}

#[test]
fn words_are_gathered_by_texts_with_their_pages_and_changes() {
    let app = |word: &'static str| {
        App::that_answers(move |asked| {
            let texts: &[&str] = if asked.path() == "/list" {
                &["새 {}을 넣기", "{}은 셋", "{}."]
            } else {
                &["모든 {}"]
            };
            let texts = texts.iter().map(|text| {
                format!(
                    "<p style='margin: 0 0 100px'>{}</p>",
                    text.replace("{}", word)
                )
            });
            Answer::page(&texts.collect::<Vec<_>>().concat())
        })
    };
    let trial = Trial::of(app("상품"), app("제품"))
        .in_looks(&[WIDE, NARROW])
        .on(&["/list?page=1", "/list?page=2", "/about"]);
    let told = trial.told("gathered");
    let [word] = &told.materials.words[..] else {
        panic!("{:?}", told.materials.words)
    };
    assert_eq!(
        (word.before.as_deref(), word.after.as_deref(), word.texts),
        (Some("상품"), Some("제품"), 4)
    );
    assert_eq!(word.pages, ["/about", "/list"]);
    let numbers = told.materials.changes.iter().map(|change| change.number);
    assert_eq!(word.changes, numbers.collect::<Vec<_>>());
    assert!(word.changes.len() >= 2);
}

#[test]
fn a_word_that_was_added_and_taken_out_is_told_once_for_each() {
    let of = |added: &str, gone: &str| {
        let added = (0..12)
            .map(|number| format!("<p>Thing{number}{added}</p>"))
            .collect::<Vec<_>>()
            .concat();
        let gone = (0..2)
            .map(|number| format!("<p>Other{number}{gone}</p>"))
            .collect::<Vec<_>>()
            .concat();
        format!("{added}<div style='height: 100px'></div>{gone}")
    };
    let told = told_of("added-and-gone", &of("", " free"), &of(" free", ""));
    let words = told.materials.words.iter().map(|word| {
        (
            word.before.as_deref(),
            word.after.as_deref(),
            word.texts,
            &word.changes[..],
        )
    });
    assert_eq!(
        words.collect::<Vec<_>>(),
        [
            (None, Some("free"), 12, &[1][..]),
            (Some("free"), None, 2, &[2][..])
        ]
    );
}

#[test]
fn a_new_screen_and_one_that_is_gone_are_told_with_a_picture_for_each_look() {
    let app = || App::of_pages(&[("/new", "<p>new</p>"), ("/gone", "<p>gone</p>")]);
    let mut trial = Trial::of(app(), app()).in_looks(&[WIDE, NARROW]);
    trial.screens = vec![
        screen("/new", ("plain", false, true)),
        screen("/gone", ("plain", true, false)),
    ];
    let told = trial.told("alone");
    for (alone, address) in [
        (&told.materials.new, "/new"),
        (&told.materials.gone, "/gone"),
    ] {
        let [alone] = &alone[..] else {
            panic!("{alone:?}")
        };
        assert_eq!(alone.title, "A page");
        assert_eq!(
            (
                alone.screens[0].address.as_str(),
                alone.screens[0].scene.as_str(),
                alone.screens.len()
            ),
            (address, "plain", 1)
        );
        let widths = alone
            .pictures
            .iter()
            .map(|one| (one.look.as_str(), told.picture(&one.picture).width));
        assert_eq!(
            widths.collect::<Vec<_>>(),
            [("wide", 1440), ("narrow", 360)]
        );
    }
}

#[test]
fn a_new_screen_and_one_that_is_gone_are_not_counted_among_those_not_compared() {
    let app = || {
        App::of_pages(&[
            ("/same", "<p>same</p>"),
            ("/new", "<p>new</p>"),
            ("/gone", "<p>gone</p>"),
        ])
    };
    let mut trial = Trial::of(app(), app());
    trial.screens = vec![
        screen("/same", ("plain", true, true)),
        screen("/new", ("plain", false, true)),
        screen("/gone", ("plain", true, false)),
    ];
    let folder = folder_of("counted-alone");
    let outcome = trial
        .tried_in(&folder)
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(
        (
            outcome.compared,
            outcome.new,
            outcome.gone,
            outcome.not_compared
        ),
        (1, 1, 1, 0)
    );
}

#[test]
fn new_screens_that_look_the_same_in_each_look_stand_there_once() {
    let narrow = |word: &str| {
        format!(
            "<style>b {{ display: none }} @media (max-width: 400px) {{ b {{ display: block }} }}</style><p>wide</p><b>{word}</b>"
        )
    };
    let app = App::of_pages(&[
        ("/same", "<p>same</p>"),
        ("/one", &narrow("one")),
        ("/two", &narrow("two")),
    ]);
    let mut trial = Trial::of(App::of_pages(&[]), app).in_looks(&[WIDE, NARROW]);
    trial.scenes =
        r#"{ "name": "first", "cookies": [] }, { "name": "second", "cookies": [] }"#.to_string();
    trial.screens = [
        ("/same", "first"),
        ("/same", "second"),
        ("/one", "first"),
        ("/two", "first"),
    ]
    .iter()
    .map(|(address, scene)| screen(address, (scene, false, true)))
    .collect();
    let told = trial.told("look-the-same");
    let screens = told.materials.new.iter().map(|one| {
        one.screens
            .iter()
            .map(|one| format!("{} {}", one.address, one.scene))
            .collect::<Vec<_>>()
    });
    assert_eq!(
        screens.collect::<Vec<_>>(),
        [
            vec!["/same first", "/same second"],
            vec!["/one first"],
            vec!["/two first"]
        ]
    );
    assert_eq!(told.materials.files.pictures.files, 6);
}

#[test]
fn the_materials_say_what_was_compared_with_what_and_when() {
    let app = |word: &str| {
        let word = format!("<p>{word}</p>");
        App::of_pages(&[
            ("/1", &word),
            ("/2", &format!("{word}{word}")),
            ("/3", "<p>a</p>"),
            ("/4", "<p>b</p>"),
            ("/5", "<p>c</p>"),
            ("/6", ""),
        ])
    };
    let trial = Trial::of(app("one"), app("two")).on(&["/1", "/2", "/3", "/4", "/5", "/6"]);
    let told = trial.told("said");
    let materials = &told.materials;
    assert_eq!(
        (
            materials.compared,
            materials.not_compared.len(),
            materials.version
        ),
        (5, 1, 1)
    );
    assert_eq!(
        (materials.tool.as_str(), materials.engine.as_str()),
        (env!("CARGO_PKG_VERSION"), "159.0.8154.112")
    );
    assert_eq!(
        (&materials.before, &materials.after),
        (&trial.before.origin, &trial.after.origin)
    );
    assert_eq!(
        (
            materials.begun_at.len(),
            materials.looks.len(),
            materials.looks[0].width
        ),
        (20, 1, 1440)
    );
    for (folder, counted) in [
        ("cuts", &materials.files.cuts),
        ("pictures", &materials.files.pictures),
    ] {
        let files = fs::read_dir(told.folder().join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().metadata().unwrap().len())
            .collect::<Vec<_>>();
        assert_eq!(
            (counted.files, counted.bytes),
            (files.len(), files.iter().sum()),
            "{folder}"
        );
    }
}

#[test]
fn a_screen_that_ends_at_another_address_is_compared_and_told_with_it() {
    let app = |moved: bool| {
        App::that_answers(move |asked| match asked.path() {
            "/orders" => Answer::sent_on_to("/sign-in"),
            "/goods" if moved => Answer::sent_on_to("/sign-in"),
            path => Answer::page(&format!("<p>{path}</p>")),
        })
    };
    let told = Trial::of(app(false), app(true))
        .on(&["/orders", "/goods", "/plain?page=1"])
        .told("sign-in");
    assert_eq!(told.materials.compared, 3);
    let ended = told.materials.ended_elsewhere.iter().map(|one| {
        (
            one.address.as_str(),
            one.before.as_deref(),
            one.after.as_deref(),
        )
    });
    assert_eq!(
        ended.collect::<Vec<_>>(),
        [
            ("/orders", Some("/sign-in"), Some("/sign-in")),
            ("/goods", None, Some("/sign-in"))
        ]
    );
}
