#![cfg(test)]

use std::fmt::Write;
use std::fs::{self, File};
use std::process::Command;

use serde::Deserialize;

use crate::support::app::App;
use crate::support::folder_of;
use crate::support::lent::{Lent, Nothing, heading_of};
use crate::support::told::picture_in;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Targets {
    target_infos: Vec<Nothing>,
}

#[derive(Deserialize)]
struct Screenshot {
    data: String,
}

#[test]
fn a_message_is_answered_while_the_input_is_open_and_nothing_else_is_written() {
    let mut lent = Lent::beside(&folder_of("lent-answer"));
    let targets = lent.ask::<Targets>("Target.getTargets", "");
    assert!(targets.target_infos.len() < 2);
    let heard = lent.heard.join("\n") + "\n" + &lent.ended().said;
    for line in heard.lines() {
        let heading = heading_of(line);
        assert!(heading.id.is_some() || heading.method.is_some(), "{line}");
    }
}

#[test]
fn twenty_messages_that_are_written_at_once_are_answered_in_their_order() {
    let mut lent = Lent::beside(&folder_of("lent-in-a-row"));
    let mut messages = String::new();
    for id in 1..=20 {
        writeln!(
            messages,
            r#"{{"id": {id}, "method": "Browser.getVersion"}}"#
        )
        .unwrap();
    }
    lent.write(&messages);
    lent.hear_until(|heading| heading.id == Some(20));
    let answered = lent.heard.iter().filter_map(|line| heading_of(line).id);
    assert_eq!(answered.collect::<Vec<_>>(), (1..=20).collect::<Vec<u64>>());
}

#[test]
fn the_events_of_a_load_are_written_while_the_input_is_open() {
    let app = App::of_pages(&[("/", "<p>loads</p>")]);
    let mut lent = Lent::beside(&folder_of("lent-events"));
    lent.page_at(&app.origin);
    let events = lent
        .heard
        .iter()
        .filter_map(|line| heading_of(line).method)
        .collect::<Vec<_>>();
    for event in [
        "Page.frameNavigated",
        "Page.domContentEventFired",
        "Page.loadEventFired",
    ] {
        assert!(events.iter().any(|one| one == event), "{event}: {events:?}");
    }
}

#[test]
fn a_picture_of_a_high_page_is_one_line() {
    let folder = folder_of("lent-picture");
    let app = App::of_pages(&[(
        "/",
        "<canvas width=1440 height=4000 style='display: block'></canvas><script>
        const context = document.querySelector('canvas').getContext('2d');
        const points = context.createImageData(1440, 4000);
        for (let at = 0; at < points.data.length; at += 65536) crypto.getRandomValues(points.data.subarray(at, at + 65536));
        for (let at = 3; at < points.data.length; at += 4) points.data[at] = 255;
        points.data.set([17, 34, 51, 255], points.data.length - 4);
        context.putImageData(points, 0, 0);
        </script>",
    )]);
    let mut lent = Lent::beside(&folder);
    let page = lent.page_at(&app.origin);
    lent.ask::<Nothing>(
        "Emulation.setDeviceMetricsOverride",
        &page.parts(r#"{"width": 1440, "height": 4000, "deviceScaleFactor": 1, "mobile": false}"#),
    );
    let taken = lent.ask::<Screenshot>("Page.captureScreenshot", &page.parts("{}"));
    assert!(taken.data.len() > 10_000_000, "{}", taken.data.len());
    fs::write(folder.join("picture.txt"), taken.data).unwrap();
    let decoded = Command::new("base64")
        .arg("-d")
        .stdin(File::open(folder.join("picture.txt")).unwrap())
        .stdout(File::create(folder.join("picture.png")).unwrap())
        .status()
        .unwrap();
    assert!(decoded.success());
    let picture = picture_in(&folder, "picture.png");
    assert_eq!((picture.width, picture.height), (1440, 4000));
    assert_eq!(picture.at(1439, 3999), [17, 34, 51, 255]);
}

#[test]
fn letters_outside_ascii_and_escapes_come_back_as_they_were_meant() {
    let mut lent = Lent::beside(&folder_of("lent-letters"));
    let page = lent.empty_page();
    let written = r#""`한é😀 \ud55c\u00e9\ud83d\ude00 \n \"`""#;
    let parts = page.parts(&format!(r#"{{"expression": {written}}}"#));
    assert_eq!(lent.evaluated(&parts), "한é😀 한é😀 \n \"");
}

#[test]
fn a_line_that_is_no_json_leaves_the_next_message_answered() {
    let mut lent = Lent::beside(&folder_of("lent-no-json"));
    lent.write("this is no JSON\n");
    assert!(lent.answers());
    assert_eq!(lent.ended().status, Some(0));
}
