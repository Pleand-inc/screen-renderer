#![cfg(test)]

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use crate::kept::sessions::open_a_dialog_on;
use crate::support::app::App;
use crate::support::folder_of;
use crate::support::kept::{KEEP, files_in, names_in, params_of};
use crate::support::lent::{Lent, lending};

#[test]
fn wrong_parameters_are_each_refused_with_their_cause_and_the_next_line_is_kept() {
    let folder = folder_of("kept-wrong");
    let kept = folder.join("kept");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>right</p>");
    let place = serde_json::to_string(&kept).unwrap();
    let right = params_of((&kept, "right"));
    for (params, named) in [
        (format!(r#"{{"folder": {place}}}"#), "`name`"),
        (params_of((&kept, "")), "`name`"),
        (r#"{"name": "right"}"#.to_string(), "`folder`"),
        (r#"{"folder": "", "name": "right"}"#.to_string(), "`folder`"),
        (right.replace('}', r#", "scale": 1}"#), "`scale`"),
    ] {
        let parts = page.parts(&params);
        let refused = lent.refused(&parts);
        let session = format!("\"{}\"", refused.session_id.unwrap());
        assert!(parts.contains(&session), "{named}");
        assert_eq!(refused.error.code, -32602, "{named}");
        let message = refused.error.message;
        assert!(message.contains(named), "{named}: {message}");
    }
    let refused = lent.refused(&format!(r#", "params": {right}"#));
    assert_eq!((refused.session_id, refused.error.code), (None, -32602));
    assert!(refused.error.message.contains("`sessionId`"));
    assert!(!kept.exists());
    lent.keep(&page, (&kept, "right"));
    assert_eq!(names_in(&kept), ["right"]);
}

#[test]
fn a_session_that_cannot_be_read_leaves_the_earlier_screen_as_it_was() {
    let app = App::of_pages(&[
        (
            "/",
            "<script>document.write(`<iframe src='http://my-app.localhost:${location.port}/frame'></iframe>`)</script>",
        ),
        ("/frame", "frame"),
    ]);
    let folder = folder_of("kept-unread");
    let kept = folder.join("kept");
    let params = params_of((&kept, "held"));
    let mut lent = Lent::of(&mut lending(&folder, &["127.0.0.1", "my-app.localhost"]));
    let page = lent.page_at(&app.origin);
    lent.keep(&page, (&kept, "held"));
    let earlier = files_in(&kept);
    let frame = lent.frames_of(&page).remove(0);
    let of_unknown = lent.refused(&format!(r#", "sessionId": "unknown", "params": {params}"#));
    assert_eq!(of_unknown.session_id.as_deref(), Some("unknown"));
    let of_the_frame = lent.refused(&frame.parts(&params));
    lent.resize(&page, (800, 2));
    let of_the_page = lent.refused(&page.parts(&params));
    drop(lent);
    let mut lent = Lent::of(lending(&folder, &["127.0.0.1"]).args(["--scale", "2"]));
    let page = lent.empty_page();
    let of_the_call = lent.refused(&page.parts(&params));
    for (refused, named) in [
        (of_unknown, "Session with given id not found"),
        (of_the_frame, "that of a frame"),
        (of_the_page, "number of pixels"),
        (of_the_call, "number of pixels"),
    ] {
        assert_eq!(refused.error.code, -32000, "{named}");
        let message = refused.error.message;
        assert!(message.contains(named), "{named}: {message}");
    }
    assert_eq!(files_in(&kept), earlier);
}

#[test]
fn a_folder_that_is_a_file_is_refused_by_its_path_and_left_as_it_is() {
    let folder = folder_of("kept-into-a-file");
    let file = folder.join("file");
    fs::write(&file, "of the caller").unwrap();
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>nowhere</p>");
    let refused = lent.refused(&page.parts(&params_of((&file, "nowhere"))));
    assert_eq!(refused.error.code, -32000);
    assert!(refused.error.message.contains(file.to_str().unwrap()));
    assert_eq!(fs::read_to_string(&file).unwrap(), "of the caller");
}

#[test]
fn a_page_that_gives_no_answer_is_refused_after_a_minute() {
    let folder = folder_of("kept-late");
    let kept = folder.join("kept");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>late</p>");
    open_a_dialog_on(&mut lent, &page);
    let begun = Instant::now();
    let id = lent.say(KEEP, &page.parts(&params_of((&kept, "late"))));
    thread::sleep(Duration::from_secs(50));
    assert!(lent.answers());
    let answer = lent.hear_until(|heading| heading.id == Some(id));
    let waited = begun.elapsed();
    assert!(waited >= Duration::from_mins(1), "{waited:?}");
    assert!(answer.contains("no answer in time"), "{answer}");
    assert!(!kept.exists());
    assert!(lent.answers());
}
