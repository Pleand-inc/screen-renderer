#![cfg(test)]

use crate::support::Drawing;
use crate::support::app::App;
use crate::support::told::{HoverValue, NotHovered, PageOfOneBuild, Place};

#[test]
fn a_hover_holds_its_screen_its_element_its_files_and_the_values_that_differ() {
    let page = "<style>a { color: rgb(0, 0, 0) } a:hover { color: rgb(0, 0, 255) }</style><a href=/more>More</a>";
    let drawn = Drawing::of(App::of_pages(&[("/list", page)]))
        .on(&["/list"])
        .drawn("hovers-materials-color");
    let hovers = &drawn.materials.hovers;
    assert_eq!(hovers.len(), 1);
    let hover = &hovers[0];
    assert_eq!(
        (hover.number, hover.look.as_str(), hover.screens),
        (1, "wide", 1)
    );
    assert_eq!(
        hover.pages,
        [PageOfOneBuild {
            path: "/list".to_string(),
            address: "/list".to_string(),
            title: "A page".to_string(),
            scenes: vec!["plain".to_string()],
            screens: 1,
        }]
    );
    assert_eq!(
        (hover.element.tag.as_str(), hover.element.text.as_str()),
        ("a", "More")
    );
    let place = hover.element.place;
    assert_eq!(place.left, 0);
    assert!(
        place.top < 24 && place.width > 0 && place.height > 0,
        "{place:?}"
    );
    for path in [
        &hover.cuts.rest,
        &hover.cuts.hover,
        &hover.pictures.rest,
        &hover.pictures.hover,
    ] {
        assert!(drawn.folder.join(path).is_file(), "{path}");
    }
    let files = &drawn.materials.files;
    assert_eq!((files.cuts.files, files.pictures.files), (2, 2));
    assert_eq!(
        hover.values,
        [HoverValue {
            style: "color".to_string(),
            rest: "rgb(0, 0, 0)".to_string(),
            hover: "rgb(0, 0, 255)".to_string(),
        }]
    );
    assert!(hover.changes_points);
}

#[test]
fn a_button_that_does_not_answer_changes_no_point() {
    let drawn = Drawing::of_body(
        "<style>button { all: unset; background: rgb(0, 0, 0); color: rgb(255, 255, 255) }</style><button>Same</button>",
    )
    .drawn("hovers-materials-same");
    let hover = &drawn.materials.hovers[0];
    assert_eq!(hover.element.tag, "button");
    assert_eq!(hover.values, []);
    assert!(!hover.changes_points);
}

#[test]
fn a_layer_that_a_style_sheet_draws_changes_points_and_no_value() {
    let drawn = Drawing::of_body(
        "<style>a { position: relative } a:hover::before { content: ''; position: absolute; left: 0; top: 0; width: 10px; height: 10px; background: rgb(255, 0, 0) }</style><a href=/more>More</a>",
    )
    .drawn("hovers-materials-layer");
    let hover = &drawn.materials.hovers[0];
    assert_eq!(hover.values, []);
    assert!(hover.changes_points);
}

#[test]
fn hovers_with_one_kind_and_the_same_answer_are_one() {
    let page = |color: &str| {
        format!(
            "<style>a {{ color: rgb(0, 0, 0) }} a:hover {{ color: {color} }}</style><a href=/more>More</a>"
        )
    };
    let (blue, red) = (page("rgb(0, 0, 255)"), page("rgb(255, 0, 0)"));
    let elsewhere = format!("<div style=\"padding: 40px 0 0 30px\">{blue}</div>");
    let app = App::of_pages(&[("/a", &blue), ("/b", &elsewhere), ("/c", &red)]);
    let drawn = Drawing::of(app)
        .on(&["/a", "/a?again", "/b", "/c"])
        .drawn("hovers-materials-one-kind");
    let screens = drawn.materials.hovers.iter().map(|hover| hover.screens);
    assert_eq!(screens.collect::<Vec<_>>(), [3, 1]);
    let told = |path: &str, screens| PageOfOneBuild {
        path: path.to_string(),
        address: path.to_string(),
        title: "A page".to_string(),
        scenes: vec!["plain".to_string()],
        screens,
    };
    assert_eq!(
        drawn.materials.hovers[0].pages,
        [told("/a", 2), told("/b", 1)]
    );
}

#[test]
fn an_element_that_was_not_hovered_is_named_with_its_screen_its_look_and_the_reason() {
    let drawn = Drawing::of_body(
        "<style>a { display: block; width: 200px; height: 40px } .layer { position: absolute; left: 80px; top: 0; width: 40px; height: 40px; background: rgb(0, 0, 0) }</style><a href=/x>Covered</a><div class=layer></div>",
    )
    .drawn("hovers-materials-not-hovered");
    assert_eq!(
        drawn.materials.not_hovered,
        [NotHovered {
            tag: "a".to_string(),
            text: "Covered".to_string(),
            place: Place {
                top: 0,
                left: 0,
                width: 200,
                height: 40,
            },
            address: "/".to_string(),
            scene: "plain".to_string(),
            look: "wide".to_string(),
            reason: "covered".to_string(),
            build: None,
        }]
    );
}
