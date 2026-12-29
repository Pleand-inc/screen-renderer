#![cfg(test)]

use std::env;
use std::fs;
#[cfg(target_os = "macos")]
use std::process::Command;
#[cfg(target_os = "macos")]
use std::thread;
#[cfg(target_os = "macos")]
use std::time::Duration;

use serde::Deserialize;

#[cfg(target_os = "macos")]
use crate::support::app::Answer;
use crate::support::app::App;
#[cfg(target_os = "macos")]
use crate::support::command::pids_of_the_engines_of;
use crate::support::command::{command, ended};
use crate::support::engines::{VERSION, engine_that_runs, program_at};
#[cfg(target_os = "macos")]
use crate::support::engines::{
    children_of, connections_of, the_finder_is_seen_in_the_dock, what_appears_of,
};
use crate::support::folder_of;
use crate::support::lent::{Lent, ended_while_the_input_is_open, lending};

#[derive(Deserialize)]
struct Version {
    product: String,
}

#[test]
fn the_lent_engine_tells_the_version_that_the_tool_prints() {
    let printed = ended(&mut command(&["--version"])).said;
    let version = printed
        .lines()
        .find_map(|line| line.strip_prefix("chrome-headless-shell "));
    let folder = folder_of("lent-version");
    let mut lent = Lent::beside(&folder);
    let told = lent.ask::<Version>("Browser.getVersion", "");
    assert_eq!(told.product, format!("HeadlessChrome/{}", version.unwrap()));
}

#[test]
fn a_page_that_is_higher_than_its_window_shows_no_scrollbar() {
    let app = App::of_pages(&[("/", "<div style='height: 4000px'></div>")]);
    let folder = folder_of("lent-setting");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_at(&app.origin);
    let told = lent.told_by(
        &page,
        "[innerHeight < document.documentElement.scrollHeight, innerWidth === document.documentElement.clientWidth].join(' ')",
    );
    assert_eq!(told, "true true");
}

#[test]
fn a_page_is_told_that_the_computer_has_a_mouse() {
    let folder = folder_of("lent-mouse");
    let mut lent = Lent::beside(&folder);
    let page = lent.empty_page();
    let told = lent.told_by(
        &page,
        "['hover: hover', 'any-hover: hover', 'pointer: fine', 'any-pointer: fine', 'any-pointer: coarse'].map(asked => matchMedia(`(${asked})`).matches).join(' ')",
    );
    assert_eq!(told, "true true true true false");
}

#[test]
fn an_engine_that_the_cache_does_not_hold_is_downloaded_before_it_is_lent() {
    let folder = folder_of("lent-without-the-engine");
    for others in [&[][..], &["1.0.0.0-mac-arm64"]] {
        let cache = folder.join(format!("cache-beside-{}", others.len()));
        fs::create_dir(&cache).unwrap();
        for other in others {
            fs::create_dir(cache.join(other)).unwrap();
        }
        let mut lent =
            Lent::of(lending(&folder, &["127.0.0.1"]).env("SCREEN_RENDERER_CACHE", &cache));
        assert!(lent.answers());
        assert_eq!(lent.heard.len(), 1, "{:?}", lent.heard);
        let ended = lent.ended();
        assert_eq!((ended.status, ended.said.as_str()), (Some(0), ""));
        assert!(
            ended.complained.contains(&format!(
                "downloading the engine chrome-headless-shell {VERSION}"
            )),
            "{}",
            ended.complained
        );
        assert_eq!(fs::read_dir(&cache).unwrap().count(), others.len() + 1);
        assert!(others.iter().all(|other| cache.join(other).exists()));
        fs::remove_dir_all(cache).unwrap();
    }
}

#[test]
fn an_engine_that_arrives_with_another_sum_is_not_lent() {
    let folder = folder_of("lent-another-sum");
    let cache = folder.join("cache");
    program_at(&folder.join("bin/curl"), "printf 'another archive'");
    let path = format!(
        "{}:{}",
        folder.join("bin").display(),
        env::var("PATH").unwrap()
    );
    let ended = ended_while_the_input_is_open(
        lending(&folder, &["127.0.0.1"])
            .env("SCREEN_RENDERER_CACHE", &cache)
            .env("PATH", path),
    );
    assert_eq!((ended.status, ended.said.as_str()), (Some(1), ""));
    assert!(
        ended.complained.contains(&format!(
            "{VERSION} cannot be installed: the SHA-256 of the archive is another one"
        )),
        "{}",
        ended.complained
    );
    assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
}

#[cfg(target_os = "macos")]
#[test]
fn nothing_appears_is_heard_or_listens_while_a_page_is_used() {
    let folder = folder_of("lent-appears");
    let app = App::that_answers(|_| {
        Answer::page("<p>asks</p><script>
        navigator.geolocation.getCurrentPosition(() => {}, () => {});
        navigator.mediaDevices.getUserMedia({ audio: true, video: true }).catch(() => {});
        Notification.requestPermission();
        const sound = new AudioContext(); const tone = sound.createOscillator(); tone.connect(sound.destination); tone.start();
        </script>")
    });
    let nothing = what_appears_of(&[]);
    assert!(the_finder_is_seen_in_the_dock());
    let mut lent = Lent::beside(&folder);
    let page = lent.page_at(&app.origin);
    for _ in 0..4 {
        let engines = pids_of_the_engines_of(&folder);
        assert_ne!(engines, Vec::<String>::new());
        let pids = [children_of(&engines), engines].concat();
        assert_eq!(what_appears_of(&pids), nothing);
        let listening = connections_of(&pids)
            .into_iter()
            .filter(|one| !one.contains("->"));
        assert_eq!(listening.collect::<Vec<_>>(), Vec::<String>::new());
        assert_eq!(lent.told_by(&page, "document.body.innerText"), "asks");
        thread::sleep(Duration::from_secs(1));
    }
    let flags = Command::new("ps")
        .args(["-o", "command=", "-p"])
        .arg(pids_of_the_engines_of(&folder).join(","))
        .output()
        .unwrap();
    let flags = String::from_utf8(flags.stdout).unwrap();
    assert!(flags.contains(" --mute-audio "));
}

#[test]
fn a_page_that_asks_for_a_permission_is_refused() {
    let app = App::of_pages(&[("/", "<p>asks</p>")]);
    let folder = folder_of("lent-permissions");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_at(&app.origin);
    let told = lent.told_by(
        &page,
        "(async () => {
            const place = await new Promise((tell) => navigator.geolocation.getCurrentPosition(() => tell('given'), ({ code }) => tell(code === GeolocationPositionError.PERMISSION_DENIED ? 'refused' : 'failed')));
            const camera = await navigator.mediaDevices.getUserMedia({ video: true }).then(() => 'given', () => 'refused');
            return [place, camera, Notification.permission].join(' ');
        })()",
    );
    assert_eq!(told, "refused refused denied");
}

#[test]
fn a_lent_engine_that_gets_no_sandbox_ends_the_call_with_the_flag_that_starts_it() {
    let folder = folder_of("lent-no-sandbox");
    let cache = folder.join("cache");
    engine_that_runs(&cache, "echo 'No usable sandbox!' >&2\nexit 1");
    let ended = ended_while_the_input_is_open(
        command(&["engine", "--reach", "127.0.0.1"])
            .env("SCREEN_RENDERER_CACHE", &cache)
            .env("TMPDIR", &*folder),
    );
    assert_eq!(ended.status, Some(1));
    assert!(
        ended.complained.contains("No usable sandbox!")
            && ended.complained.contains("`--no-sandbox`"),
        "{}",
        ended.complained
    );
}

#[test]
fn the_lent_engine_is_started_without_its_sandbox_only_when_the_call_is_told_to() {
    let folder = folder_of("lent-told-no-sandbox");
    let cache = folder.join("cache");
    engine_that_runs(&cache, "echo \"started with $*\" >&2\nexit 1");
    for (words, is_without_a_sandbox) in [
        (
            &["engine", "--reach", "127.0.0.1", "--no-sandbox"][..],
            true,
        ),
        (&["engine", "--reach", "127.0.0.1"], false),
    ] {
        let ended = ended_while_the_input_is_open(
            command(words)
                .env("SCREEN_RENDERER_CACHE", &cache)
                .env("TMPDIR", &*folder),
        );
        let mut lines = ended.complained.lines();
        let started = lines.find(|line| line.starts_with("started with"));
        let flags = started.unwrap().split(' ').collect::<Vec<_>>();
        assert_eq!(flags.contains(&"--no-sandbox"), is_without_a_sandbox);
    }
}
