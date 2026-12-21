#![cfg(test)]

use std::fs::OpenOptions;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::support::app::{Answer, App, Asked};
use crate::support::command::{
    asked_of_the_engine, comparing, ended, engine_that_notes_what_it_is_asked,
};
use crate::support::told::Told;
use crate::support::{NARROW, Trial, WIDE, folder_of, screen, that_writes};

const BLUE: [u8; 3] = [0, 0, 255];

const MIDDLE: &str =
    r#"{ "name": "middle", "width": 720, "height": 900, "touch": false, "scheme": "light" }"#;

fn loads_of(trial: &Trial) -> (usize, usize) {
    (
        trial.before.asked_for().len(),
        trial.after.asked_for().len(),
    )
}

fn texts_after(told: &Told) -> Vec<String> {
    let changes = told.materials.changes.iter();
    changes
        .flat_map(|change| change.texts.iter().map(|text| text.after.clone()))
        .collect()
}

fn by_load(first: &str, later: &str) -> impl Fn(&Asked) -> Answer + Clone + Send + 'static + use<> {
    let (first, later) = (first.to_string(), later.to_string());
    move |asked| Answer::page(if asked.number == 0 { &first } else { &later })
}

fn assert_that_the_first_pictures_agree(name: &str, (before, after): (App, App)) -> Trial {
    let trial = Trial::of(before, after);
    let told = trial.told(name);
    assert_eq!(
        (told.materials.compared, told.materials.changes.len()),
        (1, 0),
        "{name}"
    );
    assert_eq!(
        trial
            .before
            .asked_for()
            .iter()
            .filter(|one| *one == "/")
            .count(),
        1,
        "{name}"
    );
    trial
}

fn page_of(body: &str) -> App {
    App::of_pages(&[("/", body)])
}

fn loads_of_the_root(trial: &Trial) -> (usize, usize) {
    let of = |app: &App| app.asked_for().iter().filter(|one| *one == "/").count();
    (of(&trial.before), of(&trial.after))
}

#[test]
fn a_screen_of_one_color_in_each_build_with_two_colors_is_named_after_one_load() {
    let app = |color: &str| {
        let filled = format!("<style>html {{ background: {color} }}</style>");
        App::of_pages(&[("/", &filled), ("/word", "<p>word</p>")])
    };
    let trial = Trial::of(app("rgb(255, 255, 255)"), app("rgb(0, 0, 0)")).on(&["/", "/word"]);
    let told = trial.told("two-colors");
    let named = told.materials.not_compared.iter();
    let named = named.map(|one| (one.address.as_str(), one.reason.as_str()));
    assert_eq!(named.collect::<Vec<_>>(), [("/", "oneColor")]);
    assert_eq!(loads_of_the_root(&trial), (1, 1));
}

#[test]
fn a_difference_too_small_to_be_seen_takes_one_load() {
    let box_of = |red: u8| {
        format!(
            "<p>same</p><div style='width: 10px; height: 10px; background: rgb({red}, 100, 100)'></div>"
        )
    };
    let trial = Trial::of_bodies(&box_of(100), &box_of(104));
    assert_eq!(trial.told("too-small").materials.changes, []);
    assert_eq!(loads_of(&trial), (1, 1));
}

#[test]
fn a_screen_that_did_not_change_is_loaded_once_for_all_looks() {
    let trial = Trial::of_bodies("<p>one</p>", "<p>one</p>").in_looks(&[WIDE, MIDDLE, NARROW]);
    assert_eq!(trial.told("unchanged").materials.changes, []);
    assert_eq!(loads_of(&trial), (1, 1));
}

#[test]
fn a_change_in_one_look_is_told_in_that_look_alone() {
    let of = |word: &str| {
        format!(
            "<style>b {{ display: none }} @media (max-width: 400px) {{ b {{ display: block }} }}</style><p>same</p><b>{word}</b>"
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[WIDE, NARROW])
        .told("one-look");
    let looks = told
        .materials
        .changes
        .iter()
        .map(|change| change.look.as_str());
    assert_eq!(looks.collect::<Vec<_>>(), ["narrow"]);
}

#[test]
fn what_only_a_load_in_another_look_draws_is_not_compared() {
    let of = |word: &str| {
        format!("<p>same</p><script>if (innerWidth < 400) document.body.append('{word}')</script>")
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[WIDE, NARROW])
        .told("word-of-a-menu");
    assert_eq!(told.materials.changes, []);
}

#[test]
fn a_first_picture_holds_a_word_that_is_written_shortly_after_the_load() {
    let late = "<p>early</p><script>setTimeout(() => { document.querySelector('p').textContent = 'late' }, 60)</script>";
    assert_that_the_first_pictures_agree("shortly", (page_of("<p>late</p>"), page_of(late)));
}

#[test]
fn a_first_picture_holds_a_word_that_comes_with_a_request() {
    let app = |word: &'static str| {
        App::that_answers(move |asked| match asked.path() {
            "/word" => Answer::text(word).after(400),
            _ => Answer::page(
                "<p>waiting</p><script>fetch('/word').then((answer) => answer.text()).then((word) => { document.querySelector('p').textContent = word })</script>",
            ),
        })
    };
    assert_eq!(
        texts_after(&Trial::of(app("one"), app("two")).told("request")),
        ["two"]
    );
    assert_that_the_first_pictures_agree("request-first", (page_of("<p>one</p>"), app("one")));
}

#[test]
fn a_first_picture_shows_a_font_that_comes_late() {
    let app = |late: u64| {
        App::that_answers(move |asked| match asked.path() {
            "/boxes.ttf" => {
                Answer::of("font/ttf", include_bytes!("boxes.ttf").to_vec()).after(late)
            }
            _ => Answer::page(
                "<style>@font-face { font-family: Boxes; src: url(/boxes.ttf); font-display: swap } p { font: 40px Boxes, serif }</style><p>AAAA</p>",
            ),
        })
    };
    assert_that_the_first_pictures_agree("font", (app(0), app(400)));
    let other = page_of("<style>p { font: 40px serif }</style><p>AAAA</p>");
    let told = Trial::of(other, app(400)).told("font-shown");
    let picture = told.picture(&told.materials.changes[0].pictures.after);
    assert_eq!(
        (picture.at(5, 20), picture.at(1, 20), picture.at(45, 20)),
        ([0, 0, 0, 255], [255; 4], [0, 0, 0, 255])
    );
}

#[test]
fn a_first_picture_holds_a_word_that_is_written_after_the_width_changed() {
    let late = "<p>wide</p><script>addEventListener('resize', () => setTimeout(() => { document.querySelector('p').textContent = 'resized' }, 60))</script>";
    let now = "<p>wide</p><script>addEventListener('resize', () => { document.querySelector('p').textContent = 'resized' })</script>";
    let trial = Trial::of_bodies(now, late).in_looks(&[WIDE, NARROW]);
    assert_eq!(trial.told("width").materials.changes, []);
    assert_eq!(loads_of(&trial), (1, 1));
}

const COUNTER: &str = "<p id=said>0</p><script>let count = 0; setInterval(() => { count += 1; said.textContent = count }, 50)</script>";

const COUNT_AFTER_TEN_ROUNDS: &str = "300";

fn texts_before(told: &Told) -> Vec<String> {
    let changes = told.materials.changes.iter();
    changes
        .flat_map(|change| change.texts.iter().map(|text| text.before.clone()))
        .collect()
}

fn app_with_a_request_that_does_not_end(body: &'static str) -> App {
    App::that_answers(move |asked| match asked.path() {
        "/never" => Answer::text("").after(60_000),
        _ => Answer::page(body),
    })
}

const OPEN: &str = "<p>open</p><script>fetch('/never')</script>";

#[test]
fn a_page_that_never_rests_gives_its_first_picture_after_ten_rounds_or_five_seconds() {
    let app = |moving: &'static str| {
        App::that_answers(move |asked| match asked.path() {
            "/never" => Answer::text("").after(60_000),
            "/open" => Answer::page(OPEN),
            _ => Answer::page(moving),
        })
    };
    let trial = Trial::of(app(COUNTER), app("<p id=said>-</p>")).on(&["/moving", "/open"]);
    let begun = Instant::now();
    let told = trial.told("never-rests");
    let took = begun.elapsed();
    assert_eq!(told.materials.compared, 2);
    assert_eq!(texts_before(&told), [COUNT_AFTER_TEN_ROUNDS]);
    assert!(
        took > Duration::from_secs(5) && took < Duration::from_secs(9),
        "{took:?}"
    );
}

#[test]
fn a_first_picture_at_the_second_look_waits_five_seconds_for_a_request_that_stays_open() {
    let trial = Trial::of(
        app_with_a_request_that_does_not_end(OPEN),
        app_with_a_request_that_does_not_end(OPEN),
    )
    .in_looks(&[WIDE, NARROW]);
    let begun = Instant::now();
    let told = trial.told("open-at-the-second-look");
    let took = begun.elapsed();
    assert_eq!(
        (told.materials.compared, told.materials.changes.len()),
        (1, 0)
    );
    assert!(
        took > Duration::from_secs(10) && took < Duration::from_secs(13),
        "{took:?}"
    );
}

#[test]
fn a_first_picture_holds_a_word_that_a_timer_writes_from_an_answer() {
    let app = App::that_answers(|asked| match asked.path() {
        "/word" => Answer::text("word").after(400),
        _ => Answer::page(
            "<p id=said>-</p><script>let word; fetch('/word').then((answer) => answer.text()).then((text) => { word = text }); setTimeout(() => { said.textContent = word ?? '' }, 100)</script>",
        ),
    });
    assert_that_the_first_pictures_agree(
        "timer-of-an-answer",
        (page_of("<p id=said>word</p>"), app),
    );
}

fn word_after(late: u32) -> String {
    format!(
        "<p>still</p><p id=late></p><script>setTimeout(() => {{ late.textContent = 'late' }}, {late})</script>"
    )
}

#[test]
fn a_first_picture_of_a_timer_of_three_seconds_is_taken_within_two_seconds_of_the_load() {
    let (noted, asked_at) = channel();
    let late = word_after(3000);
    let before = App::that_answers(move |asked| {
        if asked.path() == "/" {
            noted.send(Instant::now()).unwrap();
        }
        Answer::page(&late)
    });
    assert_that_the_first_pictures_agree(
        "three-seconds",
        (before, page_of("<p>still</p><p id=late>late</p>")),
    );
    let took = asked_at.recv().unwrap().elapsed();
    assert!(took < Duration::from_secs(2), "{took:?}");
}

#[test]
fn a_clock_between_two_timers_holds_the_same_number_in_two_runs() {
    let clock = "<p id=said>-</p><script>const begun = Date.now(); setTimeout(() => { said.textContent = Date.now() - begun }, 3000)</script>";
    let addresses = ["/", "/2", "/3", "/4"];
    let run = |name: &str| {
        let trial = Trial::of(
            App::that_answers(|_| Answer::page(clock)),
            App::that_answers(|_| Answer::page("<p id=said>-</p>")),
        )
        .on(&addresses);
        let told = trial.told(name);
        assert_eq!(told.materials.compared, 4);
        assert_eq!(told.materials.changes[0].screens, 4);
        texts_before(&told)
    };
    let first = run("clock-first");
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(first, run("clock-second"));
}

#[test]
fn a_first_picture_shows_a_bar_that_gets_longer_frame_by_frame_at_its_full_length() {
    let bar = |width: u32| {
        format!("<div id=bar style='height: 20px; width: {width}px; background: #00f'></div>")
    };
    let growing = format!(
        "{}<script>let frames = 0; const longer = () => {{ frames += 1; bar.style.width = `${{frames * 100}}px`; if (frames < 5) requestAnimationFrame(longer) }}; requestAnimationFrame(longer)</script>",
        bar(0)
    );
    assert_that_the_first_pictures_agree("frame-by-frame", (page_of(&bar(500)), page_of(&growing)));
}

#[test]
fn a_first_picture_holds_a_word_that_comes_in_the_first_round() {
    let first = (
        page_of("<p>still</p><p id=late>late</p>"),
        page_of(&word_after(5500)),
    );
    assert_that_the_first_pictures_agree("first-round", first);
}

#[test]
fn a_first_picture_does_not_hold_a_word_that_comes_after_a_round_without_a_change() {
    let after = (
        page_of("<p>still</p><p id=late></p>"),
        page_of(&word_after(8000)),
    );
    assert_that_the_first_pictures_agree("after-a-round", after);
}

#[test]
fn a_first_picture_shows_no_mark_that_goes_when_its_animation_ended() {
    let fading = "<p>still</p><div id=mark style='width: 50px; height: 50px; background: #00f; transition: opacity 10s'></div><script>setTimeout(() => { mark.addEventListener('transitionend', () => mark.remove()); mark.style.opacity = '0' }, 5200)</script>";
    assert_that_the_first_pictures_agree(
        "mark-that-goes",
        (page_of("<p>still</p>"), page_of(fading)),
    );
}

#[test]
fn a_counter_without_end_is_taken_after_ten_rounds_with_the_same_number_in_two_runs() {
    let run = |name: &str| {
        let told = Trial::of_bodies(COUNTER, "<p id=said>-</p>").told(name);
        texts_before(&told)
    };
    let first = run("counter-first");
    assert_eq!(first, [COUNT_AFTER_TEN_ROUNDS]);
    assert_eq!(first, run("counter-second"));
}

#[test]
fn a_second_load_takes_one_picture_of_a_screen_that_changes_after_600_ms() {
    let of = |word: &str| {
        format!(
            "<p>{word}</p><div style='height: 200px; background: #f00'></div><script>setTimeout(() => {{ document.querySelector('div').style.background = '#00f' }}, 600)</script>"
        )
    };
    let trial = Trial::of_bodies(&of("one"), &of("two"));
    let (told, asked) = told_with_what_the_engine_was_asked("after-600", &trial);
    assert_eq!(texts_after(&told), ["two"]);
    assert!(
        told.picture(&told.materials.changes[0].pictures.after)
            .has(BLUE)
    );
    let pictures = asked.iter().filter(|one| *one == "Page.captureScreenshot");
    assert_eq!(pictures.count(), 4);
}

#[test]
fn a_second_load_of_a_screen_that_never_rests_takes_one_picture_after_ten_rounds() {
    let trial = Trial::of_bodies(COUNTER, &format!("{COUNTER}<p>more</p>"));
    let (told, asked) = told_with_what_the_engine_was_asked("never-rests-second", &trial);
    assert_eq!(told.materials.changes.len(), 1);
    let pictures = asked.iter().filter(|one| *one == "Page.captureScreenshot");
    assert_eq!(pictures.count(), 4);
}

fn told_with_what_the_engine_was_asked(name: &str, trial: &Trial) -> (Told, Vec<String>) {
    let folder = folder_of(name);
    let cache = engine_that_notes_what_it_is_asked(&folder);
    let run = ended(comparing(&folder, &trial.request()).env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(run.status, Some(0), "{}", run.complained);
    (Told::read(folder.join("out")), asked_of_the_engine(&folder))
}

#[test]
fn the_reads_of_a_document_are_made_in_one_world() {
    let trial = Trial::of_bodies("<p>same</p>", "<p>same</p>");
    let (told, asked) = told_with_what_the_engine_was_asked("one-world", &trial);
    assert_eq!(told.materials.changes, []);
    let worlds = asked
        .iter()
        .filter(|one| *one == "Page.createIsolatedWorld");
    assert_eq!(worlds.count(), 2);
}

#[test]
fn a_page_that_shows_another_document_after_its_first_round_is_compared_as_that_document() {
    let app = |word: &str| {
        let first =
            "<p>first</p><script>setTimeout(() => location.replace('/next'), 5500)</script>";
        App::of_pages(&[("/", first), ("/next", &format!("<p>{word}</p>"))])
    };
    let told = Trial::of(app("one"), app("two")).told("another-document");
    assert_eq!(texts_after(&told), ["two"]);
}

#[test]
fn a_picture_shows_no_caret_and_each_animation_at_its_end() {
    let page = |more: &str, after: &str| {
        page_of(&format!(
            "<style>input {{ outline: none; border: 1px solid; font: 40px Arial }} div {{ width: 50px; height: 50px; background: #00f }} @keyframes in {{ from {{ opacity: 0 }} }} @keyframes turn {{ to {{ rotate: 1turn }} }} {more}</style><input><div id=box></div><div id=mark></div>{after}"
        ))
    };
    let moving = "#box { animation: in 10s } #mark { animation: turn 1s linear infinite }";
    let focus = "<script>document.querySelector('input').focus()</script>";
    assert_that_the_first_pictures_agree("animations", (page("", ""), page(moving, focus)));
}

#[test]
fn a_difference_of_one_load_alone_is_no_change() {
    let trial = Trial::of(
        page_of("<p>one</p>"),
        App::that_answers(by_load("<p>two</p>", "<p>one</p>")),
    );
    assert_eq!(trial.told("one-load").materials.changes, []);
    assert_eq!(loads_of(&trial), (2, 2));
}

#[test]
fn differences_at_two_places_at_two_loads_are_no_change() {
    let of = |top: &str, foot: &str| format!("<p>{top}</p><p style='margin-top: 400px'>{foot}</p>");
    let after = App::that_answers(by_load(&of("two", "one"), &of("one", "two")));
    let trial = Trial::of(page_of(&of("one", "one")), after);
    assert_eq!(trial.told("two-places").materials.changes, []);
    assert_eq!(loads_of(&trial), (2, 2));
}

fn that_takes_colors(until: u32, word: &str) -> String {
    format!(
        "<p>{word}</p><div style='height: 200px; background: #f00'></div><script>
        const box = document.querySelector('div')
        let count = 0
        const moving = setInterval(() => {{
          count += 1
          box.style.background = count * 100 < {until} ? `rgb(${{count * 9}}, 99, 0)` : '#00f'
          if (count * 100 >= {until}) clearInterval(moving)
        }}, 100)
        </script>"
    )
}

#[test]
fn a_screen_that_rests_late_is_taken_at_rest() {
    let same = Trial::of_bodies(
        &that_takes_colors(1500, "one"),
        &that_takes_colors(1500, "one"),
    );
    assert_eq!(same.told("rests-late-same").materials.changes, []);
    let told = Trial::of_bodies(
        &that_takes_colors(1500, "one"),
        &that_takes_colors(1500, "two"),
    )
    .told("rests-late");
    assert_eq!(texts_after(&told), ["two"]);
    let picture = told.picture(&told.materials.changes[0].pictures.after);
    assert!(picture.has(BLUE));
}

#[test]
fn a_screen_that_takes_another_color_every_200_ms_is_taken_with_the_last() {
    let of = |word: &str| {
        format!(
            "<p>{word}</p><div style='height: 200px; background: #f00'></div><script>for (const [late, color] of [[200, '#0f0'], [400, '#ff0'], [600, '#00f']]) setTimeout(() => {{ document.querySelector('div').style.background = color }}, late)</script>"
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two")).told("every-200");
    assert!(
        told.picture(&told.materials.changes[0].pictures.after)
            .has(BLUE)
    );
}

#[test]
fn a_new_screen_that_rests_late_is_taken_at_rest_in_each_look() {
    let body = that_takes_colors(1500, "new");
    let mut trial = Trial::of_bodies("", &body).in_looks(&[WIDE, NARROW]);
    trial.screens = vec![screen("/", ("plain", false, true))];
    let told = trial.told("new-late");
    let pictures = &told.materials.new[0].pictures;
    assert_eq!(pictures.len(), 2);
    assert!(
        pictures
            .iter()
            .all(|one| told.picture(&one.picture).has(BLUE))
    );
}

#[test]
fn what_is_told_of_a_change_comes_from_the_load_in_its_look() {
    let of = |word: &str| {
        format!(
            "<script>if (innerWidth > 400) document.write('<div style=\"position: absolute; top: 48px; height: 100px; background: #00f\">Menu</div>')</script><p style='margin-top: 200px'>{word}</p>"
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[WIDE, NARROW])
        .told("by-width");
    let [wide, narrow] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    assert!(told.picture(&wide.pictures.after).has(BLUE));
    assert_eq!(wide.texts[0].places.after[0].top, 203);
    assert!(!told.picture(&narrow.pictures.after).has(BLUE));
    assert!(!told.picture(&narrow.cuts.after).has(BLUE));
    assert_eq!(narrow.texts[0].places.after[0].top, 203);
}

#[test]
fn a_menu_that_a_load_at_1440_alone_draws_is_not_in_the_second_load_at_360() {
    let of = |word: &str| {
        format!(
            "<style>.narrow {{ display: none }} @media (max-width: 400px) {{ .narrow {{ display: inline }} }}</style><script>if (innerWidth > 400) document.write('<div style=\"position: absolute; top: 48px; height: 100px; width: 100px; background: #00f\"></div>')</script><p style='margin-top: 80px; margin-left: 120px'><span class=narrow>{word}</span>-</p>"
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[WIDE, NARROW])
        .told("menu-at-1440");
    let [narrow] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    assert_eq!(narrow.look, "narrow");
    assert!(!told.picture(&narrow.pictures.after).has(BLUE));
}

#[test]
fn a_value_that_the_server_writes_anew_is_told_apart_from_a_change() {
    let app = |word: &'static str| {
        App::that_answers(move |asked| {
            let ahead = if word == "two" { 2 } else { 0 };
            let color = ["#f00", "#0f0", "#00f", "#ff0"][(asked.number + ahead) % 4];
            Answer::page(&format!(
                "<p>{word}</p><div style='margin: 200px; width: 40px; height: 40px; background: {color}'></div>"
            ))
        })
    };
    let trial = Trial::of(app("one"), app("two"));
    let told = trial.told("anew");
    assert_eq!(texts_after(&told), ["two"]);
    assert_eq!(told.materials.changes.len(), 1);
    let [anew] = &told.materials.differs_at_each_load[..] else {
        panic!("none")
    };
    assert_eq!(
        (anew.address.as_str(), anew.look.as_str(), anew.places.len()),
        ("/", "wide", 1)
    );
    assert!(anew.places[0].top <= 224 && anew.places[0].top + anew.places[0].height >= 264);
    assert_eq!(told.kinds(), ["text"]);
    assert_eq!(loads_of(&trial), (3, 3));
}

#[test]
fn a_screen_that_had_not_come_to_rest_at_its_first_load_is_told_as_changed() {
    let place = "<div style='height: 48px; background: #eee'></div>";
    let trial = Trial::of(
        page_of("<p>one</p>"),
        App::that_answers(by_load(place, "<p>two</p>")),
    );
    let told = trial.told("not-at-rest");
    assert_eq!(texts_after(&told), ["two"]);
    assert_eq!(told.materials.differs_at_each_load, []);
    assert_eq!(loads_of(&trial), (2, 3));
}

#[test]
fn a_change_that_is_the_same_at_each_load_takes_two_loads() {
    let trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    assert_eq!(trial.told("two-loads").materials.changes.len(), 1);
    assert_eq!(loads_of(&trial), (2, 2));
}

#[test]
fn what_a_higher_screen_has_more_is_a_change() {
    let high = NARROW.replace("900", "4000");
    let of = |height: u32| {
        format!(
            "<div style='height: {height}px'></div><i style='position: absolute; top: 0; background: #00f; width: 9px; height: 9px'></i>"
        )
    };
    let told = Trial::of_bodies(&of(1000), &of(1100))
        .in_looks(&[&high])
        .told("higher");
    let [change] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    assert!(
        change.part.top > 976 && change.part.top + change.part.height == 1100,
        "{:?}",
        change.part
    );
}

#[test]
fn a_line_that_moves_what_stands_below_it_makes_one_change() {
    let of = |first: &str, last: &str| {
        let lines = (1..20)
            .map(|line| format!("<p>Line {line} of the list</p>"))
            .collect::<Vec<_>>()
            .concat();
        format!(
            "<div style='width: 200px; overflow: hidden; height: 480px'>{first}{lines}<p>{last}</p></div>"
        )
    };
    let after = of("<p>New</p>", "Line 20 in the list").replace("480", "504");
    let told = Trial::of_bodies(&of("", "Line 20 of the list"), &after).told("moves");
    let [change] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    assert_eq!(change.texts.len(), 1);
    assert_eq!(
        told.materials
            .differences
            .iter()
            .filter(|one| one.kind == "new")
            .count(),
        1
    );
    assert_eq!(change.differences.len(), told.materials.differences.len());
}

#[test]
fn the_same_change_at_several_places_is_one() {
    let mark = |color: &str| {
        format!(
            "<div style='margin: 100px 100px 200px; width: 30px; height: 30px; background: {color}'></div>"
        )
    };
    let app =
        |color: &str| App::of_pages(&[("/three", &mark(color).repeat(3)), ("/one", &mark(color))]);
    let told = Trial::of(app("#0a0"), app("#00f"))
        .on(&["/three", "/one"])
        .told("marks");
    let [change] = &told.materials.changes[..] else {
        panic!("{:?}", told.materials.changes)
    };
    assert_eq!((change.screens, change.places), (2, 4));
}

#[test]
fn a_word_of_a_menu_is_one_change_in_each_look_that_draws_it_in_its_own_way() {
    let names = (1..=20)
        .map(|number| format!("/{number}"))
        .collect::<Vec<_>>();
    let addresses = names.iter().map(String::as_str).collect::<Vec<_>>();
    let app = |word: &str| {
        let menu = format!(
            "<style>nav {{ width: 200px; padding: 20px }} @media (width < 600px) {{ nav {{ background: #eef }} }}</style><nav>{word}</nav>"
        );
        let body = |name: &str| format!("{menu}<p style='margin-top: 200px'>Screen {name}</p>");
        let bodies = addresses.iter().map(|name| (*name, body(name)));
        let bodies = bodies.collect::<Vec<_>>();
        let pages = bodies.iter().map(|(name, body)| (*name, body.as_str()));
        App::of_pages(&pages.collect::<Vec<_>>())
    };
    let told = Trial::of(app("Goods"), app("Wares"))
        .on(&addresses)
        .in_looks(&[WIDE, NARROW])
        .told("menu");
    let changes = told.materials.changes.iter();
    let screens = changes.map(|change| change.screens).collect::<Vec<_>>();
    assert_eq!(screens, [20, 20]);
}

#[test]
fn two_changes_on_one_screen_are_two() {
    let of = |word: &str, color: &str| {
        format!("<p>{word}</p><p style='margin-top: 400px; color: {color}'>A line at the foot</p>")
    };
    let told = Trial::of_bodies(&of("one", "#000"), &of("two", "#00f")).told("two-changes");
    assert_eq!(told.materials.changes.len(), 2);
}

#[test]
fn both_builds_see_the_same_clock_and_the_same_chance() {
    let body = that_writes(
        "[Math.floor(Date.now() / 60000), new Date().toISOString().slice(0, 16), Math.random(), crypto.getRandomValues(new Uint32Array(2)).join(), crypto.randomUUID()].join(' ')",
    );
    let begun = Instant::now();
    let minute = || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        now.as_secs() / 60
    };
    let first = minute();
    let told = Trial::of_bodies("<p>-</p>", &body).told("clock");
    assert!(begun.elapsed() < Duration::from_secs(50));
    let text = &texts_after(&told)[0];
    let seen = text.split(' ').next().unwrap().parse::<u64>().unwrap();
    assert!((first..=minute()).contains(&seen), "{text}");
    assert!(
        told.materials
            .begun_at
            .starts_with(text.split(' ').nth(1).unwrap()),
        "{text} {}",
        told.materials.begun_at
    );
    let same = Trial::of_bodies(&body, &body);
    assert_eq!(same.told("chance").materials.changes, []);
    assert_eq!(loads_of(&same), (1, 1));
}

#[test]
fn the_clock_of_a_page_goes_on() {
    let body = "<p id=said></p><script>const begun = Date.now(); setTimeout(() => { document.querySelector('#said').textContent = Date.now() - begun >= 300 ? 'went on' : 'stood' }, 305)</script>";
    assert_eq!(
        texts_after(&Trial::of_bodies("<p>-</p>", body).told("goes-on")),
        ["went on"]
    );
}

#[test]
fn a_screen_that_cannot_be_compared_is_named_with_its_reason() {
    let app = |word: &'static str, status: u32| {
        App::that_answers(move |asked| match asked.path() {
            "/broken" => Answer::page("<p>Broken").with_status(status),
            "/white" => Answer::page(""),
            "/high" => Answer::page("<p>high</p><div style='height: 5000px'></div>"),
            "/file" => Answer::to_download(),
            _ => Answer::page(&format!("<p>{word}</p>")),
        })
    };
    let look = WIDE.replace("900", "4000");
    let trial = Trial::of(app("one", 200), app("two", 500))
        .in_looks(&[&look])
        .on(&["/broken", "/white", "/high", "/file", "/word"]);
    let told = trial.told("reasons");
    let named = told.materials.not_compared.iter().map(|one| {
        assert_eq!((one.scene.as_str(), one.look.as_str()), ("plain", "wide"));
        (
            one.address.as_str(),
            one.build.as_str(),
            one.reason.as_str(),
            one.status,
        )
    });
    assert_eq!(
        named.collect::<Vec<_>>(),
        [
            ("/broken", "after", "status", Some(500)),
            ("/white", "both", "oneColor", None),
            ("/high", "both", "tooHigh", None),
            ("/file", "both", "noPage", None)
        ]
    );
    assert_eq!(texts_after(&told), ["two"]);
}

#[test]
fn a_screen_that_is_too_high_in_one_look_is_compared_in_the_other() {
    let of = |word: &str| {
        format!(
            "<style>div {{ height: 2000px }} @media (max-width: 400px) {{ div {{ height: 5000px }} }}</style><p>{word}</p><div></div>"
        )
    };
    let looks = [WIDE.replace("900", "4000"), NARROW.replace("900", "4000")];
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[&looks[0], &looks[1]])
        .told("high-in-one");
    let looks = told
        .materials
        .changes
        .iter()
        .map(|change| change.look.as_str());
    assert_eq!(looks.collect::<Vec<_>>(), ["wide"]);
    let named = told
        .materials
        .not_compared
        .iter()
        .map(|one| (one.look.as_str(), one.reason.as_str()));
    assert_eq!(named.collect::<Vec<_>>(), [("narrow", "tooHigh")]);
}

#[test]
fn a_screen_that_became_white_is_a_change() {
    let told = Trial::of_bodies("<p>words</p>", "").told("became-white");
    assert_eq!(
        (
            told.materials.changes.len(),
            told.materials.not_compared.len()
        ),
        (1, 0)
    );
}

#[test]
fn a_new_screen_that_is_white_is_not_told_as_new() {
    let mut trial = Trial::of_bodies("", "");
    trial.screens = vec![screen("/", ("plain", false, true))];
    let told = trial.told("new-white");
    assert_eq!(told.materials.new, []);
    let [named] = &told.materials.not_compared[..] else {
        panic!("none")
    };
    assert_eq!(
        (named.build.as_str(), named.reason.as_str()),
        ("after", "oneColor")
    );
}

#[test]
fn a_page_that_is_not_found_is_compared() {
    let app = |word: &'static str| {
        App::that_answers(move |_| {
            Answer::page(&format!("<p>{word} not found</p>")).with_status(404)
        })
    };
    assert_eq!(
        texts_after(&Trial::of(app("Page"), app("Screen")).told("not-found")),
        ["Screen not found"]
    );
}

fn is_the_first_time(marks: &Path, asked: &Asked) -> bool {
    let name = asked.path().replace('/', "-");
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(marks.join(name))
        .is_ok()
}

const HANGS: &str = "<p>hangs</p><script>for (;;);</script>";

fn app_that_hangs_at_first(name: &str, word: &'static str) -> App {
    let marks = folder_of(name);
    App::that_answers(move |asked| {
        let hangs = asked.path().starts_with("/hangs") && is_the_first_time(&marks, asked);
        Answer::page(&if hangs {
            HANGS.to_string()
        } else {
            format!("<p>{word}</p>")
        })
    })
}

fn app_that_grows_after_its_first_load(name: &str, word: &'static str) -> App {
    let marks = folder_of(name);
    App::that_answers(move |asked| {
        let grows = asked.path() == "/grows" && !is_the_first_time(&marks, asked);
        Answer::page(&if grows {
            "<p>high</p><div style='height: 5000px'></div>".to_string()
        } else {
            format!("<p>{word}</p>")
        })
    })
}

#[test]
fn a_screen_that_is_too_high_at_its_second_load_alone_is_named() {
    let trial = Trial::of(
        app_that_grows_after_its_first_load("marks-grows-before", "one"),
        app_that_grows_after_its_first_load("marks-grows-after", "two"),
    );
    let told = trial.on(&["/grows", "/word"]).told("grows");
    let named = told.materials.not_compared.iter();
    let named = named.map(|one| {
        let told = (one.build.as_str(), one.reason.as_str());
        (one.address.as_str(), told)
    });
    assert_eq!(named.collect::<Vec<_>>(), [("/grows", ("both", "tooHigh"))]);
}

#[test]
fn a_screen_that_gives_a_picture_at_its_second_load_is_compared() {
    let mut trial = Trial::of(
        page_of("<p>-</p>"),
        app_that_hangs_at_first("marks-second", "two"),
    );
    trial.before = App::that_answers(|_| Answer::page("<p>one</p>"));
    trial.longest_wait = Duration::from_secs(3);
    let told = trial.on(&["/hangs"]).told("second");
    assert_eq!(
        (told.materials.compared, told.materials.not_compared.len()),
        (1, 0)
    );
    assert_eq!(texts_after(&told), ["two"]);
}

#[test]
fn a_screen_that_never_gives_a_picture_is_named() {
    let app = |word: &'static str| {
        App::that_answers(move |asked| {
            Answer::page(if asked.path() == "/never" {
                HANGS
            } else {
                word
            })
        })
    };
    let mut trial = Trial::of(app("<p>one</p>"), app("<p>two</p>")).on(&["/never", "/word"]);
    trial.longest_wait = Duration::from_secs(3);
    let told = trial.told("never");
    let [named] = &told.materials.not_compared[..] else {
        panic!("none")
    };
    assert_eq!(
        (
            named.address.as_str(),
            named.build.as_str(),
            named.reason.as_str()
        ),
        ("/never", "before", "noPicture")
    );
    assert_eq!(texts_after(&told), ["two"]);
}

#[test]
fn a_picture_that_is_late_but_in_time_takes_no_other_load() {
    let late = "<p>late</p><script>onload = () => setTimeout(() => { const asked = new XMLHttpRequest(); asked.open('GET', '/late', false); asked.send() }, 0)</script>";
    let app = || {
        App::that_answers(|asked| match asked.path() {
            "/late" => Answer::text("late").after(5500),
            _ => Answer::page(late),
        })
    };
    let mut trial = Trial::of(app(), app());
    trial.longest_wait = Duration::from_secs(8);
    assert_eq!(trial.told("late").materials.compared, 1);
    assert_eq!(loads_of_the_root(&trial), (1, 1));
    assert_eq!(
        screen_renderer::Comparison::of("a".into(), "b".into()).longest_wait,
        Duration::from_mins(1)
    );
}

#[test]
fn ten_pages_without_a_picture_are_borne_and_eleven_end_the_run() {
    let addresses = (1..=11)
        .map(|number| format!("/hangs-{number}"))
        .collect::<Vec<_>>();
    let addresses = addresses.iter().map(String::as_str).collect::<Vec<_>>();
    let trial = |name: &str, count: usize| {
        let before = App::that_answers(|_| Answer::page("<p>one</p>"));
        let mut trial =
            Trial::of(before, app_that_hangs_at_first(name, "one")).on(&addresses[..count]);
        trial.longest_wait = Duration::from_secs(2);
        trial
    };
    assert_eq!(trial("marks-ten", 10).told("ten").materials.compared, 10);
    let folder = folder_of("eleven");
    let failure = trial("marks-eleven", 11)
        .tried_in(&folder)
        .unwrap_err()
        .to_string();
    assert!(
        failure.contains("more than 10 pages") && failure.contains("/hangs-"),
        "{failure}"
    );
    assert!(!folder.join("out").exists());
}
