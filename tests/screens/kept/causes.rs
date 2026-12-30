#![cfg(test)]

use crate::support::kept::Folders;
use crate::support::told::{Told, Value};

fn told_of(name: &str, (before, after): (&str, &str)) -> Told {
    Folders::of_bodies(name, &[("page", before)], &[("page", after)]).told()
}

#[test]
fn a_new_line_and_what_changed_below_it_are_each_told() {
    let of = |line: &str, (color, word): (&str, &str)| {
        format!("{line}<p style='color: {color}'>A text</p><button>{word}</button>")
    };
    let before = of("", ("rgb(0, 0, 0)", "Send it"));
    let after = of("<h2>A new line</h2>", ("rgb(255, 0, 0)", "Save it"));
    let told = told_of("kept-causes", (&before, &after));
    let text = |value: &str| Some(Value::Text(value.to_string()));
    for (kind, style, before, after) in [
        ("new", None, None, text("A new line")),
        ("text", None, text("Send it"), text("Save it")),
        (
            "style",
            Some("color"),
            text("rgb(0, 0, 0)"),
            text("rgb(255, 0, 0)"),
        ),
    ] {
        let mut differences = told.materials.differences.iter();
        assert!(
            differences.any(|one| one.kind == kind
                && one.style.as_deref() == style
                && one.before == before
                && one.after == after),
            "{kind}: {:?}",
            told.materials.differences
        );
    }
    let words = told.materials.words.iter();
    let sent = words.filter(|word| word.before.as_deref() == Some("Send"));
    let saved = sent.map(|word| word.after.clone());
    assert_eq!(saved.collect::<Vec<_>>(), [Some("Save".to_string())]);
}

#[test]
fn a_line_that_is_a_little_lighter_is_no_change() {
    let of = |level: u8| {
        format!(
            "<hr style='margin: 40px 0; border: 0; height: 1px; background: rgb({level}, {level}, {level})'>"
        )
    };
    let lighter = told_of("kept-lighter", (&of(200), &of(208)));
    assert_eq!(lighter.materials.changes.len(), 0);
    let black = told_of("kept-black", (&of(200), &of(0)));
    assert_eq!(black.materials.changes.len(), 1);
}

#[test]
fn one_change_of_two_screens_is_told_once_with_both_names() {
    let of = |body: &'static str| [("first", body), ("second", body)];
    let (before, after) = (of("<p>one</p>"), of("<p>two</p>"));
    let told = Folders::of_bodies("kept-shared", &before, &after).told();
    assert_eq!(told.materials.changes.len(), 1);
    let pages = told.materials.changes[0].pages.iter();
    let scenes = pages.flat_map(|page| page.scenes.clone());
    assert_eq!(scenes.collect::<Vec<_>>(), ["first", "second"]);
}

#[test]
fn a_new_screen_tells_the_text_that_does_not_fit() {
    let held = ("held", "<p>held</p>");
    let wide = (
        "wide",
        "<p style='width: 60px; overflow: hidden; white-space: nowrap'>wider than its place</p>",
    );
    let told = Folders::of_bodies("kept-overflow", &[held], &[held, wide]).told();
    assert_eq!(told.materials.new[0].screens[0].scene, "wide");
    assert_eq!(told.kinds(), ["overflow"]);
}
