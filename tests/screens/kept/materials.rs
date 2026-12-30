#![cfg(test)]

use std::fs;

use screen_renderer::VERSION_OF_THE_ENGINE;

use crate::support::app::App;
use crate::support::kept::{Folders, file_of};
use crate::support::lent::Lent;

const ONE: &[(&str, &str)] = &[("page", "<p>one</p>")];

const TWO: &[(&str, &str)] = &[("page", "<p>two</p>")];

#[test]
fn a_change_names_the_page_the_scene_and_the_width_of_its_screen() {
    let folders = Folders::of("kept-materials");
    let sides = [folders.before(), folders.after()];
    let mut lent = Lent::beside(&folders.root);
    for (folder, word) in sides.iter().zip(["one", "two"]) {
        let body = format!("<script>document.title = '목록'</script><p>{word}</p>");
        let app = App::of_pages(&[("/list", &body)]);
        let page = lent.page_at(&format!("{}/list?tab=2", app.origin));
        for width in [360, 1440] {
            lent.resize(&page, (width, 1));
            lent.keep(&page, (folder, &format!("목록 / {width}")));
        }
    }
    drop(lent);
    let told = folders.told();
    let materials = &told.materials;
    let looks = materials.looks.iter();
    let looks = looks.map(|look| (look.name.as_str(), look.width));
    assert_eq!(looks.collect::<Vec<_>>(), [("360", 360), ("1440", 1440)]);
    let mut looks = materials.looks.iter();
    assert!(looks.all(|look| (look.height, look.touch, &look.scheme) == (None, None, &None)));
    let named = [&materials.before, &materials.after];
    assert_eq!(
        named.map(String::as_str),
        sides.each_ref().map(|side| side.to_str().unwrap())
    );
    assert_eq!(materials.engine, VERSION_OF_THE_ENGINE);
    let looks = materials.changes.iter().map(|change| change.look.as_str());
    let mut looks = looks.collect::<Vec<_>>();
    looks.sort_unstable();
    assert_eq!(looks, ["1440", "360"]);
    for change in &materials.changes {
        assert_eq!(change.shown.address, "/list?tab=2");
        assert_eq!(change.shown.scene, format!("목록 / {}", change.look));
        let page = &change.pages[0];
        assert_eq!((&*page.path, &*page.address), ("/list", "/list?tab=2"));
        let titles = [&page.titles.before, &page.titles.after];
        assert_eq!(titles.map(Option::as_deref), [Some("목록"); 2]);
        let text = &change.texts[0];
        assert_eq!((&*text.before, &*text.after), ("one", "two"));
        assert!(text.places.before.is_empty() && text.places.after.is_empty());
    }
}

#[test]
fn a_screen_with_another_address_and_width_is_told_with_the_later_ones() {
    let app = App::of_pages(&[("/old", "<p>one</p>"), ("/new", "<p>one</p>")]);
    let folders = Folders::of("kept-elsewhere");
    let mut lent = Lent::beside(&folders.root);
    for (folder, path, width) in [
        (folders.before(), "/old", 360),
        (folders.after(), "/new", 400),
    ] {
        let page = lent.page_at(&format!("{}{path}", app.origin));
        lent.resize(&page, (width, 1));
        lent.keep(&page, (&folder, "page"));
    }
    drop(lent);
    let told = folders.told();
    assert_eq!(told.materials.changes.len(), 1);
    let change = &told.materials.changes[0];
    assert_eq!((&*change.look, &*change.shown.address), ("400", "/new"));
}

#[test]
fn screens_of_two_versions_of_the_engine_are_compared_and_both_are_named() {
    let folders = Folders::of_bodies("kept-versions", ONE, TWO);
    let note = file_of((&folders.before(), "page"), "json");
    let text = fs::read_to_string(&note).unwrap();
    let earlier = text.replace(VERSION_OF_THE_ENGINE, "1.2.3.4");
    assert_ne!(earlier, text);
    fs::write(note, earlier).unwrap();
    let told = folders.told();
    assert_eq!(told.materials.changes.len(), 1);
    let both = format!("1.2.3.4, {VERSION_OF_THE_ENGINE}");
    assert_eq!(told.materials.engine, both);
}
