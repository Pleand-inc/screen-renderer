use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::place::Place;
use crate::points::SIDE_OF_A_SQUARE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Group {
    Paint,
    Type,
    Layout,
}

const STYLES: [(&str, Group); 32] = [
    ("background-color", Group::Paint),
    ("background-image", Group::Paint),
    ("border", Group::Paint),
    ("border-radius", Group::Paint),
    ("box-shadow", Group::Paint),
    ("opacity", Group::Paint),
    ("transform", Group::Paint),
    ("visibility", Group::Paint),
    ("color", Group::Type),
    ("font-family", Group::Type),
    ("font-size", Group::Type),
    ("font-style", Group::Type),
    ("font-weight", Group::Type),
    ("letter-spacing", Group::Type),
    ("line-height", Group::Type),
    ("list-style-type", Group::Type),
    ("text-align", Group::Type),
    ("text-decoration-line", Group::Type),
    ("text-transform", Group::Type),
    ("white-space", Group::Type),
    ("align-items", Group::Layout),
    ("column-gap", Group::Layout),
    ("display", Group::Layout),
    ("flex-direction", Group::Layout),
    ("flex-wrap", Group::Layout),
    ("grid-template-columns", Group::Layout),
    ("justify-content", Group::Layout),
    ("margin", Group::Layout),
    ("overflow-x", Group::Layout),
    ("padding", Group::Layout),
    ("position", Group::Layout),
    ("row-gap", Group::Layout),
];

const FEWEST_LINES_OF_A_BROKEN_TEXT: u32 = 3;

const MOST_CHARACTERS_OF_A_BROKEN_LINE: u32 = 2;

const TAGS_WITHOUT_TEXT: [&str; 4] = ["img", "picture", "video", "canvas"];

pub fn names_of_the_styles() -> Vec<String> {
    STYLES.iter().map(|(name, _)| (*name).to_string()).collect()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Element {
    pub parent: Option<usize>,
    pub tag: String,
    pub heading: String,
    pub text: String,
    pub own: String,
    pub place: Place,
    pub overflow: u32,
    pub characters: u32,
    pub lines: u32,
    pub styles: Vec<String>,
}

impl Element {
    fn breaks_its_text(&self) -> bool {
        self.lines >= FEWEST_LINES_OF_A_BROKEN_TEXT
            && self.characters <= MOST_CHARACTERS_OF_A_BROKEN_LINE * self.lines
    }

    fn lines_value(&self) -> Value {
        Value::Lines {
            characters: self.characters,
            lines: self.lines,
        }
    }

    fn size_value(&self) -> Value {
        Value::Size {
            width: self.place.width,
            height: self.place.height,
        }
    }

    fn name(&self) -> Named {
        Named {
            tag: self.tag.clone(),
            text: self.text.clone(),
            heading: self.heading.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    New,
    Gone,
    Text,
    Style,
    Size,
    Overflow,
    Lines,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(untagged)]
pub enum Value {
    Text(String),
    Pixels(u32),
    Size { width: i64, height: i64 },
    Lines { characters: u32, lines: u32 },
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Told {
    pub kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Named {
    pub tag: String,
    pub text: String,
    pub heading: String,
}

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Sides<Side> {
    pub before: Side,
    pub after: Side,
}

#[derive(Clone, Debug)]
struct Reach {
    places: Sides<Option<Place>>,
    only_moves_what_it_holds: bool,
    moved: Vec<Place>,
}

impl Reach {
    fn meets(&self, part: &Place) -> bool {
        let of = |place: Option<Place>| {
            place.is_some_and(|place| {
                let moves = self.only_moves_what_it_holds
                    && part.lies_within(&place, i64::from(SIDE_OF_A_SQUARE))
                    && !self.moved.iter().any(|moved| moved.overlaps(part));
                part.overlaps(&place) && !moves
            })
        };
        of(self.places.before) || of(self.places.after)
    }
}

#[derive(Clone, Debug)]
pub struct Difference {
    pub told: Told,
    pub element: Named,
    pub places: Sides<Option<Place>>,
    pub elements: Sides<Option<usize>>,
    reaches: Vec<Reach>,
}

impl Difference {
    pub fn counts_for(&self, part: &Place) -> bool {
        self.reaches.iter().any(|reach| reach.meets(part))
    }
}

struct Tree {
    elements: Vec<Element>,
    children: Vec<Vec<usize>>,
}

impl Tree {
    fn of(elements: &[Element]) -> Self {
        let mut children = vec![Vec::new(); elements.len()];
        for (index, element) in elements.iter().enumerate() {
            if let Some(held) = element.parent.and_then(|parent| children.get_mut(parent)) {
                held.push(index);
            }
        }
        Self {
            elements: elements.to_vec(),
            children,
        }
    }

    fn children_of(&self, index: usize) -> Vec<(usize, Element)> {
        let held = self.children.get(index).into_iter().flatten();
        held.filter_map(|child| self.elements.get(*child).map(|one| (*child, one.clone())))
            .collect()
    }

    fn holds_others(&self, index: usize) -> bool {
        self.children
            .get(index)
            .is_some_and(|held| !held.is_empty())
    }

    fn shows_text(&self, index: usize) -> bool {
        self.elements.get(index).is_some_and(|element| {
            let is_empty = !self.holds_others(index);
            !element.own.is_empty() || (is_empty && !TAGS_WITHOUT_TEXT.contains(&&*element.tag))
        })
    }
}

type Numbered = (usize, Element);

struct Pair {
    before: Numbered,
    after: Numbered,
}

impl Pair {
    fn places(&self) -> Sides<Option<Place>> {
        Sides {
            before: Some(self.before.1.place),
            after: Some(self.after.1.place),
        }
    }

    fn reach(&self, moves: Option<bool>) -> Option<Reach> {
        moves.map(|only_moves_what_it_holds| Reach {
            places: self.places(),
            only_moves_what_it_holds,
            moved: Vec::new(),
        })
    }

    fn difference(&self, told: Told, moves: Option<bool>) -> Difference {
        Difference {
            told,
            element: self.after.1.name(),
            places: self.places(),
            elements: Sides {
                before: Some(self.before.0),
                after: Some(self.after.0),
            },
            reaches: self.reach(moves).into_iter().collect(),
        }
    }
}

struct TakenOver {
    told: Told,
    difference: usize,
}

struct Comparison {
    before: Tree,
    after: Tree,
    found: Vec<Difference>,
    differing: usize,
    taken_over: Vec<TakenOver>,
    moved: Vec<Place>,
    paired: Vec<(usize, usize)>,
}

impl Comparison {
    fn compare(&mut self, pair: &Pair) {
        self.paired.push((pair.before.0, pair.after.0));
        let differing = self.differing;
        let taken_over = self.taken_over.len();
        let of_the_pair = self.found.len();
        self.compare_the_styles(pair);
        let (of_the_text, first_move) = (self.found.len(), self.moved.len());
        self.compare_the_text(pair);
        for (before, after) in self.pairs_under(pair) {
            match (before, after) {
                (Some(before), Some(after)) => self.compare(&Pair { before, after }),
                (None, Some(after)) => {
                    self.tell(one_sided(Kind::New, &after));
                    self.tell_what_does_not_fit(after.0);
                }
                (Some(before), None) => self.tell(one_sided(Kind::Gone, &before)),
                (None, None) => {}
            }
        }
        self.taken_over.truncate(taken_over);
        self.note_what_was_moved(of_the_pair..of_the_text, first_move);
        self.note_a_move(pair);
        let (before, after) = (pair.before.1.size_value(), pair.after.1.size_value());
        if self.differing == differing && before != after {
            let moves = self.after.holds_others(pair.after.0);
            let told = told_of(Kind::Size, before, after);
            self.tell(pair.difference(told, Some(moves)));
        }
    }

    fn note_what_was_moved(&mut self, styles: Range<usize>, first: usize) {
        let moved = self.moved.get(first..).unwrap_or_default();
        for difference in self.found.get_mut(styles).unwrap_or_default() {
            for reach in &mut difference.reaches {
                reach.moved.extend(moved);
            }
        }
    }

    fn note_a_move(&mut self, pair: &Pair) {
        let (before, after) = (pair.before.1.place, pair.after.1.place);
        let shows_something =
            self.after.shows_text(pair.after.0) || !self.after.holds_others(pair.after.0);
        if before != after && shows_something {
            self.moved.extend([before, after]);
        }
    }

    fn compare_the_text(&mut self, pair: &Pair) {
        let (before, after) = (&pair.before.1, &pair.after.1);
        if before.own != after.own {
            let of = |element: &Element| Value::Text(element.own.clone());
            let told = told_of(Kind::Text, of(before), of(after));
            self.tell(pair.difference(told, Some(false)));
        }
        if before.overflow != after.overflow {
            let of = |element: &Element| Value::Pixels(element.overflow);
            let told = told_of(Kind::Overflow, of(before), of(after));
            let moves = self.after.holds_others(pair.after.0);
            self.tell(pair.difference(told, Some(moves)));
        }
        if after.breaks_its_text() && !before.breaks_its_text() {
            let told = told_of(Kind::Lines, before.lines_value(), after.lines_value());
            self.tell(pair.difference(told, Some(false)));
        }
    }

    fn compare_the_styles(&mut self, pair: &Pair) {
        let values = pair.before.1.styles.iter().zip(&pair.after.1.styles);
        for ((name, group), (before, after)) in STYLES.iter().zip(values) {
            if before == after {
                continue;
            }
            let told = Told {
                kind: Kind::Style,
                style: Some((*name).to_string()),
                before: Some(Value::Text(before.clone())),
                after: Some(Value::Text(after.clone())),
            };
            let moves = match group {
                Group::Paint => Some(false),
                Group::Type => self.after.shows_text(pair.after.0).then_some(false),
                Group::Layout => Some(self.after.holds_others(pair.after.0)),
            };
            let above = self.taken_over.iter().find(|above| above.told == told);
            if let Some(difference) = above.map(|above| above.difference) {
                self.differing += 1;
                if let Some(difference) = self.found.get_mut(difference) {
                    difference.reaches.extend(pair.reach(moves));
                }
                continue;
            }
            if *group == Group::Type || *name == "visibility" {
                self.taken_over.push(TakenOver {
                    told: told.clone(),
                    difference: self.found.len(),
                });
            }
            self.tell(pair.difference(told, moves));
        }
    }

    fn tell(&mut self, difference: Difference) {
        self.differing += 1;
        self.found.push(difference);
    }

    fn pairs_under(&self, pair: &Pair) -> Vec<(Option<Numbered>, Option<Numbered>)> {
        let mut left = self.before.children_of(pair.before.0);
        let mut taken = |is_the_one: &dyn Fn(&Element) -> bool| {
            let place = left.iter().position(|(_, element)| is_the_one(element));
            place.map(|place| left.remove(place))
        };
        let after = self.after.children_of(pair.after.0);
        let with_the_same_text = after
            .iter()
            .map(|(_, one)| taken(&|other| other.tag == one.tag && other.text == one.text))
            .collect::<Vec<_>>();
        let mut pairs = Vec::new();
        for (before, after) in with_the_same_text.into_iter().zip(after) {
            let before = before.or_else(|| taken(&|other| other.tag == after.1.tag));
            pairs.push((before, Some(after)));
        }
        pairs.extend(left.into_iter().map(|gone| (Some(gone), None)));
        pairs
    }

    fn tell_what_does_not_fit(&mut self, index: usize) {
        let Some(element) = self.after.elements.get(index).cloned() else {
            return;
        };
        let (overflows, breaks) = (element.overflow > 0, element.breaks_its_text());
        let numbered = (index, element);
        if overflows {
            self.tell(one_sided(Kind::Overflow, &numbered));
        }
        if breaks {
            self.tell(one_sided(Kind::Lines, &numbered));
        }
        for (child, _) in self.after.children_of(index) {
            self.tell_what_does_not_fit(child);
        }
    }
}

fn one_sided(kind: Kind, (index, element): &Numbered) -> Difference {
    let (before, after) = match kind {
        Kind::Overflow => (
            Some(Value::Pixels(0)),
            Some(Value::Pixels(element.overflow)),
        ),
        Kind::Lines => (None, Some(element.lines_value())),
        Kind::New => (None, Some(Value::Text(element.text.clone()))),
        Kind::Gone => (Some(Value::Text(element.text.clone())), None),
        Kind::Text | Kind::Style | Kind::Size => (None, None),
    };
    let (mut places, mut elements) = (Sides::default(), Sides::default());
    if kind == Kind::Gone {
        (places.before, elements.before) = (Some(element.place), Some(*index));
    } else {
        (places.after, elements.after) = (Some(element.place), Some(*index));
    }
    Difference {
        told: Told {
            kind,
            style: None,
            before,
            after,
        },
        element: element.name(),
        places,
        elements,
        reaches: vec![Reach {
            places,
            only_moves_what_it_holds: false,
            moved: Vec::new(),
        }],
    }
}

fn told_of(kind: Kind, before: Value, after: Value) -> Told {
    Told {
        kind,
        style: None,
        before: Some(before),
        after: Some(after),
    }
}

fn compared(before: &[Element], after: &[Element]) -> Comparison {
    let mut comparison = Comparison {
        before: Tree::of(before),
        after: Tree::of(after),
        found: Vec::new(),
        differing: 0,
        taken_over: Vec::new(),
        moved: Vec::new(),
        paired: Vec::new(),
    };
    if let (Some(before), Some(after)) = (before.first(), after.first()) {
        comparison.compare(&Pair {
            before: (0, before.clone()),
            after: (0, after.clone()),
        });
    }
    comparison
}

pub fn differences_between(before: &[Element], after: &[Element]) -> Vec<Difference> {
    compared(before, after).found
}

pub fn pairs_between(before: &[Element], after: &[Element]) -> Vec<(usize, usize)> {
    compared(before, after).paired
}

pub fn what_does_not_fit_in(elements: &[Element]) -> Vec<Difference> {
    let mut comparison = Comparison {
        before: Tree::of(&[]),
        after: Tree::of(elements),
        found: Vec::new(),
        differing: 0,
        taken_over: Vec::new(),
        moved: Vec::new(),
        paired: Vec::new(),
    };
    comparison.tell_what_does_not_fit(0);
    comparison.found
}

#[cfg(test)]
mod tests {
    use super::{
        Difference, Element, Kind, Place, STYLES, Value, differences_between, pairs_between,
        what_does_not_fit_in,
    };

    fn at((top, left): (i64, i64), (width, height): (i64, i64)) -> Place {
        Place {
            top,
            left,
            width,
            height,
        }
    }

    fn element(parent: Option<usize>, tag: &str, own: &str) -> Element {
        Element {
            parent,
            tag: tag.to_string(),
            heading: String::new(),
            text: own.to_string(),
            own: own.to_string(),
            place: at((0, 0), (100, 100)),
            overflow: 0,
            characters: 0,
            lines: 0,
            styles: vec![String::from("0"); STYLES.len()],
        }
    }

    fn styled(mut element: Element, name: &str, value: &str) -> Element {
        let place = STYLES.iter().position(|(style, _)| *style == name).unwrap();
        element.styles[place] = value.to_string();
        element
    }

    fn placed(mut element: Element, place: Place) -> Element {
        element.place = place;
        element
    }

    fn told(differences: &[Difference]) -> Vec<(Kind, String, String)> {
        differences
            .iter()
            .map(|one| {
                let style = one.told.style.clone().unwrap_or_default();
                (one.told.kind, one.element.tag.clone(), style)
            })
            .collect()
    }

    fn seen(kind: Kind, tag: &str, style: &str) -> (Kind, String, String) {
        (kind, tag.to_string(), style.to_string())
    }

    fn text(value: &str) -> Value {
        Value::Text(value.to_string())
    }

    #[test]
    fn the_elements_are_paired_as_their_differences_are_found() {
        let before = [
            element(None, "body", ""),
            element(Some(0), "a", "One"),
            element(Some(0), "a", "Two"),
        ];
        let after = [
            element(None, "body", ""),
            element(Some(0), "a", "Two"),
            element(Some(0), "a", "One"),
            element(Some(0), "button", "New"),
        ];
        assert_eq!(pairs_between(&before, &after), [(0, 0), (2, 1), (1, 2)]);
    }

    #[test]
    fn a_text_a_new_element_and_one_that_is_gone_are_told_and_nothing_beside_them() {
        let before = [
            element(None, "body", ""),
            element(Some(0), "p", "one"),
            element(Some(0), "p", "stays"),
            element(Some(0), "hr", ""),
        ];
        let after = [
            element(None, "body", ""),
            element(Some(0), "p", "other"),
            element(Some(0), "p", "stays"),
            element(Some(0), "button", "press"),
        ];
        let found = differences_between(&before, &after);
        assert_eq!(
            told(&found),
            [
                seen(Kind::Text, "p", ""),
                seen(Kind::New, "button", ""),
                seen(Kind::Gone, "hr", "")
            ]
        );
        assert_eq!(
            (found[0].told.before.clone(), found[0].told.after.clone()),
            (Some(text("one")), Some(text("other")))
        );
        assert_eq!(
            (found[0].elements.before, found[0].elements.after),
            (Some(1), Some(1))
        );
        assert_eq!(
            (found[1].places.before, found[1].elements.after),
            (None, Some(3))
        );
        assert_eq!(
            (found[2].places.after, found[2].elements.before),
            (None, Some(3))
        );
    }

    #[test]
    fn elements_with_the_same_text_are_paired_before_those_with_the_same_tag() {
        let before = [
            element(None, "ul", ""),
            element(Some(0), "li", "a"),
            element(Some(0), "li", "b"),
        ];
        let after = [element(None, "ul", ""), element(Some(0), "li", "b")];
        let found = differences_between(&before, &after);
        assert_eq!(told(&found), [seen(Kind::Gone, "li", "")]);
        assert_eq!(found[0].element.text, "a");
    }

    #[test]
    fn a_style_that_is_taken_over_is_told_of_the_element_above_and_counts_where_it_is_taken_over() {
        let line = |color: &str, top| {
            styled(
                placed(element(Some(0), "p", "line"), at((top, 0), (50, 10))),
                "color",
                color,
            )
        };
        let section = |color: &str| {
            styled(
                placed(element(None, "section", ""), at((0, 0), (100, 400))),
                "color",
                color,
            )
        };
        let found = differences_between(
            &[section("red"), line("red", 0), line("red", 50)],
            &[section("blue"), line("blue", 0), line("blue", 50)],
        );
        assert_eq!(told(&found), [seen(Kind::Style, "section", "color")]);
        assert!(found[0].counts_for(&at((50, 0), (24, 24))));
        assert!(!found[0].counts_for(&at((200, 0), (24, 24))));
    }

    #[test]
    fn a_style_that_is_no_taken_over_one_is_told_of_each_element() {
        let with = |value: &str| {
            [
                styled(element(None, "div", ""), "background-color", value),
                styled(element(Some(0), "p", "text"), "background-color", value),
            ]
        };
        let found = differences_between(&with("red"), &with("blue"));
        assert_eq!(told(&found).len(), 2);
        let with = |value: &str| {
            [
                styled(element(None, "div", ""), "visibility", value),
                styled(element(Some(0), "p", "text"), "visibility", value),
            ]
        };
        assert_eq!(
            told(&differences_between(&with("hidden"), &with("visible"))).len(),
            1
        );
    }

    #[test]
    fn what_one_element_took_over_does_not_hide_the_same_change_beside_it() {
        let side = |color: &str| {
            [
                element(None, "body", ""),
                styled(element(Some(0), "p", "one"), "color", color),
                styled(element(Some(0), "p", "two"), "color", color),
            ]
        };
        assert_eq!(
            told(&differences_between(&side("red"), &side("blue"))).len(),
            2
        );
    }

    #[test]
    fn a_size_is_told_only_where_no_other_difference_stands() {
        let side = |gap: &str, width: i64| {
            [
                styled(
                    placed(element(None, "div", ""), at((0, 0), (width, 10))),
                    "row-gap",
                    gap,
                ),
                placed(element(Some(0), "img", ""), at((0, 0), (width, 10))),
            ]
        };
        let found = differences_between(&side("8px", 10), &side("8px", 30));
        assert_eq!(told(&found), [seen(Kind::Size, "img", "")]);
        assert_eq!(
            found[0].told.after,
            Some(Value::Size {
                width: 30,
                height: 10
            })
        );
        let found = differences_between(&side("8px", 10), &side("12px", 10));
        assert_eq!(told(&found), [seen(Kind::Style, "div", "row-gap")]);
        let mut grown = side("12px", 10);
        grown[0].place.height = 20;
        assert_eq!(
            told(&differences_between(&side("8px", 10), &grown)).len(),
            1
        );
    }

    #[test]
    fn a_text_is_broken_from_three_lines_with_two_characters_each() {
        let shown = |characters, lines| {
            let mut element = element(None, "p", "text");
            (element.characters, element.lines) = (characters, lines);
            [element]
        };
        for (characters, lines, is_told) in
            [(6, 3, true), (7, 3, false), (4, 2, false), (5, 5, true)]
        {
            let found = differences_between(&shown(characters, 1), &shown(characters, lines));
            assert_eq!(found.len(), usize::from(is_told), "{characters} in {lines}");
            let found = what_does_not_fit_in(&shown(characters, lines));
            assert_eq!(found.len(), usize::from(is_told), "{characters} in {lines}");
        }
        assert!(differences_between(&shown(6, 3), &shown(6, 4)).is_empty());
    }

    #[test]
    fn an_overflow_is_told_when_it_is_another_one_than_before() {
        let shown = |overflow| {
            let mut element = element(None, "p", "text");
            element.overflow = overflow;
            [element]
        };
        let found = differences_between(&shown(12), &shown(0));
        assert_eq!(found[0].told.before, Some(Value::Pixels(12)));
        assert_eq!(found[0].told.after, Some(Value::Pixels(0)));
        assert!(differences_between(&shown(41), &shown(41)).is_empty());
        assert!(what_does_not_fit_in(&shown(0)).is_empty());
        let found = what_does_not_fit_in(&shown(1));
        assert_eq!(found[0].told.before, Some(Value::Pixels(0)));
        assert_eq!(found[0].told.after, Some(Value::Pixels(1)));
    }

    #[test]
    fn what_does_not_fit_in_a_new_element_is_told_of_the_element_in_it() {
        let mut inner = element(Some(1), "span", "text");
        inner.overflow = 41;
        let after = [
            element(None, "body", ""),
            element(Some(0), "div", ""),
            inner,
        ];
        let found = differences_between(&[element(None, "body", "")], &after);
        assert_eq!(
            told(&found),
            [seen(Kind::New, "div", ""), seen(Kind::Overflow, "span", "")]
        );
    }

    #[test]
    fn a_layout_a_size_and_an_overflow_do_not_count_for_a_part_inside_what_they_hold() {
        let held = || placed(element(Some(0), "p", "held"), at((110, 110), (10, 10)));
        let outer = || placed(element(None, "div", ""), at((100, 100), (200, 200)));
        let inside = at((120, 120), (24, 24));
        let reaching = |pixels: i64| at((276, 120), (24, 24 + pixels));
        let mut overflowing = outer();
        overflowing.overflow = 41;
        for (before, after) in [
            (outer(), styled(outer(), "padding", "4px")),
            (outer(), overflowing),
            (placed(outer(), at((100, 100), (190, 200))), outer()),
        ] {
            let found = differences_between(&[before.clone(), held()], &[after.clone(), held()]);
            assert_eq!(found.len(), 1);
            assert!(!found[0].counts_for(&inside));
            assert!(!found[0].counts_for(&reaching(24)));
            assert!(found[0].counts_for(&reaching(25)));
            let found = differences_between(&[before], &[after]);
            assert!(found[0].counts_for(&inside));
        }
    }

    #[test]
    fn a_layout_counts_in_what_it_holds_where_it_moved_something_that_is_seen() {
        let section = |padding: &str| {
            let place = at((100, 100), (300, 300));
            styled(placed(element(None, "div", ""), place), "padding", padding)
        };
        let line = |text: &str, top| placed(element(Some(0), "p", text), at((top, 100), (100, 10)));
        let of = |padding: &str, top| [section(padding), line("a", top), line("b", 350)];
        let found = differences_between(&of("0px", 110), &of("60px", 170));
        assert_eq!(told(&found), [seen(Kind::Style, "div", "padding")]);
        let counts = |top| found[0].counts_for(&at((top, 100), (24, 24)));
        assert!(counts(100) && counts(170) && !counts(250) && !counts(350));
        let of = |padding: &str, top| {
            let mut empty = line("", top);
            empty.tag = "div".to_string();
            let held = placed(element(Some(1), "p", "c"), at((350, 100), (100, 10)));
            [section(padding), empty, held]
        };
        let found = differences_between(&of("0px", 110), &of("60px", 170));
        assert!(!found[0].counts_for(&at((110, 100), (24, 24))));
        let of = |padding: &str, top| {
            let mut picture = line("", top);
            picture.tag = "img".to_string();
            [section(padding), picture]
        };
        let found = differences_between(&of("0px", 110), &of("60px", 170));
        assert!(found[0].counts_for(&at((110, 100), (24, 24))));
    }

    #[test]
    fn the_styles_that_are_read_are_named_for_the_page() {
        let names = super::names_of_the_styles();
        assert!(names.len() > 10 && names.iter().any(|name| name == "row-gap"));
    }

    #[test]
    fn a_color_of_text_counts_only_for_an_element_that_shows_one_and_a_background_for_each() {
        let part = at((0, 0), (24, 24));
        let with_a_picture = |style: &str, value: &str| {
            [
                styled(element(None, "div", ""), style, value),
                element(Some(0), "img", ""),
            ]
        };
        for (style, counts) in [
            ("color", false),
            ("font-size", false),
            ("background-color", true),
        ] {
            let found =
                differences_between(&with_a_picture(style, "a"), &with_a_picture(style, "b"));
            assert_eq!(
                (found.len(), found[0].counts_for(&part)),
                (1, counts),
                "{style}"
            );
        }
        for (tag, counts) in [("p", true), ("img", false), ("canvas", false)] {
            let side = |value: &str| [styled(element(None, tag, ""), "color", value)];
            let found = differences_between(&side("a"), &side("b"));
            assert_eq!(found[0].counts_for(&part), counts, "{tag}");
        }
    }

    #[test]
    fn a_difference_counts_where_the_element_stood_and_where_it_stands() {
        let side = |own: &str, top| [placed(element(None, "p", own), at((top, 0), (10, 10)))];
        let found = differences_between(&side("a", 0), &side("b", 100));
        assert!(found[0].counts_for(&at((0, 0), (24, 24))));
        assert!(found[0].counts_for(&at((96, 0), (24, 24))));
        assert!(!found[0].counts_for(&at((48, 0), (24, 24))));
    }

    #[test]
    fn pages_without_an_element_have_no_difference() {
        assert!(differences_between(&[], &[element(None, "body", "")]).is_empty());
    }
}
