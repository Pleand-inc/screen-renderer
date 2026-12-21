pub mod compared;

use std::any::Any;
use std::collections::BTreeSet;
use std::thread::{self, ScopedJoinHandle};

use serde::{Deserialize, Serialize};

use crate::elements::names_of_the_styles;
use crate::page::{self, Camera, Facts, Hovered, Page, Taken};
use crate::place::Place;
use crate::points::{self, Picture, Size, look_of, what_differs_in};
use crate::request::Look;
use crate::screen::{self, Build, Builds, Fault, Job, Reason as Unfitting, Studio, Unfit};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Pressable {
    pub tag: String,
    pub text: String,
    pub place: Place,
    #[serde(skip_serializing)]
    pub styles: Vec<String>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Kind {
    tag: String,
    styles: Vec<String>,
    width: i64,
    height: i64,
}

impl Pressable {
    pub fn kind(&self) -> Kind {
        Kind {
            tag: self.tag.clone(),
            styles: self.styles.clone(),
            width: self.place.width,
            height: self.place.height,
        }
    }
}

const PAINTED_UNDER_THE_POINTER: [&str; 8] = [
    "outline",
    "text-decoration",
    "text-shadow",
    "fill",
    "stroke",
    "filter",
    "backdrop-filter",
    "clip-path",
];

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Middle {
    pub is_covered: bool,
}

#[derive(Debug, Deserialize, Eq, PartialEq)]
pub struct Change {
    tag: String,
    part: String,
    values: Vec<(String, Option<String>, Option<String>)>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Reason {
    #[serde(rename = "covered")]
    Covered,
    #[serde(rename = "page changed")]
    PageChanged,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Value {
    pub style: String,
    pub rest: String,
    pub hover: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Points {
    pub place: Place,
    pub look: String,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Answer {
    kind: Kind,
    points: Option<Points>,
}

pub struct Rest {
    pub taken: Taken,
    pub picture: Picture,
    pub pressable: Vec<Pressable>,
}

pub struct Unread {
    pub pressable: usize,
    pub taken: Taken,
    pub values: Vec<Value>,
}

pub struct Under {
    pub pressable: usize,
    pub taken: Taken,
    pub other_than_at_rest: Option<Picture>,
    pub values: Vec<Value>,
    pub points: Option<Points>,
}

pub struct Hovering {
    pub unders: Vec<Under>,
    pub not_hovered: Vec<(usize, Reason)>,
    pub left_changed: bool,
}

pub struct Held {
    pub page: Page,
    pub opened_in: usize,
    pub left_changed: bool,
}

#[derive(Debug)]
pub enum Failure {
    Page(page::Failure),
    Picture(points::Failure),
    Stopped(Box<dyn Any + Send>),
}

impl From<Failure> for screen::Failure {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::Page(cause) => Self::Page(cause),
            Failure::Picture(cause) => Self::Picture(cause),
            Failure::Stopped(cause) => Self::Stopped(cause),
        }
    }
}

#[derive(Clone)]
pub struct Hover {
    pub element: Pressable,
    pub values: Vec<Value>,
    pub points: Option<Points>,
    pub pictures: Kept,
}

impl Hover {
    pub fn answer(&self) -> Answer {
        let element = self.element.place;
        let from_the_corner = |points: &Points| Points {
            place: Place {
                top: points.place.top - element.top,
                left: points.place.left - element.left,
                ..points.place
            },
            look: points.look.clone(),
        };
        Answer {
            kind: self.element.kind(),
            points: self.points.as_ref().map(from_the_corner),
        }
    }
}

#[derive(Clone)]
pub struct Kept {
    pub rest: String,
    pub hover: String,
}

#[derive(Clone)]
pub struct NotHovered {
    pub element: Pressable,
    pub reason: Reason,
    pub build: Option<Builds>,
}

#[derive(Clone)]
pub struct Drawn {
    pub hovers: Vec<Hover>,
    pub not_hovered: Vec<NotHovered>,
}

#[derive(Clone)]
pub enum OfALook {
    WithoutAPointer,
    Unfit(Unfit),
    Drawn(Drawn),
}

#[derive(Clone)]
pub struct HoversOfAScreen {
    pub number: usize,
    pub facts: Option<Facts>,
    pub looks: Vec<OfALook>,
}

impl HoversOfAScreen {
    pub fn name_the_build(&mut self, build: Builds) {
        for look in &mut self.looks {
            if let OfALook::Drawn(drawn) = look {
                for one in &mut drawn.not_hovered {
                    one.build = Some(build);
                }
            }
        }
    }

    pub fn unfit(job: &Job, (looks, unfit): (&[Look], Unfit)) -> Self {
        let of = |look: &Look| {
            if look.touch {
                OfALook::WithoutAPointer
            } else {
                OfALook::Unfit(unfit)
            }
        };
        Self {
            number: job.number,
            facts: None,
            looks: looks.iter().map(of).collect(),
        }
    }
}

pub fn firsts_of_each_kind(pressable: &[Pressable]) -> Vec<usize> {
    let mut kinds = BTreeSet::new();
    let numbered = pressable.iter().enumerate();
    let firsts = numbered.filter(|(_, one)| kinds.insert(one.kind()));
    firsts.map(|(number, _)| number).collect()
}

fn values_between(rest: &[String], hover: &[String]) -> Vec<Value> {
    let names = names_of_the_styles().into_iter();
    let differing = names.zip(rest.iter().zip(hover));
    let differing = differing.filter(|(_, (rest, hover))| rest != hover);
    differing
        .map(|(style, (rest, hover))| Value {
            style,
            rest: rest.clone(),
            hover: hover.clone(),
        })
        .collect()
}

fn points_between(rest: &Picture, under: &Picture) -> Option<Points> {
    if rest == under {
        return None;
    }
    let Size { width, height } = Size::around(rest, under);
    let whole = Place {
        top: 0,
        left: 0,
        width,
        height,
    };
    let place = what_differs_in(&whole, (rest, under));
    Some(Points {
        look: look_of(&place, rest, under),
        place,
    })
}

pub fn unfit_at_rest(rest: &Rest) -> Option<Unfitting> {
    if rest.taken.is_too_high {
        return Some(Unfitting::TooHigh);
    }
    rest.picture
        .shows_one_color()
        .then_some(Unfitting::OneColor)
}

fn read(taken: &Taken) -> Result<Picture, Failure> {
    Picture::read(&taken.bytes).map_err(Failure::Picture)
}

pub fn names_of_the_read_values() -> Vec<String> {
    let painted = PAINTED_UNDER_THE_POINTER.map(str::to_string);
    [names_of_the_styles(), painted.to_vec()].concat()
}

pub fn page_at_rest(
    camera: &mut Camera,
    (page, look): (&Page, &Look),
    too_high: bool,
) -> Result<Rest, Failure> {
    let taken = camera.picture(page, look).map_err(Failure::Page)?;
    let taken = Taken {
        is_too_high: taken.is_too_high || too_high,
        ..taken
    };
    let picture = read(&taken)?;
    rest_of_a_picture(camera, page, (taken, picture))
}

pub fn rest_of_a_picture(
    camera: &mut Camera,
    page: &Page,
    (taken, picture): (Taken, Picture),
) -> Result<Rest, Failure> {
    let pressable = camera.pressable(page).map_err(Failure::Page)?;
    let names = names_of_the_read_values();
    camera.hold_the_rest(page, &names).map_err(Failure::Page)?;
    Ok(Rest {
        taken,
        picture,
        pressable,
    })
}

pub fn left_changed(
    camera: &mut Camera,
    (page, hovered): (&Page, Hovered),
) -> Result<bool, Failure> {
    camera
        .end_the_hover(page, &hovered)
        .map_err(Failure::Page)?;
    camera.differs_from_the_rest(page).map_err(Failure::Page)
}

pub fn under_the_pointer(
    camera: &mut Camera,
    (page, look): (&Page, &Look),
    (rest, pressable): (&Rest, usize),
) -> Result<(Unread, bool), Failure> {
    let hovered = camera.hover(page, pressable).map_err(Failure::Page)?;
    let taken = camera.picture(page, look).map_err(Failure::Page)?;
    let styles = camera.styles_of(page, pressable).map_err(Failure::Page)?;
    let left_changed = left_changed(camera, (page, hovered))?;
    let at_rest = rest
        .pressable
        .get(pressable)
        .map(|one| one.styles.as_slice());
    let unread = Unread {
        pressable,
        values: values_between(at_rest.unwrap_or_default(), &styles),
        taken,
    };
    Ok((unread, left_changed))
}

impl Unread {
    pub fn read_against(self, rest: &Rest) -> Result<Under, Failure> {
        let Self {
            pressable,
            taken,
            values,
        } = self;
        let (other_than_at_rest, points) = if taken.bytes == rest.taken.bytes {
            (None, None)
        } else {
            let picture = read(&taken)?;
            let points = points_between(&rest.picture, &picture);
            (Some(picture), points)
        };
        Ok(Under {
            pressable,
            taken,
            other_than_at_rest,
            values,
            points,
        })
    }
}

pub fn joined(reading: ScopedJoinHandle<'_, Result<Under, Failure>>) -> Result<Under, Failure> {
    reading.join().map_err(Failure::Stopped)?
}

pub fn hover_one(
    camera: &mut Camera,
    shown: (&Page, &Look),
    (rest, pressable): (&Rest, usize),
) -> Result<Result<(Unread, bool), Reason>, Failure> {
    let middle = camera
        .middle_of(shown.0, pressable)
        .map_err(Failure::Page)?;
    if middle.is_covered {
        return Ok(Err(Reason::Covered));
    }
    under_the_pointer(camera, shown, (rest, pressable)).map(Ok)
}

pub fn hover_each(
    camera: &mut Camera,
    shown: (&Page, &Look),
    (rest, chosen): (&Rest, &[usize]),
) -> Result<Hovering, Failure> {
    thread::scope(|scope| {
        let mut readings = Vec::new();
        let mut not_hovered = Vec::new();
        let mut left_changed = false;
        for pressable in chosen.iter().copied() {
            if left_changed {
                not_hovered.push((pressable, Reason::PageChanged));
                continue;
            }
            match hover_one(camera, shown, (rest, pressable))? {
                Ok((unread, changed)) => {
                    left_changed = changed;
                    readings.push(scope.spawn(move || unread.read_against(rest)));
                }
                Err(reason) => not_hovered.push((pressable, reason)),
            }
        }
        let unders = readings.into_iter().map(joined);
        Ok(Hovering {
            unders: unders.collect::<Result<_, _>>()?,
            not_hovered,
            left_changed,
        })
    })
}

pub fn name_of_a_picture_at_rest((number, look): (usize, usize), build: Build) -> String {
    format!("{}-{}-rest-{}.png", number + 1, look + 1, build.name())
}

pub fn name_of_a_picture_under_the_pointer(
    (number, look): (usize, usize),
    (pressable, build): (usize, Build),
) -> String {
    format!(
        "{}-{}-hover-{}-{}.png",
        number + 1,
        look + 1,
        pressable + 1,
        build.name()
    )
}

impl Studio {
    pub fn hovers_alone(&mut self, job: &Job, build: Build) -> Result<HoversOfAScreen, Fault> {
        let looks = self.looks.clone();
        let Some(first) = looks.iter().position(|look| !look.touch) else {
            return Ok(HoversOfAScreen {
                number: job.number,
                facts: None,
                looks: looks.iter().map(|_| OfALook::WithoutAPointer).collect(),
            });
        };
        let held = match self.opened_for((job, first), build)? {
            Ok(held) => held,
            Err(reason) => {
                let unfit = Unfit {
                    build: Builds::of(build),
                    reason,
                };
                return Ok(HoversOfAScreen::unfit(job, (&looks, unfit)));
            }
        };
        let visit = self.visit(job, build);
        let facts = self.camera.facts(&held.page, &visit);
        let mut drawn = HoversOfAScreen {
            number: job.number,
            facts: Some(facts.map_err(build.page_fault())?),
            looks: Vec::new(),
        };
        let mut held = Some(held);
        for (number, look) in looks.iter().enumerate() {
            if look.touch {
                drawn.looks.push(OfALook::WithoutAPointer);
                continue;
            }
            let kept = match self.held_in((job, number), (held.take(), build))? {
                Ok(kept) => kept,
                Err(reason) => {
                    drawn.looks.push(OfALook::Unfit(Unfit {
                        build: Builds::of(build),
                        reason,
                    }));
                    continue;
                }
            };
            let of = (job.number, number);
            let (of_the_look, left_changed) = self.drawn_in((of, look), (&kept.page, build))?;
            drawn.looks.push(of_the_look);
            held = Some(Held {
                left_changed,
                ..kept
            });
        }
        self.let_go(held, build)?;
        Ok(drawn)
    }

    pub fn opened_for(
        &mut self,
        (job, look): (&Job, usize),
        build: Build,
    ) -> Result<Result<Held, Unfitting>, Fault> {
        let opened = self.open((job, look), build)?;
        Ok(opened.map(|page| Held {
            page,
            opened_in: look,
            left_changed: false,
        }))
    }

    pub fn held_in(
        &mut self,
        (job, look): (&Job, usize),
        (held, build): (Option<Held>, Build),
    ) -> Result<Result<Held, Unfitting>, Fault> {
        let held = match held {
            Some(held) if !held.left_changed => held,
            Some(held) => {
                self.close(held.page, build)?;
                return self.opened_for((job, look), build);
            }
            None => return self.opened_for((job, look), build),
        };
        let height = self.height_in(look);
        if held.opened_in != look
            && let Some(dressed) = self.looks.get(look)
        {
            let dressing = self.camera.dress(&held.page, (dressed, height));
            dressing.map_err(build.page_fault())?;
        }
        Ok(Ok(held))
    }

    pub fn let_go(&mut self, held: Option<Held>, build: Build) -> Result<(), Fault> {
        match held {
            Some(held) => self.close(held.page, build),
            None => Ok(()),
        }
    }

    fn drawn_in(
        &mut self,
        (of, look): ((usize, usize), &Look),
        (page, build): (&Page, Build),
    ) -> Result<(OfALook, bool), Fault> {
        let fault = |failure: Failure| Fault {
            build,
            failure: failure.into(),
        };
        let too_high = self.rested(&[(build, page)], of.1)?;
        let too_high = too_high.first().copied().unwrap_or_default();
        let rest = page_at_rest(&mut self.camera, (page, look), too_high).map_err(fault)?;
        if let Some(reason) = unfit_at_rest(&rest) {
            let unfit = Unfit {
                build: Builds::of(build),
                reason,
            };
            return Ok((OfALook::Unfit(unfit), false));
        }
        let at_rest = name_of_a_picture_at_rest(of, build);
        self.keep(&at_rest, &rest.taken.bytes)
            .map_err(|failure| Fault { build, failure })?;
        let chosen = firsts_of_each_kind(&rest.pressable);
        let hovering = hover_each(&mut self.camera, (page, look), (&rest, &chosen));
        let hovering = hovering.map_err(fault)?;
        let mut drawn = Drawn {
            hovers: Vec::new(),
            not_hovered: Vec::new(),
        };
        for under in hovering.unders {
            let kept = self.kept((of, build), (&rest.pressable, &at_rest, under));
            drawn.hovers.extend(kept?);
        }
        for (pressable, reason) in hovering.not_hovered {
            let element = rest.pressable.get(pressable).cloned();
            let named = element.map(|element| NotHovered {
                element,
                reason,
                build: None,
            });
            drawn.not_hovered.extend(named);
        }
        Ok((OfALook::Drawn(drawn), hovering.left_changed))
    }

    pub fn kept(
        &self,
        (of, build): ((usize, usize), Build),
        (pressable, at_rest, under): (&[Pressable], &str, Under),
    ) -> Result<Option<Hover>, Fault> {
        let name = name_of_a_picture_under_the_pointer(of, (under.pressable, build));
        self.keep(&name, &under.taken.bytes)
            .map_err(|failure| Fault { build, failure })?;
        let element = pressable.get(under.pressable).cloned();
        Ok(element.map(|element| Hover {
            element,
            values: under.values,
            points: under.points,
            pictures: Kept {
                rest: at_rest.to_string(),
                hover: name,
            },
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::{Pressable, Value, firsts_of_each_kind, values_between};
    use crate::elements::names_of_the_styles;
    use crate::place::Place;

    fn pressable(tag: &str, (width, color): (i64, &str)) -> Pressable {
        let mut styles = vec![String::new(); names_of_the_styles().len()];
        if let Some(first) = styles.first_mut() {
            *first = color.to_string();
        }
        Pressable {
            tag: tag.to_string(),
            text: String::new(),
            place: Place {
                top: 0,
                left: 0,
                width,
                height: 20,
            },
            styles,
        }
    }

    #[test]
    fn the_first_of_each_kind_is_chosen_in_the_order_of_the_page() {
        let all = [
            pressable("a", (100, "red")),
            pressable("button", (100, "red")),
            pressable("a", (100, "red")),
            pressable("a", (120, "red")),
            pressable("a", (100, "blue")),
            pressable("button", (100, "red")),
        ];
        assert_eq!(firsts_of_each_kind(&all), [0, 1, 3, 4]);
    }

    #[test]
    fn only_the_styles_that_differ_are_values() {
        let rest = pressable("a", (100, "red")).styles;
        let hover = pressable("a", (100, "blue")).styles;
        let told = Value {
            style: "background-color".to_string(),
            rest: "red".to_string(),
            hover: "blue".to_string(),
        };
        assert_eq!(values_between(&rest, &hover), [told]);
        assert_eq!(values_between(&rest, &rest), Vec::<Value>::new());
    }
}
