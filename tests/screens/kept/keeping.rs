#![cfg(test)]

use std::fs;

use crate::support::app::App;
use crate::support::folder_of;
use crate::support::kept::{Folders, file_of, names_in, sum_of};
use crate::support::lent::Lent;
use crate::support::told::{Value, picture_in};

#[test]
fn a_state_that_the_caller_made_is_in_the_folder_when_the_answer_comes() {
    let app = App::of_pages(&[(
        "/",
        "<button onclick='document.querySelector(`dialog`).showModal()'>Open</button>
        <dialog>Are you sure?</dialog>
        <div style='height: 3000px; background: linear-gradient(red, blue)'></div>",
    )]);
    let folders = Folders::of("kept-state");
    let (before, after) = (folders.before(), folders.after());
    let mut lent = Lent::beside(&folders.root);
    let page = lent.page_at(&app.origin);
    lent.keep(&page, (&before, "asked"));
    let presses = "document.querySelector('button').click(); scrollTo(0, 200); String(scrollY)";
    assert_eq!(lent.told_by(&page, presses), "200");
    let sum = lent.keep(&page, (&after, "asked"));
    assert_eq!(names_in(&after), ["asked"]);
    let picture = file_of((&after, "asked"), "png");
    assert_eq!(sum_of(&fs::read(&picture).unwrap()), sum);
    assert_eq!(
        picture_in(&after, picture.file_name().unwrap().to_str().unwrap()),
        lent.picture_of(&page, &folders.root)
    );
    drop(lent);
    let told = folders.told();
    let asked = Some(Value::Text("Are you sure?".to_string()));
    let mut differences = told.materials.differences.iter();
    let new = differences.find(|one| one.kind == "new" && one.after == asked);
    assert_eq!(new.unwrap().scenes, ["asked"]);
}

#[test]
fn a_page_that_does_not_change_has_the_same_sum_under_two_names() {
    let folder = folder_of("kept-twice");
    let kept = folder.join("kept");
    let mut lent = Lent::beside(&folder);
    let page = lent.page_of("<p>still</p>");
    let first = lent.keep(&page, (&kept, "first"));
    assert_eq!(lent.keep(&page, (&kept, "second")), first);
}
