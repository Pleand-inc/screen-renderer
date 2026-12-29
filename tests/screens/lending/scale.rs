#![cfg(test)]

use std::path::Path;

use crate::support::command::{command, ended};
use crate::support::folder_of;
use crate::support::lent::{Lent, lending};

fn lent_at(folder: &Path, scale: &[&str]) -> Lent {
    Lent::of(lending(folder, &["127.0.0.1"]).args(scale))
}

#[test]
fn a_page_has_the_scale_that_the_call_names_and_one_size_of_its_window() {
    let folder = folder_of("lent-scale");
    for (scale, told) in [
        (&[][..], "1 800 600"),
        (&["--scale", "1"], "1 800 600"),
        (&["--scale", "2"], "2 800 600"),
        (&["--scale", "3"], "3 800 600"),
    ] {
        let mut lent = lent_at(&folder, scale);
        let page = lent.empty_page();
        let expression = "[devicePixelRatio, innerWidth, innerHeight].join(' ')";
        assert_eq!(lent.told_by(&page, expression), told, "{scale:?}");
    }
}

#[test]
fn a_picture_at_the_scale_2_is_twice_as_wide_and_high_as_the_window() {
    let folder = folder_of("lent-picture-at-a-scale");
    let mut lent = lent_at(&folder, &["--scale", "2"]);
    let page = lent.empty_page();
    let picture = lent.picture_of(&page, &folder);
    assert_eq!((picture.width, picture.height), (1600, 1200));
}

#[cfg(target_os = "macos")]
#[test]
fn an_emoji_has_the_width_of_a_screen_of_the_scale() {
    let folder = folder_of("lent-emoji");
    for (scale, width) in [("1", "18"), ("2", "14")] {
        let mut lent = lent_at(&folder, &["--scale", scale]);
        let page = lent.empty_page();
        let told = lent.told_by(
            &page,
            "document.body.innerHTML = `<span style=\"font: 14px 'Apple Color Emoji'\">😀</span>`;
            String(document.querySelector('span').getBoundingClientRect().width)",
        );
        assert_eq!(told, width, "{scale}");
    }
}

#[test]
fn a_comparison_and_hovers_take_no_scale() {
    for call in ["compare", "hovers"] {
        let words = [call, "request.json", "--out", "out", "--scale", "2"];
        let ended = ended(&mut command(&words));
        assert_eq!(ended.status, Some(2), "{call}");
        let how = format!("screen-renderer {call} <request> --out <folder> [--no-sandbox]\n");
        assert!(ended.complained.contains(&how), "{call}");
    }
}
