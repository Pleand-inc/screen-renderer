#![cfg(test)]

use std::fmt::Write;
use std::fs;

use crate::support::app::App;
use crate::support::command::engine_that_notes_what_it_is_asked;
use crate::support::folder_of;
use crate::support::kept::{KEEP, names_in, params_of};
use crate::support::lent::{Lent, Nothing, Page, heading_of, lending};

const A_STATE: &str = "<style>@keyframes turn { to { rotate: 360deg } } b { display: inline-block; animation: turn 60s infinite }</style>
    <input value=field><p>selected</p>
    <div style='height: 50px; overflow: auto'><div style='height: 500px'>high</div></div><b>turns</b>
    <script>
    let changes = 0;
    new MutationObserver((noted) => { changes += noted.length })
        .observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
    document.querySelector('input').focus();
    getSelection().selectAllChildren(document.querySelector('p'));
    document.querySelector('div').scrollTop = 70;
    </script>";

const WHAT_STANDS: &str = "JSON.stringify([
    document.documentElement.outerHTML, Object.getOwnPropertyNames(window).sort(), innerWidth, innerHeight,
    document.activeElement.tagName, String(getSelection()), document.querySelector('div').scrollTop, scrollY,
    document.getAnimations().map((one) => one.playState), changes,
])";

pub fn open_a_dialog_on(lent: &mut Lent, page: &Page) {
    lent.told_by(page, "setTimeout(() => alert('open')); ''");
    lent.hear_until(|heading| heading.method.as_deref() == Some("Page.javascriptDialogOpening"));
}

#[test]
fn a_page_that_was_kept_is_as_it_was() {
    let folder = folder_of("kept-untouched");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of(A_STATE);
    let before = lent.told_by(&page, WHAT_STANDS);
    lent.keep(&page, (&folder.join("kept"), "state"));
    assert_eq!(lent.told_by(&page, WHAT_STANDS), before);
    assert!(
        before.contains(r#""selected",70,0,["running"]"#),
        "{before}"
    );
    lent.told_by(&page, "document.body.title = 'more'; ''");
    assert_ne!(lent.told_by(&page, WHAT_STANDS), before);
}

#[test]
fn a_session_hears_of_the_events_that_the_caller_turned_on_and_of_no_other() {
    let app = App::of_pages(&[("/", "<p>asks</p>"), ("/file", "file")]);
    let folder = folder_of("kept-events");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_at(&app.origin);
    lent.ask::<Nothing>("Runtime.enable", &page.parts("{}"));
    lent.keep(&page, (&folder.join("kept"), "events"));
    let asks = "console.log('said'); fetch('/file').then((answer) => String(answer.status))";
    assert_eq!(lent.told_by(&page, asks), "200");
    let methods = lent.heard.iter().filter_map(|line| heading_of(line).method);
    let methods = methods.collect::<Vec<_>>();
    assert!(methods.iter().any(|one| one == "Runtime.consoleAPICalled"));
    assert!(!methods.iter().any(|one| one.starts_with("Network.")));
}

#[test]
fn messages_behind_one_that_keeps_are_each_answered_once_under_their_own_id() {
    let folder = folder_of("kept-in-a-row");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>first of a row</p>");
    let parts = page.parts(&params_of((&folder.join("kept"), "row")));
    let mut messages = format!("{{\"id\": 100, \"method\": \"{KEEP}\"{parts}}}\n");
    for id in 101..=120 {
        writeln!(
            messages,
            r#"{{"id": {id}, "method": "Browser.getVersion"}}"#
        )
        .unwrap();
    }
    let before = lent.heard.len();
    lent.write(&messages);
    for _ in 100..=120 {
        lent.hear_until(|heading| heading.id.is_some());
    }
    let answers = lent.heard[before..].iter();
    let ids = answers.filter_map(|line| heading_of(line).id);
    let mut ids = ids.collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, (100..=120).collect::<Vec<u64>>());
    let rest = lent.ended().said;
    assert!(rest.lines().all(|line| heading_of(line).id.is_none()));
}

#[test]
fn a_page_with_an_open_dialog_is_kept_after_it_closed_and_holds_up_no_other() {
    let folder = folder_of("kept-dialog");
    let kept = folder.join("kept");
    let mut lent = Lent::beside(&folder);
    let (waiting, other) = (lent.page_of("<p>waits</p>"), lent.page_of("<p>other</p>"));
    open_a_dialog_on(&mut lent, &waiting);
    let first = lent.say(KEEP, &waiting.parts(&params_of((&kept, "waits"))));
    lent.keep(&other, (&kept, "other"));
    assert_eq!(names_in(&kept), ["other"]);
    lent.say(
        "Page.handleJavaScriptDialog",
        &waiting.parts(r#"{"accept": true}"#),
    );
    lent.hear_until(|heading| heading.id == Some(first));
    assert_eq!(names_in(&kept), ["other", "waits"]);
}

#[test]
fn a_caller_with_the_events_of_the_scripts_hears_of_the_world_of_the_tool() {
    let folder = folder_of("kept-world");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>world</p>");
    lent.ask::<Nothing>("Runtime.enable", &page.parts("{}"));
    let before = lent.heard.len();
    lent.keep(&page, (&folder.join("kept"), "world"));
    let worlds = lent.heard[before..].iter().filter(|line| {
        heading_of(line).method.as_deref() == Some("Runtime.executionContextCreated")
            && line.contains(r#""name":"screen-renderer""#)
    });
    assert_eq!(worlds.count(), 1);
}

#[test]
fn a_message_that_only_names_the_method_of_the_tool_is_given_to_the_engine_as_it_is() {
    let folder = folder_of("kept-or-passed");
    let cache = engine_that_notes_what_it_is_asked(&folder);
    let mut command = lending(&folder, &["127.0.0.1"]);
    let mut lent = Lent::of(command.env("SCREEN_RENDERER_CACHE", cache));
    let page = lent.page_of("<p>passes</p>");
    let kept = page.parts(&params_of((&folder.join("kept"), "passes")));
    let kept = format!("{{\"id\": 100, \"method\": \"{KEEP}\"{kept}}}");
    let named = page.parts(r#"{ "expression":   "'ScreenRenderer.keep \u002b \ud55c'" }"#);
    let named = format!("{{ \"id\":101 , \"method\": \"Runtime.evaluate\"{named} }}");
    let other = r#"{"id": 102,  "method": "ScreenRenderer.other"}"#;
    let before = lent.heard.len();
    lent.write(&format!("{kept}\n{named}\n{other}\n"));
    for _ in 100..=102 {
        lent.hear_until(|heading| heading.id.is_some());
    }
    for (id, said) in [
        (100, r#""result":{"picture":""#),
        (101, r"ScreenRenderer.keep + \ud55c"),
        (102, "'ScreenRenderer.other' wasn't found"),
    ] {
        let answers = lent.heard[before..].iter();
        let answers = answers.filter(|line| heading_of(line).id == Some(id));
        let answers = answers.cloned().collect::<Vec<_>>();
        assert_eq!(answers.len(), 1, "{answers:?}");
        assert!(answers[0].contains(said), "{answers:?}");
    }
    let notes = fs::read_dir(folder.join("asked")).unwrap();
    let asked = notes.map(|note| fs::read_to_string(note.unwrap().path()).unwrap());
    let asked = asked.collect::<Vec<_>>().concat();
    let given = |line: &str| asked.split('\0').filter(|one| *one == line).count();
    assert_eq!((given(&named), given(other)), (1, 1));
    assert!(!asked.contains(&format!("\"{KEEP}\"")));
}
