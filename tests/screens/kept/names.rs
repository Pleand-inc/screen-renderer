#![cfg(test)]

use std::fs;

use crate::support::folder_of;
use crate::support::kept::{files_in, names_in, reading_of};
use crate::support::lent::Lent;

#[test]
fn a_name_that_is_kept_again_takes_the_place_of_its_earlier_screen_alone() {
    let folder = folder_of("kept-again");
    let kept = folder.join("kept");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>other</p>");
    lent.keep(&page, (&kept, "other"));
    let other = files_in(&kept);
    for word in ["earlier", "later"] {
        lent.write_into(&page, &format!("<p>{word}</p>"));
        lent.keep(&page, (&kept, "again"));
    }
    assert_eq!(names_in(&kept), ["again", "other"]);
    let reading = reading_of((&kept, "again"));
    assert!(reading.contains("later") && !reading.contains("earlier"));
    let files = files_in(&kept);
    assert_eq!(files.len(), 6);
    assert!(other.iter().all(|(path, bytes)| files[path] == *bytes));
}

#[test]
fn each_text_is_the_name_of_a_screen_of_its_own_inside_the_folder() {
    let folder = folder_of("kept-names");
    let around = folder.join("around");
    let kept = around.join("kept");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>named</p>");
    let long = "가".repeat(300);
    let mut names = [
        "목록 / 360",
        "목록 - 360",
        "../목록",
        "List",
        "list",
        &long,
        "two\nlines",
    ];
    for name in names {
        lent.keep(&page, (&kept, name));
    }
    names.sort_unstable();
    assert_eq!(names_in(&kept), names);
    assert_eq!(fs::read_dir(&around).unwrap().count(), 1);
}
