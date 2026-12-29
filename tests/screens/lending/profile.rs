#![cfg(test)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::Duration;

use crate::support::app::{Answer, App};
use crate::support::command::{
    nothing_holds_what_is_left_in, pids_of_the_engines_of, send, unfinished_in, wait_until,
};
use crate::support::folder_of;
use crate::support::lent::{Lent, Nothing, lending};

const VISITS: &str = "(async () => {
    const cookie = Number(document.cookie.match(/visits=(\\d+)/)?.[1] ?? 0) + 1;
    document.cookie = `visits=${cookie}`;
    localStorage.visits = Number(localStorage.visits ?? 0) + 1;
    const of = (asked) => new Promise((tell, refuse) => { asked.onsuccess = () => tell(asked.result); asked.onerror = refuse; });
    const opening = indexedDB.open('visits');
    opening.onupgradeneeded = () => opening.result.createObjectStore('visits');
    const database = await of(opening);
    const held = await of(database.transaction('visits').objectStore('visits').get('visits')) ?? 0;
    await of(database.transaction('visits', 'readwrite').objectStore('visits').put(held + 1, 'visits'));
    database.close();
    return [cookie, localStorage.visits, held + 1].join(' ');
})()";

fn page() -> App {
    App::of_pages(&[("/", "<p>a page</p>")])
}

#[test]
fn each_call_starts_without_the_cookies_and_the_storage_of_another() {
    let folder = folder_of("lent-visits");
    let app = page();
    for _ in 0..2 {
        let mut lent = Lent::beside(&folder);
        let visits = ["1 1 1", "2 2 2"].map(|_| {
            let page = lent.page_at(&app.origin);
            lent.told_by(&page, VISITS)
        });
        assert_eq!(visits, ["1 1 1", "2 2 2"]);
        assert_eq!(lent.ended().status, Some(0));
    }
}

fn profile_in(folder: &Path) -> PathBuf {
    let [of_the_call] = &unfinished_in(folder)[..] else {
        panic!("not one folder of a call")
    };
    of_the_call.join("result/0/profile")
}

#[test]
fn the_profile_of_a_lent_engine_is_in_a_folder_of_the_call_that_is_gone_at_its_end() {
    let folder = folder_of("lent-profile");
    let mut lent = Lent::beside(&folder);
    lent.page_at(&page().origin);
    assert!(fs::read_dir(profile_in(&folder)).unwrap().count() > 0);
    assert_eq!(lent.ended().status, Some(0));
    assert_eq!(unfinished_in(&folder), Vec::<PathBuf>::new());
}

#[test]
fn a_file_that_a_page_sends_is_not_kept() {
    let folder = folder_of("lent-file");
    let name = format!("sent-to-the-lent-engine-{}.csv", process::id());
    let sent = name.clone();
    let app = App::that_answers(move |_| Answer {
        headers: format!("content-disposition: attachment; filename={sent}\r\n"),
        ..Answer::to_download()
    });
    let mut lent = Lent::of(lending(&folder, &["127.0.0.1"]).current_dir(&*folder));
    let page = lent.empty_page();
    let params = format!(r#"{{"url": "{}/file"}}"#, app.origin);
    lent.ask::<Nothing>("Page.navigate", &page.parts(&params));
    thread::sleep(Duration::from_secs(1));
    assert_eq!(app.asked_for(), ["/file"]);
    assert_eq!(lent.ended().status, Some(0));
    let downloads = PathBuf::from(env::var("HOME").unwrap()).join("Downloads");
    assert!(!downloads.join(&name).exists());
    assert!(!folder.join(&name).exists());
}

#[test]
fn what_stopped_calls_left_is_cleared_by_a_later_one() {
    let folder = folder_of("lent-stopped");
    let app = page();
    for signal in ["-TERM", "-KILL"] {
        let mut lent = Lent::beside(&folder);
        lent.page_at(&app.origin);
        send(signal, &lent.call.id().to_string());
        assert_eq!(lent.ended_by_itself().status, None);
        assert_eq!(unfinished_in(&folder).len(), 1, "{signal}");
        assert!(
            wait_until(|| nothing_holds_what_is_left_in(&folder)),
            "{signal}"
        );
    }
    let mut third = Lent::beside(&folder);
    assert!(third.answers());
    let third = third.ended();
    assert_eq!(third.status, Some(0), "{}", third.complained);
    assert_eq!(unfinished_in(&folder), Vec::<PathBuf>::new());
}

#[test]
fn the_folder_of_a_killed_call_is_left_while_its_engine_runs() {
    let folder = folder_of("lent-held");
    let mut killed = Lent::beside(&folder);
    killed.page_at(&page().origin);
    let engines = pids_of_the_engines_of(&folder);
    for engine in &engines {
        send("-STOP", engine);
    }
    send("-KILL", &killed.call.id().to_string());
    let killed = killed.ended_by_itself().status;
    let mut later = Lent::beside(&folder);
    let answered = later.answers();
    let later = later.ended().status;
    let left = unfinished_in(&folder).len();
    for engine in &engines {
        send("-KILL", engine);
    }
    assert_eq!((killed, answered, later, left), (None, true, Some(0), 1));
    assert!(wait_until(|| nothing_holds_what_is_left_in(&folder)));
    let mut last = Lent::beside(&folder);
    assert!(last.answers());
    assert_eq!(last.ended().status, Some(0));
    assert_eq!(unfinished_in(&folder), Vec::<PathBuf>::new());
}

#[test]
fn a_call_leaves_the_folder_of_one_that_runs() {
    let folder = folder_of("lent-beside");
    let mut first = Lent::beside(&folder);
    let page_of_the_first = first.page_at(&page().origin);
    let profile = profile_in(&folder);
    let mut second = Lent::beside(&folder);
    assert!(second.answers());
    assert_eq!(second.ended().status, Some(0));
    assert_eq!(profile_in(&folder), profile);
    assert!(fs::read_dir(profile).unwrap().count() > 0);
    assert_eq!(
        first.told_by(&page_of_the_first, "document.body.innerText"),
        "a page"
    );
}

#[test]
fn two_calls_at_once_each_have_an_engine_and_cookies_of_their_own() {
    let folder = folder_of("lent-at-once");
    let app = page();
    let mut first = Lent::beside(&folder);
    let mut second = Lent::beside(&folder);
    let page_of_the_first = first.page_at(&app.origin);
    let page_of_the_second = second.page_at(&app.origin);
    first.told_by(&page_of_the_first, "document.cookie = 'first=1'");
    second.told_by(&page_of_the_second, "document.cookie = 'second=2'");
    assert_eq!(
        first.told_by(&page_of_the_first, "document.cookie"),
        "first=1"
    );
    assert_eq!(unfinished_in(&folder).len(), 2);
    assert_eq!(first.ended().status, Some(0));
    assert_eq!(
        second.told_by(&page_of_the_second, "document.cookie"),
        "second=2"
    );
    assert!(fs::read_dir(profile_in(&folder)).unwrap().count() > 0);
}
