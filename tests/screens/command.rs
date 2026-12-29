use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::thread;
use std::time::Duration;

use screen_renderer::{Comparison, compare};

use crate::support::app::{Answer, App};
use crate::support::command::{
    command, comparing, ended, nothing_holds_what_is_left_in, pids_of_the_engines_of, send,
    started, unfinished_in, wait_until,
};
use crate::support::engines::{children_of, those_that_run_of};
use crate::support::{
    A_MOUSE_ALONE, A_TOUCH_SCREEN_ALONE, NARROW, Trial, WHAT_POINTS, WIDE, folder_of, screen,
    that_writes,
};

fn looks_of(told: &crate::support::told::Told) -> Vec<(String, String)> {
    let changes = told.materials.changes.iter();
    changes
        .map(|change| (change.look.clone(), change.shown.scene.clone()))
        .collect()
}

#[test]
fn a_change_is_told_in_the_scene_and_in_each_look_that_shows_it() {
    let app = |word: &'static str| {
        App::that_answers(move |asked| {
            let word = if asked.headers.contains("basket=full") {
                word
            } else {
                "empty"
            };
            Answer::page(&format!("<p>{word}</p>"))
        })
    };
    let mut trial = Trial::of(app("one"), app("two")).in_looks(&[WIDE, NARROW]);
    trial.scenes = r#"{ "name": "first", "cookies": [] }, { "name": "filled", "cookies": [{ "name": "basket", "value": "full" }] }"#.to_string();
    trial.screens = vec![
        screen("/", ("first", true, true)),
        screen("/", ("filled", true, true)),
    ];
    let told = trial.told("scenes");
    let filled = |look: &str| (look.to_string(), "filled".to_string());
    assert_eq!(looks_of(&told), [filled("wide"), filled("narrow")]);
    assert!(
        told.materials
            .changes
            .iter()
            .all(|change| change.screens == 1)
    );
}

#[test]
fn a_look_has_its_pointer_and_its_scheme_and_nothing_of_the_other() {
    let body = "<style>p { display: none } @media (pointer: coarse) { #touch { display: block } } @media (prefers-color-scheme: dark) { #dark { display: block } }</style><p id=touch>TOUCH</p><p id=dark>DARK</p><p style='display: block'>";
    let of = |word: &str| format!("{body}{word}</p>");
    let touch = WIDE.replace("wide", "touch").replace("false", "true");
    let dark = WIDE.replace("wide", "dark").replace("light", "dark");
    let light = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[&touch, &dark])
        .told("pointer");
    let heights = light
        .materials
        .changes
        .iter()
        .map(|change| light.picture(&change.pictures.after).height);
    assert_eq!(heights.collect::<Vec<_>>(), [48, 48]);
    let shown = Trial::of_bodies(
        "<p>-</p>",
        &that_writes("`${matchMedia('(pointer: coarse)').matches} ${matchMedia('(prefers-color-scheme: dark)').matches}`"),
    )
    .in_looks(&[&touch, &dark])
    .told("scheme");
    let texts = shown
        .materials
        .changes
        .iter()
        .map(|change| change.texts[0].after.clone());
    assert_eq!(texts.collect::<Vec<_>>(), ["true false", "false true"]);
}

#[test]
fn a_look_without_a_touch_screen_has_a_mouse_and_one_with_it_has_none() {
    let touch = WIDE.replace("wide", "touch").replace("false", "true");
    let told = Trial::of_bodies("<p>-</p>", &that_writes(WHAT_POINTS))
        .in_looks(&[WIDE, &touch])
        .told("mouse");
    let texts = told
        .materials
        .changes
        .iter()
        .map(|change| change.texts[0].after.clone());
    assert_eq!(
        texts.collect::<Vec<_>>(),
        [A_MOUSE_ALONE, A_TOUCH_SCREEN_ALONE]
    );
}

#[test]
fn a_box_as_high_as_the_window_has_the_height_of_the_look() {
    let told = Trial::of_bodies(
        "<p>-</p>",
        "<div style='height: 100vh; background: #abc'></div>",
    )
    .told("height");
    let picture = told.picture(&told.materials.changes[0].pictures.after);
    assert_eq!((picture.width, picture.height), (1440, 900));
}

#[test]
fn a_box_as_wide_as_the_window_has_the_width_of_the_look() {
    let told = Trial::of_bodies(
        "<p>-</p>",
        "<style>body { margin: 0 }</style><div style='width: 100vw; height: 50px; background: #abc'></div>",
    )
    .in_looks(&[NARROW])
    .told("width-of-the-look");
    let picture = told.picture(&told.materials.changes[0].pictures.after);
    assert_eq!(picture.width, 360);
    assert_eq!(picture.at(359, 10), [0xaa, 0xbb, 0xcc, 255]);
}

#[test]
fn a_look_that_grows_is_drawn_higher_and_one_that_does_not_at_its_height() {
    let low =
        r#"{ "name": "low", "width": 1440, "height": 768, "touch": false, "scheme": "light" }"#;
    let growing = low
        .replace(r#""low""#, r#""growing""#)
        .replace(" }", r#", "grows": 512 }"#);
    let of = |word: &str| {
        format!(
            "<style>body {{ margin: 0 }}</style><div style='height: 100vh; overflow: hidden'><p>{word}</p><div style='height: 2000px'></div></div>"
        )
    };
    let told = Trial::of_bodies(&of("one"), &of("two"))
        .in_looks(&[&growing, low])
        .told("grows-or-not");
    let changes = told.materials.changes.iter();
    let heights = changes.map(|change| {
        let picture = told.picture(&change.pictures.after);
        (change.look.clone(), picture.height)
    });
    assert_eq!(
        heights.collect::<Vec<_>>(),
        [("growing".to_string(), 2304), ("low".to_string(), 768)]
    );
}

#[test]
fn the_density_and_the_user_agent_are_the_same_in_each_look() {
    let touch = NARROW.replace("false", "true");
    let told = Trial::of_bodies(
        "<p>-</p>",
        &that_writes("`${devicePixelRatio} ${navigator.userAgent}`"),
    )
    .in_looks(&[&touch, WIDE])
    .told("density");
    let texts = told
        .materials
        .changes
        .iter()
        .map(|change| change.texts[0].after.clone())
        .collect::<Vec<_>>();
    assert_eq!(texts.len(), 2);
    assert!(texts[0].starts_with("1 Mozilla/5.0"), "{}", texts[0]);
    assert_eq!(texts[0], texts[1]);
}

#[test]
fn a_build_in_which_a_screen_does_not_stand_is_not_asked_for_it() {
    let mut trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    trial.screens = vec![screen("/", ("plain", false, true))];
    let told = trial.told("stands");
    assert_eq!(trial.before.asked_for(), Vec::<String>::new());
    assert_eq!(trial.after.asked_for(), ["/"]);
    assert_eq!(told.materials.new.len(), 1);
    assert_eq!(
        (told.materials.compared, told.materials.changes.len()),
        (0, 0)
    );
}

#[test]
fn a_screen_in_the_build_before_alone_is_not_asked_of_the_build_after() {
    let mut trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    trial.screens = vec![screen("/", ("plain", true, false))];
    let told = trial.told("stands-before");
    assert_eq!(trial.before.asked_for(), ["/"]);
    assert_eq!(trial.after.asked_for(), Vec::<String>::new());
    assert_eq!(told.materials.gone.len(), 1);
    assert_eq!(told.materials.new, []);
}

#[test]
fn an_address_is_loaded_with_its_query() {
    let trial = Trial::of_bodies("<p>one</p>", "<p>one</p>").on(&["/list?page=2"]);
    trial.told("query");
    assert_eq!(trial.before.asked_for(), ["/list?page=2"]);
    assert_eq!(trial.after.asked_for(), ["/list?page=2"]);
}

#[test]
fn a_request_that_cannot_be_used_is_refused_before_anything_is_written_or_started() {
    let folder = folder_of("refused");
    let cache = folder.join("cache");
    let good = Trial::of_bodies("<p>one</p>", "<p>two</p>").request();
    assert!(good.contains(r#""scene": "plain""#));
    for (from, to, named) in [
        ("{ \"before\"", "\"before\"", "the request cannot be read"),
        ("\"looks\"", "\"views\"", "views"),
        ("\"width\": 1440, ", "", "width"),
        ("\"width\": 1440", "\"width\": 0", "0 pixels"),
        ("\"height\": 900", "\"height\": 20000", "20000 pixels"),
        (
            "\"scheme\": \"light\"",
            "\"scheme\": \"light\", \"grows\": 0",
            "grows by 0 pixels",
        ),
        (
            "\"scheme\": \"light\"",
            "\"scheme\": \"light\", \"grows\": 20000",
            "grows by 20000 pixels",
        ),
        ("\"address\": \"/\"", "\"address\": \"list\"", "`list`"),
        ("\"scene\": \"plain\"", "\"scene\": \"other\"", "`other`"),
        (
            "\"before\": true, \"after\": true",
            "\"before\": false, \"after\": false",
            "neither",
        ),
    ] {
        let request = good.replacen(from, to, 1);
        assert_ne!(request, good);
        let mut command = comparing(&folder, &request);
        let ended = ended(command.env("SCREEN_RENDERER_CACHE", &cache));
        assert_eq!(ended.status, Some(1), "{named}");
        assert!(
            ended.complained.contains(named),
            "{named}: {}",
            ended.complained
        );
        let names = fs::read_dir(&*folder).unwrap().count();
        assert_eq!(names, 1, "{named}");
    }
}

#[test]
fn a_run_with_a_change_fills_the_folder() {
    let told = Trial::of_bodies("<p>one</p>", "<p>two</p>").told("filled");
    let names = |folder: &str| {
        let entries = fs::read_dir(told.folder().join(folder)).unwrap();
        let mut names = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        names.sort();
        names
    };
    assert_eq!(names(""), ["cuts", "materials.json", "pictures"]);
    assert_eq!(names("cuts"), ["1-after.png", "1-before.png"]);
    assert_eq!(names("pictures"), ["1-1-after.png", "1-1-before.png"]);
    let out = told.folder();
    assert_eq!(unfinished_in(out.parent().unwrap()).len(), 0);
}

#[test]
fn a_place_that_cannot_be_used_is_refused_and_left_as_it_is() {
    let request = Trial::of_bodies("<p>one</p>", "<p>two</p>").request();
    let folder = folder_of("places");
    let cache = folder.join("cache");
    let refused = |named: &str| {
        let mut command = comparing(&folder, &request);
        let ended = ended(command.env("SCREEN_RENDERER_CACHE", &cache));
        assert_eq!(ended.status, Some(1), "{named}");
        assert!(
            ended
                .complained
                .contains(folder.join("out").to_str().unwrap()),
            "{named}: {}",
            ended.complained
        );
        assert!(!cache.exists(), "{named}");
    };
    let out = folder.join("out");
    fs::create_dir(&out).unwrap();
    fs::write(out.join("kept"), "kept").unwrap();
    refused("a folder that holds a file");
    assert_eq!(fs::read_to_string(out.join("kept")).unwrap(), "kept");
    fs::remove_dir_all(&out).unwrap();
    fs::write(&out, "kept").unwrap();
    refused("a file");
    assert_eq!(fs::read_to_string(&out).unwrap(), "kept");
    fs::remove_file(&out).unwrap();
    fs::write(folder.join("request.json"), &request).unwrap();
    fs::set_permissions(&*folder, fs::Permissions::from_mode(0o555)).unwrap();
    let path = folder.join("request.json");
    let ended = ended(
        command(&[
            "compare",
            path.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
        .env("SCREEN_RENDERER_CACHE", &cache),
    );
    fs::set_permissions(&*folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains(out.to_str().unwrap()),
        "{}",
        ended.complained
    );
    assert!(!out.exists() && !cache.exists());
}

#[test]
fn an_app_that_stops_answering_ends_the_run_without_a_folder() {
    let folder = folder_of("stops");
    let mut trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", gone.local_addr().unwrap());
    trial.after.origin.clone_from(&origin);
    let once = thread::spawn(move || drop(gone.accept().unwrap()));
    let failure = trial.tried_in(&folder).unwrap_err().to_string();
    once.join().unwrap();
    assert!(failure.contains(&origin), "{failure}");
    assert!(!folder.join("out").exists());
    assert_eq!(unfinished_in(&folder).len(), 0);
}

#[test]
fn an_app_that_does_not_run_is_named() {
    let folder = folder_of("does-not-run");
    let mut trial = Trial::of_bodies("<p>one</p>", "<p>two</p>");
    trial.before.origin = "http://127.0.0.1:1".to_string();
    let ended = ended(&mut comparing(&folder, &trial.request()));
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("http://127.0.0.1:1"),
        "{}",
        ended.complained
    );
    assert!(!folder.join("out").exists());
}

#[test]
fn a_run_without_a_change_tells_none_and_holds_no_picture() {
    let told = Trial::of_bodies("<p>one</p>", "<p>one</p>").told("no-change");
    assert_eq!(told.materials.compared, 1);
    assert_eq!(told.materials.changes, []);
    assert_eq!(
        (
            told.materials.files.cuts.files,
            told.materials.files.pictures.files
        ),
        (0, 0)
    );
    assert_eq!(
        fs::read_dir(told.folder().join("pictures"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn a_comparison_ends_with_0_and_prints_its_counts() {
    let folder = folder_of("counts");
    let app = |word: &str| {
        let word = format!("<p>{word}</p>");
        let high = format!(
            "<style>div {{ height: 5000px }} @media (min-width: 400px) {{ div {{ height: 10px }} }}</style><div>{word}</div>"
        );
        App::of_pages(&[
            ("/a", &word),
            ("/b", &word),
            ("/c", "<p>same</p>"),
            ("/d", &high),
            ("/e", ""),
        ])
    };
    let trial = Trial::of(app("one"), app("two"))
        .in_looks(&[WIDE, NARROW])
        .on(&["/a", "/b", "/c", "/d", "/e"]);
    let ended = ended(&mut comparing(&folder, &trial.request()));
    assert_eq!(ended.status, Some(0), "{}", ended.complained);
    let path = folder.join("out/materials.json");
    assert_eq!(
        ended.said,
        format!(
            "3 compared, 2 changes, 0 new, 0 gone, 2 not compared\n{}\n",
            path.display()
        )
    );
}

#[test]
fn a_run_that_compared_nothing_fails_with_the_first_reason() {
    let folder = folder_of("nothing");
    let app = || App::that_answers(|_| Answer::page("<p>Broken").with_status(500));
    let trial = Trial::of(app(), app()).on(&["/first", "/second"]);
    let ended = ended(&mut comparing(&folder, &trial.request()));
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("`/first`") && ended.complained.contains("500"),
        "{}",
        ended.complained
    );
    assert!(!folder.join("out").exists());
}

#[test]
fn a_wrong_call_ends_with_2_and_prints_how_it_is_called() {
    for words in [
        &[][..],
        &["compare", "request.json"],
        &["compare", "--out", "out"],
        &["compare", "request.json", "--out"],
        &["compare", "request.json", "--out", "out", "--fast"],
        &["compare", "request.json", "other.json", "--out", "out"],
        &["hovers", "request.json"],
        &["hovers", "request.json", "--out", "out", "--fast"],
        &["install", "now"],
        &["--version", "now"],
        &["draw"],
    ] {
        let ended = ended(&mut command(words));
        assert_eq!(ended.status, Some(2), "{words:?}");
        assert!(
            ended
                .complained
                .contains("screen-renderer compare <request> --out <folder>"),
            "{words:?}"
        );
    }
}

#[test]
fn the_version_names_the_commit_and_the_engine() {
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let commit = String::from_utf8(commit.stdout).unwrap();
    let ended = ended(&mut command(&["--version"]));
    assert_eq!(ended.status, Some(0));
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        ended.said,
        format!(
            "screen-renderer {version} ({})\nchrome-headless-shell 159.0.8154.112\n",
            commit.trim()
        )
    );
}

fn slow_trial_with_status(status: u32) -> Trial {
    let answer = Answer::page("<p>slow</p>").with_status(status).after(3000);
    let app = || {
        let answer = answer.clone();
        App::that_answers(move |_| answer.clone())
    };
    Trial::of(app(), app())
}

fn slow_trial() -> Trial {
    slow_trial_with_status(200)
}

#[test]
fn no_engine_runs_on_after_any_end_of_the_command() {
    let ends = [
        ("-INT", "int", 200),
        ("-TERM", "term", 200),
        ("-HUP", "hup", 200),
        ("-KILL", "kill", 200),
        ("", "after-a-failure", 500),
        ("", "after-a-comparison", 200),
    ];
    let runs = ends.map(|(signal, name, status)| {
        thread::spawn(move || {
            let folder = folder_of(&format!("ends-{name}"));
            let trial = slow_trial_with_status(status);
            let mut run = started(&mut comparing(&folder, &trial.request()));
            assert!(
                wait_until(|| !trial.before.asked_for().is_empty()),
                "{name}"
            );
            let engines = pids_of_the_engines_of(&folder);
            let started_by_them = children_of(&engines);
            assert!(!started_by_them.is_empty(), "{name}");
            if !signal.is_empty() {
                send(signal, &run.id().to_string());
            }
            let has_compared = run.wait().unwrap().success();
            let pids = [engines, started_by_them].concat();
            assert!(wait_until(|| those_that_run_of(&pids).is_empty()), "{name}");
            assert_eq!(has_compared, name == "after-a-comparison", "{name}");
        })
    });
    for run in runs {
        run.join().unwrap();
    }
}

#[test]
fn nothing_of_an_engine_that_was_given_up_runs_beside_the_next() {
    let folder = folder_of("given-up");
    let before = App::that_answers(|asked| {
        if asked.times_before == 0 {
            Answer::page("<p>hangs</p><script>for (;;);</script>")
        } else {
            Answer::page("<p>one</p>").after(3000)
        }
    });
    let trial = Trial::of(before, App::of_pages(&[("/", "<p>one</p>")]));
    let request = folder.join("request.json");
    fs::write(&request, trial.request()).unwrap();
    let comparison = Comparison {
        without_a_sandbox: env::var_os("SCREEN_RENDERER_WITHOUT_A_SANDBOX").is_some(),
        longest_wait: Duration::from_secs(6),
        ..Comparison::of(request, folder.join("out"))
    };
    let run = thread::spawn(move || compare(&comparison).unwrap());
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    let [unfinished] = &unfinished_in(&folder)[..] else {
        panic!("not one folder of a run")
    };
    let engines = pids_of_the_engines_of(&unfinished.join("engines/0/0"));
    let given_up = [children_of(&engines), engines].concat();
    assert!(given_up.len() > 1);
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    assert!(wait_until(|| those_that_run_of(&given_up).is_empty()));
    assert_ne!(
        pids_of_the_engines_of(&unfinished.join("engines/0/1")),
        Vec::<String>::new()
    );
    assert_eq!(run.join().unwrap().compared, 1);
}

#[test]
fn what_a_killed_run_left_is_cleared_by_the_next() {
    let folder = folder_of("killed");
    let trial = slow_trial();
    let mut run = started(&mut comparing(&folder, &trial.request()));
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    run.kill().unwrap();
    run.wait().unwrap();
    assert!(!folder.join("out").exists());
    let [left] = &unfinished_in(&folder)[..] else {
        panic!("not one folder of a run")
    };
    let name = left.file_name().unwrap().to_str().unwrap();
    assert!(name.starts_with("out."), "{name}");
    assert!(wait_until(|| nothing_holds_what_is_left_in(&folder)));
    let next = ended(&mut comparing(&folder, &trial.request()));
    assert_eq!(next.status, Some(0), "{}", next.complained);
    assert!(folder.join("out/materials.json").exists());
    assert_eq!(unfinished_in(&folder).len(), 0);
}

#[test]
fn what_a_killed_run_left_stays_while_its_engines_run() {
    let folder = folder_of("killed-held");
    let trial = slow_trial();
    let mut run = started(&mut comparing(&folder, &trial.request()));
    assert!(wait_until(|| !trial.before.asked_for().is_empty()));
    let engines = pids_of_the_engines_of(&folder);
    for engine in &engines {
        send("-STOP", engine);
    }
    run.kill().unwrap();
    run.wait().unwrap();
    let next = ended(&mut comparing(&folder, &trial.request()));
    let left = unfinished_in(&folder).len();
    for engine in &engines {
        send("-KILL", engine);
    }
    assert!(wait_until(|| pids_of_the_engines_of(&folder).is_empty()));
    assert_eq!((next.status, left), (Some(0), 1), "{}", next.complained);
}

#[test]
fn of_two_runs_with_one_folder_the_first_to_end_fills_it() {
    let folder = folder_of("two-runs");
    let slow = slow_trial();
    let mut first = started(&mut comparing(&folder, &slow.request()));
    assert!(wait_until(|| !slow.before.asked_for().is_empty()));
    let quick = Trial::of_bodies("<p>one</p>", "<p>one</p>");
    let second = ended(&mut comparing(&folder, &quick.request()));
    assert_eq!(second.status, Some(0), "{}", second.complained);
    let written = fs::read_to_string(folder.join("out/materials.json")).unwrap();
    assert!(written.contains(&quick.before.origin));
    assert!(first.try_wait().unwrap().is_none());
    let first = crate::support::command::Ended::of(first.wait_with_output().unwrap());
    assert_eq!(first.status, Some(1));
    assert!(
        first
            .complained
            .contains(folder.join("out").to_str().unwrap()),
        "{}",
        first.complained
    );
    assert_eq!(
        fs::read_to_string(folder.join("out/materials.json")).unwrap(),
        written
    );
    assert_eq!(unfinished_in(&folder).len(), 0);
}
