#![cfg(test)]

use crate::hovers::compared::covered_in_the_build_before_alone;
use crate::support::app::App;
use crate::support::told::{
    Element, HoverValue, NotHovered, Page, PageOfOneBuild, Place, Shown, Sides,
};
use crate::support::{Drawing, NARROW, Trial, WIDE, hovered, screen};

const BLUE: [u8; 3] = [0, 0, 255];

const RED: [u8; 3] = [255, 0, 0];

fn link_that_takes(color: &str) -> String {
    format!(
        "<style>a {{ display: block; color: rgb(0, 0, 0) }} a:hover {{ color: {color} }}</style><a href=/more>More</a>"
    )
}

#[test]
fn a_change_at_rest_holds_the_state_rest_and_no_element() {
    let told = Trial::of_bodies("<p>One</p>", "<p>Two</p>").told("state-at-rest");
    let changes = &told.materials.changes;
    assert_eq!(changes.len(), 1);
    assert_eq!(
        (changes[0].state.as_str(), &changes[0].element),
        ("rest", &None)
    );
}

#[test]
fn a_change_under_the_pointer_holds_its_element_and_shows_both_builds_under_the_pointer() {
    let told = Trial::of_bodies(
        &link_that_takes("rgb(0, 0, 255)"),
        &link_that_takes("rgb(255, 0, 0)"),
    )
    .with_hovers()
    .told("state-under-the-pointer");
    let changes = &told.materials.changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    let change = &changes[0];
    assert_eq!(change.state, "hover");
    let Some(Element { tag, text, place }) = &change.element else {
        panic!("no element")
    };
    assert_eq!((tag.as_str(), text.as_str(), place.left), ("a", "More", 0));
    assert!(place.width > 0 && place.height > 0, "{place:?}");
    for (path, shown, other) in [
        (&change.cuts.before, BLUE, RED),
        (&change.pictures.before, BLUE, RED),
        (&change.cuts.after, RED, BLUE),
        (&change.pictures.after, RED, BLUE),
    ] {
        let picture = told.picture(path);
        assert!(picture.has(shown) && !picture.has(other), "{path}");
    }
}

#[test]
fn the_same_points_at_rest_and_under_the_pointer_are_two_changes() {
    let at_rest = |color: &str| {
        format!("<div style='width: 100px; height: 20px; background: {color}'></div>")
    };
    let under = |color: &str| {
        format!(
            "<style>a {{ display: block; width: 100px; height: 20px }} a:hover {{ background: {color} }}</style><a href=/more></a><p>Words</p>"
        )
    };
    let before = App::of_pages(&[
        ("/rest", &at_rest("rgb(0, 0, 255)")),
        ("/hover", &under("rgb(0, 0, 255)")),
    ]);
    let after = App::of_pages(&[
        ("/rest", &at_rest("rgb(255, 0, 0)")),
        ("/hover", &under("rgb(255, 0, 0)")),
    ]);
    let told = Trial::of(before, after)
        .on(&["/rest", "/hover"])
        .with_hovers()
        .told("state-rest-and-hover");
    let changes = told.materials.changes.iter();
    let states = changes.map(|change| (change.state.as_str(), change.shown.address.as_str()));
    assert_eq!(
        states.collect::<Vec<_>>(),
        [("rest", "/rest"), ("hover", "/hover")]
    );
}

#[test]
fn one_change_under_the_pointer_at_two_places_is_one_with_the_place_of_the_screen_shown() {
    let lower = |page: &str| format!("<div style='height: 100px'></div>{page}");
    let (blue, red) = (
        link_that_takes("rgb(0, 0, 255)"),
        link_that_takes("rgb(255, 0, 0)"),
    );
    let before = App::of_pages(&[("/high", &blue), ("/low", &lower(&blue))]);
    let after = App::of_pages(&[("/high", &red), ("/low", &lower(&red))]);
    let told = Trial::of(before, after)
        .on(&["/low", "/high"])
        .with_hovers()
        .told("state-two-places");
    let changes = &told.materials.changes;
    assert_eq!(changes.len(), 1, "{changes:?}");
    assert_eq!((changes[0].screens, changes[0].places), (2, 2));
    assert_eq!(changes[0].shown.address, "/low");
    let element = changes[0].element.as_ref().unwrap();
    assert_eq!(element.place.top, 100);
}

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
        assert!(drawn.folder().join(path).is_file(), "{path}");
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

fn link(text: &str, (width, height, style): (u32, u32, &str)) -> String {
    format!(
        "<a href=/x style='display: block; width: {width}px; height: {height}px; {style}'>{text}</a>"
    )
}

fn in_a_box(element: &str, layer: &str) -> String {
    format!("<div style='position: relative'>{element}{layer}</div>")
}

const LAYER: &str = "<div style='position: absolute; left: 0; top: 0; bottom: 0; width: 300px; background: rgb(0, 0, 0)'></div>";

fn covered(element: &str) -> String {
    in_a_box(element, LAYER)
}

fn page_of_one_build(path: &str, address: &str) -> PageOfOneBuild {
    PageOfOneBuild {
        path: path.to_string(),
        address: address.to_string(),
        title: "A page".to_string(),
        scenes: vec!["plain".to_string()],
        screens: 1,
    }
}

#[test]
fn an_element_that_was_not_hovered_is_named_with_its_look_the_reason_its_screens_and_its_pages() {
    let page = "<style>a { display: block; width: 200px; height: 40px } .layer { position: absolute; left: 80px; top: 0; width: 40px; height: 40px; background: rgb(0, 0, 0) }</style><a href=/x>Covered</a><div class=layer></div>";
    let drawn = Drawing::of(App::of_pages(&[("/list", page)]))
        .on(&["/list"])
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
            look: "wide".to_string(),
            reason: "covered".to_string(),
            build: None,
            screens: 1,
            pages: vec![page_of_one_build("/list", "/list")],
            shown: Shown {
                address: "/list".to_string(),
                scene: "plain".to_string(),
            },
        }]
    );
}

#[test]
fn one_covered_link_on_two_screens_is_one_with_the_place_of_the_screen_that_it_names() {
    let high = covered(&link("More", (200, 40, "")));
    let low = format!("<div style='height: 100px'></div>{high}");
    let drawn = Drawing::of(App::of_pages(&[("/high", &high), ("/low", &low)]))
        .on(&["/low?first", "/high"])
        .drawn("hovers-not-hovered-two-screens");
    let named = &drawn.materials.not_hovered;
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0].screens, 2);
    assert_eq!(
        named[0].pages,
        [
            page_of_one_build("/low", "/low?first"),
            page_of_one_build("/high", "/high")
        ]
    );
    assert_eq!(named[0].shown.address, "/low?first");
    assert_eq!((named[0].place.top, named[0].place.left), (100, 0));
}

#[test]
fn two_covered_links_of_one_screen_that_differ_in_a_style_alone_are_one_on_one_screen() {
    let black = covered(&link("More", (200, 40, "color: rgb(0, 0, 0)")));
    let red = covered(&link("More", (200, 40, "color: rgb(255, 0, 0)")));
    let drawn = Drawing::of_body(&format!("{black}{red}")).drawn("hovers-not-hovered-colors");
    let named = &drawn.materials.not_hovered;
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!((named[0].screens, named[0].pages[0].screens), (1, 1));
    let place = named[0].place;
    assert!(place.left == 0 && [0, 40].contains(&place.top), "{place:?}");
}

#[test]
fn covered_elements_with_another_tag_or_another_height_are_apart() {
    let body = [
        covered(&link("More", (200, 40, ""))),
        covered(
            "<button style='all: unset; display: block; width: 200px; height: 40px'>More</button>",
        ),
        covered(&link("More", (200, 80, ""))),
    ];
    let drawn = Drawing::of_body(&body.concat()).drawn("hovers-not-hovered-tags-and-heights");
    let named = drawn.materials.not_hovered.iter();
    let named = named.map(|one| (one.tag.as_str(), one.place.height));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [("a", 40), ("button", 40), ("a", 80)]
    );
}

#[test]
fn covered_links_with_another_text_are_apart() {
    let page = |text: &str| covered(&link(text, (200, 40, "")));
    let app = App::of_pages(&[("/more", &page("More")), ("/less", &page("Less"))]);
    let drawn = Drawing::of(app)
        .on(&["/more", "/less"])
        .drawn("hovers-not-hovered-texts");
    let named = drawn.materials.not_hovered.iter();
    let named = named.map(|one| (one.text.as_str(), one.screens));
    assert_eq!(named.collect::<Vec<_>>(), [("More", 1), ("Less", 1)]);
}

#[test]
fn the_look_the_reason_and_the_width_each_keep_elements_apart() {
    let changed = format!(
        "<button id=opens style='all: unset'>Open</button><div id=menu style='display: none'>Opened</div>{}<script>opens.onmouseenter = () => {{ menu.style.display = 'block' }}</script>",
        link("More", (100, 40, ""))
    );
    let app = App::of_pages(&[
        ("/covered", &covered(&link("More", (100, 40, "")))),
        ("/changed", &changed),
        ("/wider", &covered(&link("More", (200, 40, "")))),
    ]);
    let drawn = Drawing::of(app)
        .on(&["/covered", "/changed", "/wider"])
        .in_looks(&[WIDE, NARROW])
        .drawn("hovers-not-hovered-looks-reasons-widths");
    let named = drawn.materials.not_hovered.iter();
    let named = named.map(|one| {
        let told = (one.look.as_str(), one.reason.as_str());
        (told, one.place.width, one.shown.address.as_str())
    });
    assert_eq!(
        named.collect::<Vec<_>>(),
        [
            (("wide", "covered"), 100, "/covered"),
            (("narrow", "covered"), 100, "/covered"),
            (("wide", "page changed"), 100, "/changed"),
            (("narrow", "page changed"), 100, "/changed"),
            (("wide", "covered"), 200, "/wider"),
            (("narrow", "covered"), 200, "/wider"),
        ]
    );
}

#[test]
fn one_link_covered_in_another_build_on_each_screen_is_two_with_the_titles_of_both_builds() {
    let page = |title: &str, layer: &str| {
        let titled = format!("<script>document.title = '{title}'</script>");
        titled + &in_a_box(&link("More", (200, 40, "")), layer)
    };
    let before = App::of_pages(&[
        ("/first", &page("Before", LAYER)),
        ("/second", &page("Before", "")),
    ]);
    let after = App::of_pages(&[
        ("/first", &page("After", "")),
        ("/second", &page("After", LAYER)),
    ]);
    let told = Trial::of(before, after)
        .on(&["/first", "/second"])
        .with_hovers()
        .told("not-hovered-in-two-builds");
    let titles = Sides {
        before: Some("Before".to_string()),
        after: Some("After".to_string()),
    };
    let page = |path: &str| Page {
        path: path.to_string(),
        address: path.to_string(),
        titles: titles.clone(),
        scenes: vec!["plain".to_string()],
        screens: 1,
    };
    let named = told.materials.not_hovered.iter();
    let named = named.map(|one| (one.build.as_deref(), one.screens, one.pages.clone()));
    assert_eq!(
        named.collect::<Vec<_>>(),
        [
            (Some("before"), 1, vec![page("/first")]),
            (Some("after"), 1, vec![page("/second")]),
        ]
    );
}

#[test]
fn a_button_that_the_build_after_adds_is_held_among_the_hovers_alone() {
    let link = "<style>a:hover { color: rgb(0, 0, 255) } button { all: unset } button:hover { color: rgb(255, 0, 0) }</style><a href=/more>More</a>";
    let told = Trial::of_bodies(link, &format!("{link} <button>Added</button>"))
        .with_hovers()
        .told("hovers-of-compare");
    let hovers = &told.materials.hovers;
    let elements = hovers.iter().map(|hover| hover.element.tag.as_str());
    assert_eq!(elements.collect::<Vec<_>>(), ["button"]);
    for path in [&hovers[0].cuts.rest, &hovers[0].cuts.hover] {
        assert!(told.folder().join(path).is_file(), "{path}");
    }
}

#[test]
fn an_element_covered_on_a_screen_of_the_build_after_alone_is_named_with_the_build_after() {
    let page = "<style>a { display: block; width: 200px; height: 40px } .layer { position: absolute; left: 80px; top: 0; width: 40px; height: 40px; background: rgb(0, 0, 0) }</style><a href=/x>Covered</a><div class=layer></div><p>Words</p>";
    let mut trial = Trial::of(App::of_pages(&[]), App::of_pages(&[("/new", page)]));
    trial.screens = vec![hovered(&screen("/new", ("plain", false, true)))];
    let told = trial.told("not-hovered-in-the-build-after-alone");
    let named = told.materials.not_hovered.iter();
    let named = named.map(|one| (one.text.as_str(), one.build.as_deref()));
    assert_eq!(named.collect::<Vec<_>>(), [("Covered", Some("after"))]);
}

#[test]
fn an_element_covered_in_one_build_is_named_with_that_build() {
    let told = covered_in_the_build_before_alone("not-hovered-in-one-build");
    let named = &told.materials.not_hovered;
    assert_eq!(named.len(), 1);
    assert_eq!(
        (named[0].tag.as_str(), named[0].build.as_deref()),
        ("a", Some("before"))
    );
}
