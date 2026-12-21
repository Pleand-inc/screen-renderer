#![cfg(test)]

use std::fs::OpenOptions;

use crate::support::app::{Answer, App};
use crate::support::told::{Picture, Told};
use crate::support::{Drawing, Trial, folder_of, screen};

const BLUE: [u8; 3] = [0, 0, 255];

const GROWING: &str = r#"{ "name": "growing", "width": 1440, "height": 768, "touch": false, "scheme": "light", "grows": 512 }"#;

const GROWING_NARROW: &str = r#"{ "name": "growing-narrow", "width": 360, "height": 768, "touch": false, "scheme": "light", "grows": 512 }"#;

const MARGINLESS: &str = "<style>body { margin: 0 } p { margin: 0 }</style>";

fn list(height: u32) -> String {
    format!(
        "<div style='height: {}px'></div><div style='height: 20px; background: #00f'></div>",
        height - 20
    )
}

fn in_a_box(overflow: &str, inside: &str) -> String {
    format!("{MARGINLESS}<div style='height: 100vh; overflow: {overflow}'>{inside}</div>")
}

fn new_in(looks: &[&str], name: &str, body: &str) -> (Told, Vec<Picture>) {
    let mut trial = Trial::of_bodies("", body).in_looks(looks);
    trial.screens = vec![screen("/", ("plain", false, true))];
    let told = trial.told(name);
    let pictures = told.materials.new[0].pictures.iter();
    let pictures = pictures.map(|one| told.picture(&one.picture)).collect();
    (told, pictures)
}

fn new_picture(name: &str, body: &str) -> Picture {
    let (_, mut pictures) = new_in(&[GROWING], name, body);
    assert_eq!(pictures.len(), 1);
    pictures.remove(0)
}

fn texts_before(told: &Told) -> Vec<String> {
    let changes = told.materials.changes.iter();
    changes
        .flat_map(|change| change.texts.iter().map(|text| text.before.clone()))
        .collect()
}

#[test]
fn a_list_that_a_box_hides_is_drawn_to_its_last_line() {
    let picture = new_picture("grows-hidden", &in_a_box("hidden", &list(2000)));
    assert_eq!(picture.height, 2304);
    assert!(picture.has(BLUE));
}

#[test]
fn a_list_in_a_box_that_scrolls_is_drawn_to_its_last_line() {
    let picture = new_picture("grows-scrolls", &in_a_box("auto", &list(2000)));
    assert_eq!(picture.height, 2304);
    assert!(picture.has(BLUE));
}

#[test]
fn a_screen_that_fits_is_drawn_at_the_height_of_the_look() {
    let body = format!(
        "{MARGINLESS}<div style='height: 100vh; background: #00f'><p style='height: 300px'>text</p></div>"
    );
    let picture = new_picture("grows-fits", &body);
    assert_eq!(picture.height, 768);
    assert_eq!(picture.at(10, 767), [0, 0, 255, 255]);
}

#[test]
fn a_sheet_that_waits_below_the_window_leaves_the_height_of_the_look() {
    let body = format!(
        "{MARGINLESS}<p>word</p><div style='position: fixed; top: 100vh; left: 0'><p>sheet</p></div>"
    );
    assert_eq!(new_picture("grows-sheet", &body).height, 768);
}

#[test]
fn a_screen_higher_than_the_highest_window_is_named_and_its_other_look_compared() {
    let of = |word: &str| {
        in_a_box(
            "hidden",
            &format!(
                "<style>.list {{ height: 20000px }} @media (max-width: 500px) {{ .list {{ height: 500px }} }}</style><p>{word}</p><div class=list></div>"
            ),
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[GROWING, GROWING_NARROW])
        .told("grows-too-high");
    let named = told.materials.not_compared.iter();
    let named = named.map(|one| (one.look.as_str(), one.reason.as_str()));
    assert_eq!(named.collect::<Vec<_>>(), [("growing", "tooHigh")]);
    let changes = told.materials.changes.iter();
    let looks = changes.map(|change| change.look.as_str());
    assert_eq!(looks.collect::<Vec<_>>(), ["growing-narrow"]);
}

#[test]
fn a_look_alone_that_needs_more_is_drawn_higher() {
    let body = in_a_box(
        "hidden",
        "<style>.list { height: 600px } @media (max-width: 500px) { .list { height: 1500px } }</style><p>word</p><div class=list></div>",
    );
    let (_, pictures) = new_in(&[GROWING, GROWING_NARROW], "grows-one-look", &body);
    let heights = pictures.iter().map(|one| one.height);
    assert_eq!(heights.collect::<Vec<_>>(), [768, 1792]);
}

fn that_writes_its_height(inside: &str, prefix: &str) -> String {
    in_a_box(
        "hidden",
        &format!(
            "<p id=said></p>{inside}<script>const write = () => {{ said.textContent = '{prefix}' + innerHeight }}; write(); addEventListener('resize', () => setTimeout(write, 60))</script>"
        ),
    )
}

#[test]
fn a_word_that_follows_the_height_is_written_at_the_last_height() {
    let told = Trial::of_bodies(
        &that_writes_its_height(&list(2000), ""),
        &that_writes_its_height(&list(2000), "h"),
    )
    .in_looks(&[GROWING])
    .told("grows-word");
    assert_eq!(texts_before(&told), ["2304"]);
}

#[test]
fn a_page_that_is_higher_than_the_window_is_drawn_whole() {
    let body = format!("{MARGINLESS}{}", list(2000));
    let picture = new_picture("grows-document", &body);
    assert_eq!(picture.height, 2304);
    assert!(picture.has(BLUE));
}

#[test]
fn a_picture_below_the_window_is_drawn_whole() {
    let image = "<img width=100 height=100 style='display: block; margin-top: 1400px' src=\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='100' height='100'><rect width='100' height='100' fill='blue'/></svg>\">";
    let picture = new_picture("grows-image", &in_a_box("hidden", image));
    assert_eq!(picture.height, 1792);
    assert_eq!(picture.count_of(BLUE), 100 * 100);
}

#[test]
fn a_list_that_gets_longer_after_the_height_changed_is_drawn_to_its_last_line() {
    let body = in_a_box(
        "hidden",
        &format!(
            "<div id=list>{}</div><script>addEventListener('resize', () => setTimeout(() => {{ if (list.childElementCount === 2) list.insertAdjacentHTML('beforeend', `{}`) }}, 60), {{ once: true }})</script>",
            list(2000),
            list(500)
        ),
    );
    let picture = new_picture("grows-longer", &body);
    assert_eq!(picture.height, 2816);
    assert_eq!(picture.count_of(BLUE), 2 * 20 * 1440);
}

#[test]
fn a_panel_that_is_closed_is_drawn_as_high_as_its_text() {
    let body = format!(
        "{MARGINLESS}<p>word</p><div style='margin-top: 900px; height: 0; overflow: hidden'><p style='height: 400px'>text</p></div>"
    );
    assert_eq!(new_picture("grows-panel", &body).height, 1792);
}

#[test]
fn a_second_load_opens_at_the_height_that_the_first_found() {
    let of = |prefix: &str| {
        in_a_box(
            "hidden",
            &format!(
                "<p id=said></p>{}<script>said.textContent = '{prefix}' + innerHeight</script>",
                list(2000)
            ),
        )
    };
    let told = Trial::of_bodies(&of(""), &of("h"))
        .in_looks(&[GROWING])
        .told("grows-second-load");
    assert_eq!(texts_before(&told), ["2304"]);
}

#[test]
fn a_word_written_after_the_height_changed_is_in_the_first_picture() {
    let of = |late: &str| {
        in_a_box(
            "hidden",
            &format!(
                "<p id=said>early</p>{}<script>addEventListener('resize', () => {late})</script>",
                list(2000)
            ),
        )
    };
    let trial = Trial::of_bodies(
        &of("{ said.textContent = 'late' }"),
        &of("setTimeout(() => { said.textContent = 'late' }, 60)"),
    )
    .in_looks(&[GROWING]);
    let told = trial.told("grows-word-after-the-height");
    assert_eq!(told.materials.changes, []);
    let roots = |app: &App| app.asked_for().iter().filter(|one| *one == "/").count();
    assert_eq!((roots(&trial.before), roots(&trial.after)), (1, 1));
}

#[test]
fn a_menu_under_the_pointer_leaves_the_height_of_the_picture_at_rest() {
    let body = format!(
        "{MARGINLESS}<style>#menu {{ display: none; position: absolute; top: 1200px; width: 100px; height: 300px; background: #00f }} a:hover + #menu {{ display: block }}</style><a href=/x>Menu</a><div id=menu></div>{}",
        list(1000)
    );
    let drawn = Drawing::of_body(&body)
        .in_looks(&[GROWING])
        .drawn("grows-menu");
    assert_eq!(drawn.texts(), ["Menu"]);
    assert_eq!(drawn.at_rest(0).height, 1280);
    assert_eq!(drawn.under_the_pointer(0).height, 1280);
}

fn lines(count: u32) -> String {
    let lines = (1..=count).map(|line| format!("<p style='height: 20px'>line {line}</p>"));
    format!(
        "{MARGINLESS}{}<div style='position: fixed; bottom: 0; left: 0; width: 100%; height: 30px; background: #0f0'></div>",
        lines.collect::<String>()
    )
}

#[test]
fn a_list_that_is_longer_in_the_build_after_is_drawn_at_one_height_in_both() {
    let told = Trial::of_bodies(&lines(35), &lines(55))
        .in_looks(&[GROWING])
        .told("grows-both");
    let change = &told.materials.changes[0];
    assert_eq!(told.materials.changes.len(), 1);
    let heights =
        [&change.pictures.before, &change.pictures.after].map(|one| told.picture(one).height);
    assert_eq!(heights, [1280, 1280]);
    assert!(change.part.top >= 690, "{:?}", change.part);
    assert!(
        change.part.top + change.part.height <= 1250,
        "{:?}",
        change.part
    );
}

#[test]
fn a_screen_in_one_build_alone_is_drawn_as_high_as_its_content() {
    let picture = new_picture("grows-alone", &lines(100));
    assert_eq!(picture.height, 2304);
}

#[test]
fn a_list_that_is_longer_at_the_second_load_is_drawn_at_one_height_in_both() {
    let marks = folder_of("grows-second-longer-marks");
    let after = App::that_answers(move |asked| {
        if asked.path() != "/" {
            return Answer::text("");
        }
        let first = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(marks.join("first"))
            .is_ok();
        Answer::page(&lines(if first { 55 } else { 85 }))
    });
    let told = Trial::of(App::of_pages(&[("/", &lines(35))]), after)
        .in_looks(&[GROWING])
        .told("grows-second-longer");
    let change = &told.materials.changes[0];
    let heights =
        [&change.pictures.before, &change.pictures.after].map(|one| told.picture(one).height);
    assert_eq!(heights, [1792, 1792]);
}
