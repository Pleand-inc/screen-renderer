use std::collections::{BTreeMap, BTreeSet};

use crate::hover::{self, Drawn, HoversOfAScreen, OfALook, Reason};
use crate::materials::VERSION_OF_THE_FILE;
use crate::materials::facts::{
    CutsOfAHover, Files, Hover, MaterialsOfOneBuild, NotDrawn, NotHovered, PageOfOneBuild, Shown,
    States,
};
use crate::materials::files::{CUTS, PICTURES};
use crate::materials::path_of;
use crate::materials::time::written_out;
use crate::place::Place;
use crate::request::Request;
use crate::screen::Builds;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Spot {
    pub screen: usize,
    pub look: usize,
    pub hover: usize,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Alike {
    look: usize,
    reason: Reason,
    build: Option<Builds>,
    tag: String,
    text: String,
    width: i64,
    height: i64,
}

impl Alike {
    fn of(look: usize, one: &hover::NotHovered) -> Self {
        let element = &one.element;
        Self {
            look,
            reason: one.reason,
            build: one.build,
            tag: element.tag.clone(),
            text: element.text.clone(),
            width: element.place.width,
            height: element.place.height,
        }
    }
}

fn groups_of<Key: Ord, One>(all: impl IntoIterator<Item = (Key, One)>) -> Vec<Vec<One>> {
    let mut known = BTreeMap::<Key, usize>::new();
    let mut groups = Vec::<Vec<One>>::new();
    for (key, one) in all {
        let number = *known.entry(key).or_insert(groups.len());
        if number == groups.len() {
            groups.push(Vec::new());
        }
        if let Some(group) = groups.get_mut(number) {
            group.push(one);
        }
    }
    groups
}

fn screens_of<One>(group: &[One], screen: impl Fn(&One) -> usize) -> BTreeSet<usize> {
    group.iter().map(screen).collect()
}

fn around(hover: &hover::Hover) -> Place {
    let element = hover.element.place;
    let points = hover.points.as_ref();
    points.map_or(element, |points| element.joined(&points.place))
}

fn named(number: usize, folder: &str) -> States {
    let name = |state: &str| format!("{folder}/hover-{number}-{state}.png");
    States {
        rest: name("rest"),
        hover: name("hover"),
    }
}

pub fn cuts_of(number: usize, hover: &hover::Hover) -> CutsOfAHover {
    let States { rest, hover: under } = named(number, CUTS);
    CutsOfAHover {
        rest,
        hover: under,
        place: hover.element.place,
        holds_the_part: true,
    }
}

pub fn pictures_of(number: usize) -> States {
    named(number, PICTURES)
}

pub fn drawn_of(hover: &hover::Hover) -> States {
    States {
        rest: format!("{PICTURES}/{}", hover.pictures.rest),
        hover: format!("{PICTURES}/{}", hover.pictures.hover),
    }
}

pub struct RunOfOneBuild {
    pub request: Request,
    pub drawn: Vec<HoversOfAScreen>,
    pub begun_at: u64,
}

pub struct CountsOfOneBuild {
    pub drawn: usize,
    pub not_compared: usize,
}

impl RunOfOneBuild {
    fn shown(&self, screen: usize) -> Shown {
        let screen = self.request.screens.get(screen);
        Shown {
            address: screen.map_or_default(|one| one.address.clone()),
            scene: screen.map_or_default(|one| one.scene.clone()),
        }
    }

    fn name_of_the_look(&self, look: usize) -> String {
        let look = self.request.looks.get(look);
        look.map_or_default(|look| look.name.clone())
    }

    fn drawn_at(&self, screen: usize) -> Option<&HoversOfAScreen> {
        let place = self.drawn.partition_point(|drawn| drawn.number < screen);
        self.drawn.get(place).filter(|drawn| drawn.number == screen)
    }

    fn all_looks(&self) -> impl Iterator<Item = ((usize, usize), &OfALook)> {
        self.drawn.iter().flat_map(|drawn| {
            let looks = drawn.looks.iter().enumerate();
            looks.map(move |(look, of)| ((drawn.number, look), of))
        })
    }

    fn all_drawn(&self) -> impl Iterator<Item = ((usize, usize), &Drawn)> {
        self.all_looks().filter_map(|(taken, of)| match of {
            OfALook::Drawn(drawn) => Some((taken, drawn)),
            OfALook::WithoutAPointer | OfALook::Unfit(_) => None,
        })
    }

    fn hover_at(&self, spot: Spot) -> Option<&hover::Hover> {
        let drawn = self.drawn_at(spot.screen)?;
        match drawn.looks.get(spot.look)? {
            OfALook::Drawn(drawn) => drawn.hovers.get(spot.hover),
            OfALook::WithoutAPointer | OfALook::Unfit(_) => None,
        }
    }

    fn pages_of(&self, screens: &BTreeSet<usize>) -> Vec<PageOfOneBuild> {
        let mut pages = Vec::<PageOfOneBuild>::new();
        for screen in screens.iter().copied() {
            let Shown { address, scene } = self.shown(screen);
            let path = path_of(&address).to_string();
            if let Some(page) = pages.iter_mut().find(|page| page.path == path) {
                page.screens += 1;
                if !page.scenes.contains(&scene) {
                    page.scenes.push(scene);
                }
                continue;
            }
            let facts = self.drawn_at(screen).and_then(|drawn| drawn.facts.as_ref());
            pages.push(PageOfOneBuild {
                path,
                address,
                title: facts.map_or_default(|facts| facts.title.clone()),
                scenes: vec![scene],
                screens: 1,
            });
        }
        pages
    }

    pub fn hovers(&self) -> Vec<Hover> {
        let all = self.all_drawn().flat_map(|((screen, look), drawn)| {
            let hovers = drawn.hovers.iter().enumerate();
            hovers.map(move |(hover, one)| {
                let spot = Spot {
                    screen,
                    look,
                    hover,
                };
                ((look, one.answer()), spot)
            })
        });
        let groups = groups_of(all);
        let told = (1..).zip(&groups).filter_map(|(number, group)| {
            let first = group.first().copied()?;
            let hover = self.hover_at(first)?;
            let screens = screens_of(group, |spot| spot.screen);
            Some(Hover {
                number,
                look: self.name_of_the_look(first.look),
                screens: screens.len(),
                pages: self.pages_of(&screens),
                shown: self.shown(first.screen),
                element: hover.element.clone(),
                cuts: cuts_of(number, hover),
                pictures: pictures_of(number),
                values: hover.values.clone(),
                changes_points: hover.points.is_some(),
                drawn: drawn_of(hover),
                part: around(hover),
            })
        });
        told.collect()
    }

    pub fn not_hovered<Of>(
        &self,
        pages_of: impl Fn(&BTreeSet<usize>) -> Vec<Of>,
    ) -> Vec<NotHovered<Of>> {
        let all = self.all_drawn().flat_map(|(taken, drawn)| {
            let named = drawn.not_hovered.iter();
            named.map(move |one| (Alike::of(taken.1, one), (taken, one)))
        });
        let groups = groups_of(all);
        let told = groups.iter().filter_map(|group| {
            let ((screen, look), first) = group.first().copied()?;
            let screens = screens_of(group, |((screen, _), _)| *screen);
            Some(NotHovered {
                element: first.element.clone(),
                look: self.name_of_the_look(look),
                reason: first.reason,
                build: first.build,
                screens: screens.len(),
                pages: pages_of(&screens),
                shown: self.shown(screen),
            })
        });
        told.collect()
    }

    fn not_drawn(&self) -> Vec<NotDrawn> {
        let unfit = self
            .all_looks()
            .filter_map(|((screen, look), of)| match of {
                OfALook::Unfit(unfit) => Some(NotDrawn {
                    screen: self.shown(screen),
                    look: self.name_of_the_look(look),
                    reason: unfit.reason,
                }),
                OfALook::WithoutAPointer | OfALook::Drawn(_) => None,
            });
        unfit.collect()
    }

    pub fn counts(&self) -> CountsOfOneBuild {
        let is_unfit = |of: &OfALook| matches!(of, OfALook::Unfit(_));
        let unfit = self.drawn.iter();
        let not_compared = unfit
            .filter(|drawn| drawn.looks.iter().any(is_unfit))
            .count();
        CountsOfOneBuild {
            drawn: self.drawn.len() - not_compared,
            not_compared,
        }
    }

    pub fn first_when_none_was_drawn(&self) -> Option<NotDrawn> {
        if self.counts().drawn > 0 {
            return None;
        }
        self.not_drawn().into_iter().next()
    }

    pub fn materials(&self, engine: &str) -> MaterialsOfOneBuild {
        MaterialsOfOneBuild {
            version: VERSION_OF_THE_FILE,
            tool: env!("CARGO_PKG_VERSION").to_string(),
            engine: engine.to_string(),
            begun_at: written_out(self.begun_at),
            app: self.request.after.clone(),
            looks: self.request.looks.clone(),
            drawn: self.counts().drawn,
            not_compared: self.not_drawn(),
            hovers: self.hovers(),
            not_hovered: self.not_hovered(|screens| self.pages_of(screens)),
            files: Files::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::around;
    use crate::hover::{Hover, Kept, Points, Pressable};
    use crate::place::Place;

    #[test]
    fn the_part_of_a_hover_holds_its_element_and_the_points_that_the_pointer_changed() {
        let place = |(top, left), (width, height)| Place {
            top,
            left,
            width,
            height,
        };
        let hover = Hover {
            element: Pressable {
                tag: "a".to_string(),
                text: String::new(),
                place: place((20, 30), (100, 40)),
                styles: Vec::new(),
            },
            values: Vec::new(),
            points: Some(Points {
                place: place((10, 50), (20, 20)),
                look: String::new(),
            }),
            pictures: Kept {
                rest: String::new(),
                hover: String::new(),
            },
        };
        assert_eq!(around(&hover), place((10, 30), (100, 50)));
    }
}
