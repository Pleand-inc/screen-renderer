#![cfg(test)]

use std::fs;
use std::thread;

use crate::support::app::App;
use crate::support::command::ended;
use crate::support::folder_of;
use crate::support::kept::{Folders, file_of, files_in, names_in};
use crate::support::lent::Lent;
use crate::support::told::Told;

const SAME: &[(&str, &str)] = &[("same", "<p>same</p>")];

#[test]
fn two_calls_at_once_keep_into_one_folder() {
    let folder = folder_of("kept-at-once");
    let kept = folder.join("kept");
    thread::scope(|scope| {
        for call in ["first", "second"] {
            let (folder, kept) = (folder.join(call), kept.clone());
            scope.spawn(move || {
                fs::create_dir(&folder).unwrap();
                let mut lent = Lent::beside(&folder);
                let page = lent.page_of("<p>at once</p>");
                for number in 1..=5 {
                    lent.keep(&page, (&kept, &format!("{call} {number}")));
                }
            });
        }
    });
    assert_eq!(names_in(&kept).len(), 10);
    assert_eq!(files_in(&kept).len(), 30);
}

#[test]
fn each_kind_of_screen_is_told_without_an_engine_and_without_the_app() {
    let app = App::of_pages(&[
        ("/same", "<p>same</p>"),
        ("/one", "<p>one</p>"),
        ("/two", "<p>two</p>"),
        ("/gone", "<p>gone</p>"),
        ("/new", "<p>new</p>"),
    ]);
    let folders = Folders::of("kept-kinds");
    let mut lent = Lent::beside(&folders.root);
    for (folder, name, path) in [
        (folders.before(), "same", "/same"),
        (folders.before(), "changed", "/one"),
        (folders.before(), "gone", "/gone"),
        (folders.after(), "same", "/same"),
        (folders.after(), "changed", "/two"),
        (folders.after(), "new", "/new"),
    ] {
        let page = lent.page_at(&format!("{}{path}", app.origin));
        lent.keep(&page, (&folder, name));
    }
    drop(lent);
    assert_eq!(app.asked_for().len(), 6);
    let kept = || [files_in(&folders.before()), files_in(&folders.after())];
    let earlier = kept();
    let cache = folders.root.join("cache");
    let run = ended(folders.comparing().env("SCREEN_RENDERER_CACHE", &cache));
    assert_eq!(run.status, Some(0), "{}", run.complained);
    let said = format!(
        "2 compared, 1 changes, 1 new, 1 gone, 0 not compared\n{}\n",
        folders.out().join("materials.json").display()
    );
    assert_eq!(run.said, said);
    assert!(!cache.exists());
    assert_eq!(app.asked_for().len(), 0);
    assert_eq!(kept(), earlier);
    let told = Told::read(folders.root);
    let materials = &told.materials;
    let (change, new, gone) = (&materials.changes[0], &materials.new[0], &materials.gone[0]);
    let shown = [&change.shown, &new.screens[0], &gone.screens[0]];
    assert_eq!(
        shown.map(|one| one.scene.as_str()),
        ["changed", "new", "gone"]
    );
    for picture in [
        &change.cuts.before,
        &change.cuts.after,
        &change.pictures.before,
        &change.pictures.after,
        &new.pictures[0].picture,
        &gone.pictures[0].picture,
    ] {
        assert!(told.picture(picture).width > 0, "{picture}");
    }
}

#[test]
fn folders_with_the_same_screens_tell_no_change_and_hold_no_picture() {
    let told = Folders::of_bodies("kept-unchanged", SAME, SAME).told();
    assert_eq!(told.materials.compared, 1);
    assert_eq!(told.materials.changes.len(), 0);
    assert_eq!(files_in(&told.folder().join("pictures")).len(), 0);
}

#[test]
fn folders_without_a_common_name_are_compared() {
    let body = "<p>one</p>";
    let folders = Folders::of_bodies("kept-apart", &[("one", body)], &[("other", body)]);
    let run = ended(&mut folders.comparing());
    assert_eq!(run.status, Some(0), "{}", run.complained);
    let counts = "0 compared, 0 changes, 1 new, 1 gone, 0 not compared\n";
    assert!(run.said.starts_with(counts), "{}", run.said);
}

#[test]
fn what_is_no_kept_screen_in_a_folder_is_not_told() {
    let folders = Folders::of_bodies("kept-beside-others", SAME, SAME);
    let after = folders.after();
    let note = file_of((&after, "same"), "json");
    let picture = file_of((&after, "same"), "png");
    fs::write(after.join("notes.txt"), "of the caller").unwrap();
    fs::create_dir(after.join("more")).unwrap();
    fs::copy(&note, after.join("killed.screen.json.7-1")).unwrap();
    fs::copy(&picture, after.join("killed.screen.png")).unwrap();
    fs::copy(&picture, after.join("killed.screen.elements.7-1")).unwrap();
    let told = folders.told();
    assert_eq!(told.materials.compared, 1);
    assert!(told.materials.new.is_empty() && told.materials.changes.is_empty());
}
