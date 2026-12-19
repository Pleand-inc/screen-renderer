#![cfg(test)]

use std::fs;
use std::path::Path;

use crate::support::app::{Answer, App};
use crate::support::command::{comparing, ended, hovering, pids_of_the_engines_of, wait_until};
use crate::support::told::{Drawn, Told};
use crate::support::{Drawing, NARROW, Trial, WIDE, folder_of, hovered, screen};

const LINK: &str = "<style>a { color: rgb(0, 0, 255) } a:hover { color: rgb(255, 0, 0) }</style><a href=/more>More</a>";

const SAME_LINK: &str = "<style>a { color: rgb(0, 0, 255) } a:hover { color: rgb(0, 0, 255) }</style><a href=/more>More</a>";

fn under_the_pointer(told: &Told) -> Vec<(String, String)> {
    let changes = told.materials.changes.iter();
    let under = changes.filter(|change| change.state == "hover");
    under
        .map(|change| (change.shown.address.clone(), change.look.clone()))
        .collect()
}

#[test]
fn a_screen_that_asks_for_its_hovers_is_compared_under_the_pointer_and_the_others_are_not() {
    let addresses = ["/one", "/two", "/three"];
    let pages = addresses.map(|address| (address, SAME_LINK));
    let after = addresses.map(|address| (address, LINK));
    let mut trial = Trial::of(App::of_pages(&pages), App::of_pages(&after));
    let plain = |address| screen(address, ("plain", true, true));
    trial.screens = vec![
        hovered(&plain("/one")),
        plain("/two").replacen(" }", r#", "hover": false }"#, 1),
        plain("/three"),
    ];
    let told = trial.told("hover-asked");
    assert_eq!(
        under_the_pointer(&told),
        [("/one".to_string(), "wide".to_string())]
    );
    for app in [&trial.before, &trial.after] {
        let asked = app.asked_for();
        let count = |address: &str| asked.iter().filter(|one| *one == address).count();
        assert_eq!((count("/two"), count("/three")), (1, 1), "{asked:?}");
    }
}

#[test]
fn a_change_under_the_pointer_is_told_in_a_look_without_a_touch_screen_alone() {
    let touch = NARROW.replace("\"touch\": false", "\"touch\": true");
    let told = Trial::of_bodies(SAME_LINK, LINK)
        .in_looks(&[&touch, WIDE])
        .with_hovers()
        .told("hover-touch");
    assert_eq!(
        under_the_pointer(&told),
        [("/".to_string(), "wide".to_string())]
    );
}

#[test]
fn a_screen_in_the_build_after_alone_has_its_hovers_drawn_and_compared_with_nothing() {
    let mut trial = Trial::of(App::of_pages(&[]), App::of_pages(&[("/new", LINK)]));
    trial.screens = vec![hovered(&screen("/new", ("plain", false, true)))];
    let told = trial.told("hover-new-screen");
    assert_eq!(told.materials.new.len(), 1);
    assert_eq!(under_the_pointer(&told), []);
    let hovers = told.materials.hovers.iter();
    let held = hovers.map(|hover| (hover.element.text.as_str(), hover.shown.address.as_str()));
    assert_eq!(held.collect::<Vec<_>>(), [("More", "/new")]);
}

#[test]
fn a_hover_that_is_no_truth_value_is_refused_before_anything_starts() {
    let folder = folder_of("hover-yes");
    let cache = folder.join("cache");
    let mut trial = Trial::of_bodies(LINK, LINK);
    trial.screens =
        vec![screen("/", ("plain", true, true)).replacen(" }", r#", "hover": "yes" }"#, 1)];
    let mut command = comparing(&folder, &trial.request());
    let ended = ended(command.env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(ended.status, Some(1));
    assert!(ended.complained.contains("`hover`"), "{}", ended.complained);
    assert!(!cache.exists() && !folder.join("out").exists());
}

fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap();
    let mut names = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn assert_that_each_is_refused(name: &str, requests: &[(String, &str)]) {
    let folder = folder_of(name);
    let cache = folder.join("cache");
    for (request, named) in requests {
        let mut command = hovering(&folder, request);
        let ended = ended(command.env("SCREEN_RENDERER_CACHE", &cache));
        assert_eq!(ended.status, Some(1), "{named}: {}", ended.complained);
        assert!(
            ended.complained.contains(named),
            "{named}: {}",
            ended.complained
        );
        assert!(!cache.exists() && !folder.join("out").exists(), "{named}");
    }
}

fn changed(good: &str, (from, to): (&str, &str)) -> String {
    let request = good.replacen(from, to, 1);
    assert_ne!(request, good, "{from}");
    request
}

#[test]
fn one_build_is_drawn_at_rest_and_under_the_pointer_in_each_look_with_a_pointer() {
    let app = App::that_answers(|asked| {
        let body = if asked.headers.contains("visit=first") {
            LINK
        } else {
            "<p>A visit without its cookie</p>"
        };
        let dark = "<style>@media (prefers-color-scheme: dark) { body { background: rgb(0, 0, 0) } }</style>";
        Answer::page(&format!("{dark}{body}"))
    });
    let mut drawing = Drawing::of(app).in_looks(&[
        r#"{ "name": "dark", "width": 1440, "height": 900, "touch": false, "scheme": "dark" }"#,
        r#"{ "name": "touch", "width": 360, "height": 900, "touch": true, "scheme": "light" }"#,
    ]);
    drawing.scenes =
        r#"{ "name": "plain", "cookies": [{ "name": "visit", "value": "first" }] }"#.to_string();
    let folder = folder_of("hovers-one-build");
    let ended = ended(&mut hovering(&folder, &drawing.request()));
    assert_eq!(ended.status, Some(0), "{}", ended.complained);
    let drawn = Drawn::read(folder.join("out"));
    let looks = drawn
        .materials
        .hovers
        .iter()
        .map(|hover| hover.look.as_str());
    assert_eq!(looks.collect::<Vec<_>>(), ["dark"]);
    assert_eq!(drawn.texts(), ["More"]);
    let out = folder.join("out");
    assert_eq!(names_in(&out), ["cuts", "materials.json", "pictures"]);
    let both = ["hover-1-hover.png", "hover-1-rest.png"];
    assert_eq!(names_in(&out.join("cuts")), both);
    assert_eq!(names_in(&out.join("pictures")), both);
    for name in both {
        let picture = drawn.picture(&format!("pictures/{name}"));
        assert_eq!(picture.width, 1440, "{name}");
        assert_eq!(picture.at(1400, 10), [0, 0, 0, 255], "{name}");
    }
}

#[test]
fn a_screen_that_cannot_be_drawn_is_named_and_the_others_are_drawn() {
    let app = App::that_answers(|asked| match asked.path() {
        "/broken" => Answer::page("<p>Broken").with_status(500),
        _ => Answer::page(LINK),
    });
    let drawn = Drawing::of(app)
        .on(&["/broken", "/link"])
        .drawn("hovers-500");
    let named = &drawn.materials.not_compared;
    assert_eq!(named.len(), 1);
    assert_eq!(
        (named[0].address.as_str(), named[0].reason.as_str()),
        ("/broken", "status")
    );
    assert_eq!(named[0].status, Some(500));
    assert_eq!(drawn.texts(), ["More"]);
    assert_eq!(drawn.materials.hovers[0].shown.address, "/link");
}

#[test]
fn a_run_of_hovers_that_drew_nothing_fails_with_the_first_reason() {
    let folder = folder_of("hovers-nothing");
    let app = App::that_answers(|_| Answer::page("<p>Broken").with_status(500));
    let drawing = Drawing::of(app).on(&["/first", "/second"]);
    let ended = ended(&mut hovering(&folder, &drawing.request()));
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("`/first`") && ended.complained.contains("500"),
        "{}",
        ended.complained
    );
    assert!(!folder.join("out").exists());
}

#[test]
fn a_folder_that_holds_something_is_refused_and_left_as_it_is() {
    let folder = folder_of("hovers-folder");
    let out = folder.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(out.join("kept"), "kept").unwrap();
    let request = Drawing::of_body(LINK).request();
    let ended = ended(&mut hovering(&folder, &request));
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains(out.to_str().unwrap()),
        "{}",
        ended.complained
    );
    assert_eq!(names_in(&out), ["kept"]);
    assert_eq!(fs::read_to_string(out.join("kept")).unwrap(), "kept");
}

#[test]
fn a_run_of_hovers_prints_its_counts_or_fails_and_leaves_no_process() {
    let folder = folder_of("hovers-ends");
    let ended_well = ended(&mut hovering(&folder, &Drawing::of_body(LINK).request()));
    assert_eq!(ended_well.status, Some(0), "{}", ended_well.complained);
    let path = folder.join("out/materials.json");
    assert_eq!(
        ended_well.said,
        format!(
            "1 drawn, 1 hovers, 0 not hovered, 0 not compared\n{}\n",
            path.display()
        )
    );
    assert!(wait_until(|| pids_of_the_engines_of(&folder).is_empty()));
    let gone = folder_of("hovers-gone");
    let mut drawing = Drawing::of_body(LINK);
    drawing.app.origin = "http://127.0.0.1:1".to_string();
    let failed = ended(&mut hovering(&gone, &drawing.request()));
    assert_eq!(failed.status, Some(1));
    assert!(
        failed.complained.contains("http://127.0.0.1:1"),
        "{}",
        failed.complained
    );
    assert!(!gone.join("out").exists());
    assert!(wait_until(|| pids_of_the_engines_of(&gone).is_empty()));
}

#[test]
fn a_request_of_hovers_with_a_part_of_one_of_compare_is_refused() {
    let good = Drawing::of_body(LINK).request();
    let screen = r#"{ "address": "/", "scene": "plain" }"#;
    assert!(good.contains(screen));
    let with_in_the_screen = |part: &str| {
        let screen = format!(r#"{{ "address": "/", "scene": "plain", {part} }}"#);
        changed(&good, (r#"{ "address": "/", "scene": "plain" }"#, &screen))
    };
    assert_that_each_is_refused(
        "hovers-parts-of-compare",
        &[
            (
                changed(
                    &good,
                    ("\"app\"", "\"before\": \"http://127.0.0.1:2\", \"app\""),
                ),
                "`before`",
            ),
            (
                changed(
                    &good,
                    ("\"app\"", "\"after\": \"http://127.0.0.1:2\", \"app\""),
                ),
                "`after`",
            ),
            (with_in_the_screen("\"hover\": true"), "`hover`"),
            (with_in_the_screen("\"before\": true"), "`before`"),
        ],
    );
}

#[test]
fn a_request_of_hovers_whose_looks_all_have_a_touch_screen_is_refused() {
    let touch = WIDE.replace("\"touch\": false", "\"touch\": true");
    let good = Drawing::of_body(LINK).request();
    assert_that_each_is_refused(
        "hovers-touch-alone",
        &[(changed(&good, (WIDE, &touch)), "`looks`")],
    );
}

#[test]
fn a_request_of_hovers_is_refused_for_each_fault_that_compare_refuses() {
    let drawing = Drawing::of_body(LINK);
    let (good, origin) = (drawing.request(), drawing.app.origin.clone());
    let look = WIDE;
    let scene = r#"{ "name": "plain", "cookies": [] }"#;
    let screen = r#"{ "address": "/", "scene": "plain" }"#;
    let twice = |part: &str| format!("{part}, {part}");
    let without_the_app = format!("\"app\": \"{origin}\", ");
    let faults = [
        ((good.as_str(), "no JSON"), "expected"),
        ((without_the_app.as_str(), ""), "`app`"),
        (("\"app\"", "\"application\""), "`application`"),
        (("\"looks\"", "\"lanes\": 4, \"looks\""), "`lanes`"),
        (("\"touch\": false, ", ""), "`touch`"),
        (("\"touch\"", "\"density\": 2, \"touch\""), "`density`"),
        (("\"cookies\"", "\"storage\": 1, \"cookies\""), "`storage`"),
        (
            (
                "\"cookies\": []",
                "\"cookies\": [{ \"name\": \"a\", \"value\": \"b\", \"path\": \"/\" }]",
            ),
            "`path`",
        ),
        (("\"address\"", "\"title\": \"\", \"address\""), "`title`"),
        (("\"light\"", "\"blue\""), "`blue`"),
        ((look, ""), "`looks`"),
        ((screen, ""), "`screens`"),
        (("\"scene\": \"plain\"", "\"scene\": \"other\""), "`other`"),
        ((look, &twice(look)), "`wide`"),
        ((scene, &twice(scene)), "`plain`"),
        ((screen, &twice(screen)), "`/` twice"),
        (("1440", "0"), "`wide` has a side of 0"),
        (("1440", "16385"), "`wide` has a side of 16385"),
        (("900", "20000"), "`wide` has a side of 20000"),
        (("900", "0"), "`wide` has a side of 0"),
    ];
    let mut requests = faults
        .iter()
        .map(|((from, to), named)| (changed(&good, (from, to)), *named))
        .collect::<Vec<_>>();
    requests.extend([
        (changed(&good, (&origin, "localhost")), "`localhost`"),
        (changed(&good, (&origin, &format!("{origin}/a"))), "/a`"),
        (
            changed(&good, ("\"address\": \"/\"", "\"address\": \"list\"")),
            "`list`",
        ),
        (
            changed(&good, ("\"address\": \"/\"", "\"address\": \"//list\"")),
            "`//list`",
        ),
    ]);
    assert_that_each_is_refused("hovers-faults", &requests);
}
