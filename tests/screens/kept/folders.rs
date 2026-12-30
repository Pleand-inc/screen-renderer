#![cfg(test)]

use std::fs;

use miniz_oxide::deflate::compress_to_vec;

use crate::support::command::{command, ended};
use crate::support::kept::{Folders, file_of, files_in, reading_of, sum_of};

const ONE: &[(&str, &str)] = &[("one", "<p>one</p>")];

const EARLIER: &[(&str, &str)] = &[
    ("changed", "<p>one</p>"),
    ("gone", "<p>gone</p>"),
    ("same", "<p>same</p>"),
];

const LATER: &[(&str, &str)] = &[
    ("changed", "<p>two</p>"),
    ("new", "<p>new</p>"),
    ("same", "<p>same</p>"),
];

#[test]
fn a_folder_without_a_kept_screen_is_refused_by_its_path() {
    let folders = Folders::of_bodies("kept-none", ONE, ONE);
    let moved = folders.root.join("moved");
    for folder in [folders.before(), folders.after()] {
        fs::rename(&folder, &moved).unwrap();
        let path = format!("`{}`", folder.display());
        assert!(folders.refused().complained.contains(&path));
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("notes.json"), "{}").unwrap();
        assert!(folders.refused().complained.contains(&path));
        fs::remove_dir_all(&folder).unwrap();
        fs::rename(&moved, &folder).unwrap();
    }
}

#[test]
fn a_kept_screen_that_is_not_whole_is_refused_by_its_file() {
    let folders = Folders::of_bodies("kept-damaged", EARLIER, LATER);
    let (before, after) = (folders.before(), folders.after());
    let reading = file_of((&after, "changed"), "elements");
    let cut_off = fs::read(&reading).unwrap().split_off(100);
    let of_another = fs::read(file_of((&after, "new"), "png")).unwrap();
    for (file, damaged) in [
        (file_of((&after, "changed"), "png"), None),
        (reading.clone(), None),
        (reading, Some(cut_off)),
        (file_of((&before, "changed"), "png"), Some(of_another)),
        (file_of((&after, "new"), "png"), None),
        (file_of((&before, "gone"), "png"), None),
        (file_of((&after, "same"), "json"), Some(b"no JSON".to_vec())),
    ] {
        let whole = fs::read(&file).unwrap();
        match damaged {
            Some(bytes) => fs::write(&file, bytes).unwrap(),
            None => fs::remove_file(&file).unwrap(),
        }
        let complained = folders.refused().complained;
        let path = format!("`{}`", file.display());
        assert!(complained.contains(&path), "{path}: {complained}");
        fs::write(&file, whole).unwrap();
    }
    assert_eq!(ended(&mut folders.comparing()).status, Some(0));
}

#[test]
fn a_screen_that_is_the_same_needs_no_picture() {
    let folders = Folders::of_bodies("kept-no-picture", ONE, ONE);
    fs::remove_file(file_of((&folders.before(), "one"), "png")).unwrap();
    assert_eq!(folders.told().materials.changes.len(), 0);
}

#[test]
fn a_reading_with_other_styles_is_refused() {
    let folders = Folders::of_bodies("kept-other-styles", EARLIER, LATER);
    let before = folders.before();
    let of = (&*before, "changed");
    let (note, elements) = (file_of(of, "json"), file_of(of, "elements"));
    let whole = fs::read(&elements).unwrap();
    let text = fs::read_to_string(&note).unwrap();
    let reading = reading_of(of);
    for styles in ["", r#""color","of-a-later-version","#] {
        let other = reading.replacen(r#""color","#, styles, 1);
        assert_ne!(other, reading);
        let other = compress_to_vec(other.as_bytes(), 6);
        fs::write(&elements, &other).unwrap();
        fs::write(&note, text.replace(&sum_of(&whole), &sum_of(&other))).unwrap();
        let complained = folders.refused().complained;
        assert!(complained.contains("`changed`"), "{complained}");
        assert!(complained.contains("reads other styles"), "{complained}");
    }
}

#[test]
fn a_place_for_the_result_that_is_taken_is_left_as_it_is() {
    let folders = Folders::of_bodies("kept-taken", ONE, ONE);
    let out = folders.out();
    let refused = || {
        let run = ended(&mut folders.comparing());
        assert_eq!(run.status, Some(1));
        let path = out.to_str().unwrap();
        assert!(run.complained.contains(path), "{}", run.complained);
    };
    fs::create_dir(&out).unwrap();
    fs::write(out.join("held"), "held").unwrap();
    refused();
    assert_eq!(files_in(&out)[&out.join("held")], b"held");
    fs::remove_dir_all(&out).unwrap();
    fs::write(&out, "held").unwrap();
    refused();
    assert_eq!(fs::read_to_string(&out).unwrap(), "held");
}

#[test]
fn a_wrong_call_prints_how_the_command_is_called() {
    for words in [
        &["one", "--out", "out"][..],
        &["one", "two", "three", "--out", "out"],
        &["one", "two"],
        &["one", "two", "--out", "out", "--no-sandbox"],
    ] {
        let run = ended(command(&["compare-kept"]).args(words));
        assert_eq!(run.status, Some(2), "{words:?}");
        let how = "screen-renderer compare-kept <before> <after> --out <folder>\n";
        assert!(run.complained.contains(how), "{words:?}");
    }
}
