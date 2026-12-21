use std::collections::{BTreeMap, BTreeSet};
use std::thread::{self, ScopedJoinHandle};

use super::{
    Change, Drawn, Failure, Held, NotHovered, OfALook, Pressable, Reason, Rest, Under, Unread,
    hover_one, joined, left_changed, name_of_a_picture_at_rest,
    name_of_a_picture_under_the_pointer, page_at_rest, rest_of_a_picture, unfit_at_rest,
};
use crate::elements::{Sides, pairs_between};
use crate::page::{Hovered, Page, Taken};
use crate::place::Place;
use crate::points::{self, Answered, Picture, differ_under_the_pointer, verdict_under_the_pointer};
use crate::request::Look;
use crate::screen::{self, Build, Builds, Fault, Job, Opened, Studio, Unfit};

pub struct Changed {
    pub element: Pressable,
    pub part: Place,
    pub look: String,
    pub pictures: Sides<String>,
}

#[derive(Default)]
pub struct Pointed {
    pub changes: Vec<Changed>,
    pub unsteady: Vec<Place>,
}

pub struct UnderThePointer {
    pub looks: Vec<OfALook>,
    pub pointed: Vec<Pointed>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    Pair { before: usize, after: usize },
    Alone(usize),
}

#[derive(Clone, Copy)]
enum Pictured {
    Always,
    WhereTheReadingsDiffer,
}

struct HoveredPair {
    unread: Option<Sides<Unread>>,
    left_changed: Sides<bool>,
}

struct Differing {
    before: usize,
    after: usize,
    second: Sides<Answered>,
}

struct Looking {
    drawn: Drawn,
    differing: Vec<Differing>,
    left_changed: Sides<bool>,
}

pub fn paired_pressable(
    elements: &Sides<Vec<Option<usize>>>,
    pairs: &[(usize, usize)],
) -> Vec<Option<usize>> {
    let before_of = pairs
        .iter()
        .map(|(before, after)| (*after, *before))
        .collect::<BTreeMap<_, _>>();
    let numbered = elements.before.iter().enumerate();
    let pressable_before = numbered
        .filter_map(|(pressable, element)| Some(((*element)?, pressable)))
        .collect::<BTreeMap<_, _>>();
    let after = elements.after.iter();
    after
        .map(|element| {
            let before = before_of.get(&(*element)?)?;
            pressable_before.get(before).copied()
        })
        .collect()
}

pub fn choices(
    (before, after): (&[Pressable], &[Pressable]),
    paired: &[Option<usize>],
) -> Vec<Choice> {
    let mut kinds = BTreeSet::new();
    let mut chosen = Vec::new();
    for (number, element) in after.iter().enumerate() {
        let pair = paired.get(number).copied().flatten();
        let kind_before = pair.and_then(|pair| before.get(pair)).map(Pressable::kind);
        if kinds.insert((kind_before, element.kind())) {
            chosen.push(pair.map_or(Choice::Alone(number), |pair| Choice::Pair {
                before: pair,
                after: number,
            }));
        }
    }
    chosen
}

fn answered(rest: &Rest, (pressable, under): (usize, Option<Picture>)) -> Option<Answered> {
    let corner = rest.pressable.get(pressable)?.place;
    Some(Answered {
        corner,
        rest: rest.picture.clone(),
        under: under.unwrap_or_else(|| rest.picture.clone()),
    })
}

fn answered_by_both(
    rests: &Sides<Rest>,
    ((before, after), pictures): ((usize, usize), Sides<Option<Picture>>),
) -> Option<Sides<Answered>> {
    Some(Sides {
        before: answered(&rests.before, (before, pictures.before))?,
        after: answered(&rests.after, (after, pictures.after))?,
    })
}

fn differing(
    rests: &Sides<Rest>,
    (pair, unders): ((usize, usize), Sides<Under>),
) -> Result<Option<Differing>, Fault> {
    let pictures = Sides {
        before: unders.before.other_than_at_rest,
        after: unders.after.other_than_at_rest,
    };
    let Some(second) = answered_by_both(rests, (pair, pictures)) else {
        return Ok(None);
    };
    let differ = differ_under_the_pointer((&second.before, &second.after));
    Ok(differ.map_err(picture_fault)?.then_some(Differing {
        before: pair.0,
        after: pair.1,
        second,
    }))
}

fn both_joined(
    readings: Sides<ScopedJoinHandle<'_, Result<Under, Failure>>>,
) -> Result<Sides<Under>, Fault> {
    Ok(Sides {
        before: joined(readings.before).map_err(fault_of(Build::Before))?,
        after: joined(readings.after).map_err(fault_of(Build::After))?,
    })
}

fn fault_of(build: Build) -> impl Fn(Failure) -> Fault {
    move |failure| Fault {
        build,
        failure: failure.into(),
    }
}

fn picture_fault(cause: points::Failure) -> Fault {
    Fault {
        build: Build::After,
        failure: screen::Failure::Picture(cause),
    }
}

type Shot = (Taken, Picture);

fn pages_of_a_second_load(opened: Sides<Opened>, look: usize) -> (Sides<Held>, Sides<Shot>) {
    let parted = |opened: Opened| {
        let shot = (opened.taken(), opened.picture);
        let held = Held {
            page: opened.page,
            opened_in: look,
            left_changed: false,
        };
        (held, shot)
    };
    let (before, shot_before) = parted(opened.before);
    let (after, shot_after) = parted(opened.after);
    (
        Sides { before, after },
        Sides {
            before: shot_before,
            after: shot_after,
        },
    )
}

fn kept_pages(pages: Sides<Held>, left_changed: Sides<bool>) -> Sides<Option<Held>> {
    let kept = |held: Held, left_changed| Held {
        left_changed,
        ..held
    };
    Sides {
        before: Some(kept(pages.before, left_changed.before)),
        after: Some(kept(pages.after, left_changed.after)),
    }
}

impl Studio {
    pub fn hovers_compared(&mut self, job: &Job) -> Result<UnderThePointer, Fault> {
        let looks = self.looks.clone();
        let mut held = Sides::<Option<Held>>::default();
        let mut drawn = Vec::new();
        let mut differing = Vec::new();
        for (number, look) in looks.iter().enumerate() {
            if look.touch {
                drawn.push(OfALook::WithoutAPointer);
                continue;
            }
            let (pages, kept) = if let Some(opened) = self.second_load_in(number) {
                self.let_go(held.before, Build::Before)?;
                self.let_go(held.after, Build::After)?;
                let (pages, kept) = pages_of_a_second_load(opened, number);
                (pages, Some(kept))
            } else {
                match self.both_held_in((job, number), held)? {
                    Ok(pages) => (pages, None),
                    Err(unfit) => {
                        drawn.push(OfALook::Unfit(unfit));
                        held = Sides::default();
                        continue;
                    }
                }
            };
            let looking = self.looked_in(((job.number, number), look), (&pages, kept))?;
            drawn.push(OfALook::Drawn(looking.drawn));
            if !looking.differing.is_empty() {
                differing.push((number, looking.differing));
            }
            held = kept_pages(pages, looking.left_changed);
        }
        self.let_go(held.before, Build::Before)?;
        self.let_go(held.after, Build::After)?;
        let mut pointed = looks.iter().map(|_| Pointed::default()).collect::<Vec<_>>();
        if !differing.is_empty() {
            for (number, confirmed) in self.confirmed(job, differing)? {
                if let Some(of_the_look) = pointed.get_mut(number) {
                    *of_the_look = confirmed;
                }
            }
        }
        Ok(UnderThePointer {
            looks: drawn,
            pointed,
        })
    }

    fn both_held_in(
        &mut self,
        at: (&Job, usize),
        held: Sides<Option<Held>>,
    ) -> Result<Result<Sides<Held>, Unfit>, Fault> {
        let before = self.held_in(at, (held.before, Build::Before))?;
        let after = self.held_in(at, (held.after, Build::After))?;
        let (build, reason) = match (before, after) {
            (Ok(before), Ok(after)) => return Ok(Ok(Sides { before, after })),
            (Ok(before), Err(reason)) => {
                self.close(before.page, Build::Before)?;
                (Builds::After, reason)
            }
            (Err(reason), Ok(after)) => {
                self.close(after.page, Build::After)?;
                (Builds::Before, reason)
            }
            (Err(reason), Err(_)) => (Builds::Both, reason),
        };
        Ok(Err(Unfit { build, reason }))
    }

    fn rests_of(
        &mut self,
        (pages, look): (&Sides<Held>, (usize, &Look)),
        kept: Option<Sides<Shot>>,
    ) -> Result<Sides<Rest>, Fault> {
        let (page_before, page_after) = (&pages.before.page, &pages.after.page);
        if let Some(Sides { before, after }) = kept {
            let before = rest_of_a_picture(&mut self.camera, page_before, before);
            let before = before.map_err(fault_of(Build::Before))?;
            let after = rest_of_a_picture(&mut self.camera, page_after, after);
            let after = after.map_err(fault_of(Build::After))?;
            return Ok(Sides { before, after });
        }
        let (number, look) = look;
        let shown = [(Build::Before, page_before), (Build::After, page_after)];
        let too_high = self.rested(&shown, number)?;
        let too_high = |build: usize| too_high.get(build).copied().unwrap_or_default();
        let before = page_at_rest(&mut self.camera, (page_before, look), too_high(0));
        let before = before.map_err(fault_of(Build::Before))?;
        let after = page_at_rest(&mut self.camera, (page_after, look), too_high(1));
        let after = after.map_err(fault_of(Build::After))?;
        Ok(Sides { before, after })
    }

    fn chosen(&mut self, pages: &Sides<Held>, rests: &Sides<Rest>) -> Result<Vec<Choice>, Fault> {
        let mut elements = Vec::new();
        let mut of_the_pressable = Vec::new();
        for (build, page) in [
            (Build::Before, &pages.before.page),
            (Build::After, &pages.after.page),
        ] {
            let fault = build.page_fault();
            elements.push(self.camera.elements(page).map_err(&fault)?);
            let pressable = self.camera.elements_of_the_pressable(page);
            of_the_pressable.push(pressable.map_err(&fault)?);
        }
        let mut of_the_pressable = of_the_pressable.into_iter();
        let of_the_pressable = Sides {
            before: of_the_pressable.next().unwrap_or_default(),
            after: of_the_pressable.next().unwrap_or_default(),
        };
        let (before, after) = match elements.as_slice() {
            [before, after] => (before.as_slice(), after.as_slice()),
            _ => (&[][..], &[][..]),
        };
        let paired = paired_pressable(&of_the_pressable, &pairs_between(before, after));
        let pressable = (
            rests.before.pressable.as_slice(),
            rests.after.pressable.as_slice(),
        );
        Ok(choices(pressable, &paired))
    }

    fn looked_in(
        &mut self,
        (of, look): ((usize, usize), &Look),
        (pages, kept): (&Sides<Held>, Option<Sides<Shot>>),
    ) -> Result<Looking, Fault> {
        let rests = self.rests_of((pages, (of.1, look)), kept)?;
        let mut looking = Looking {
            drawn: Drawn {
                hovers: Vec::new(),
                not_hovered: Vec::new(),
            },
            differing: Vec::new(),
            left_changed: Sides::default(),
        };
        if unfit_at_rest(&rests.before).is_some() || unfit_at_rest(&rests.after).is_some() {
            return Ok(looking);
        }
        let at_rest = name_of_a_picture_at_rest(of, Build::After);
        self.keep(&at_rest, &rests.after.taken.bytes)
            .map_err(|failure| Fault {
                build: Build::After,
                failure,
            })?;
        let chosen = self.chosen(pages, &rests)?;
        let rests = &rests;
        thread::scope(|scope| {
            let mut alone = Vec::new();
            let mut pairs = Vec::new();
            for choice in chosen {
                match choice {
                    Choice::Alone(after) => {
                        let shown = (look, &pages.after.page);
                        let hovered =
                            self.alone_looked_at(shown, (&rests.after, after, &mut looking))?;
                        let reading =
                            |unread: Unread| scope.spawn(move || unread.read_against(&rests.after));
                        alone.extend(hovered.map(reading));
                    }
                    Choice::Pair { before, after } => {
                        let pair = (rests, (before, after), &mut looking);
                        let hovered = self.pair_looked_at((pages, look), pair)?;
                        let readings = |unread: Sides<Unread>| Sides {
                            before: scope.spawn(move || unread.before.read_against(&rests.before)),
                            after: scope.spawn(move || unread.after.read_against(&rests.after)),
                        };
                        pairs.extend(hovered.map(|unread| ((before, after), readings(unread))));
                    }
                }
            }
            for reading in alone {
                let under = joined(reading).map_err(fault_of(Build::After))?;
                let kept = (rests.after.pressable.as_slice(), at_rest.as_str(), under);
                looking
                    .drawn
                    .hovers
                    .extend(self.kept((of, Build::After), kept)?);
            }
            for (pair, readings) in pairs {
                let unders = both_joined(readings)?;
                looking.differing.extend(differing(rests, (pair, unders))?);
            }
            Ok(looking)
        })
    }

    fn alone_looked_at(
        &mut self,
        (look, page): (&Look, &Page),
        (rest, after, looking): (&Rest, usize, &mut Looking),
    ) -> Result<Option<Unread>, Fault> {
        let named = |reason| {
            rest.pressable.get(after).map(|element| NotHovered {
                element: element.clone(),
                reason,
                build: Some(Builds::After),
            })
        };
        if looking.left_changed.after {
            looking.drawn.not_hovered.extend(named(Reason::PageChanged));
            return Ok(None);
        }
        let hovered = hover_one(&mut self.camera, (page, look), (rest, after));
        match hovered.map_err(fault_of(Build::After))? {
            Ok((unread, left_changed)) => {
                looking.left_changed.after = left_changed;
                Ok(Some(unread))
            }
            Err(reason) => {
                looking.drawn.not_hovered.extend(named(reason));
                Ok(None)
            }
        }
    }

    fn pair_looked_at(
        &mut self,
        shown: (&Sides<Held>, &Look),
        (rests, (before, after), looking): (&Sides<Rest>, (usize, usize), &mut Looking),
    ) -> Result<Option<Sides<Unread>>, Fault> {
        let named = |(reason, build): (Reason, Builds)| {
            let element = match build {
                Builds::Before => rests.before.pressable.get(before),
                Builds::After | Builds::Both => rests.after.pressable.get(after),
            };
            element.map(|element| NotHovered {
                element: element.clone(),
                reason,
                build: Some(build),
            })
        };
        let left = looking.left_changed;
        if let Some(build) = Builds::where_it_holds(left.before, left.after) {
            looking
                .drawn
                .not_hovered
                .extend(named((Reason::PageChanged, build)));
            return Ok(None);
        }
        let pair = ((before, after), Pictured::WhereTheReadingsDiffer);
        let hovered = match self.pair_hovered(shown, pair)? {
            Ok(hovered) => hovered,
            Err(build) => {
                looking
                    .drawn
                    .not_hovered
                    .extend(named((Reason::Covered, build)));
                return Ok(None);
            }
        };
        looking.left_changed = hovered.left_changed;
        Ok(hovered.unread)
    }

    fn pair_hovered(
        &mut self,
        (pages, look): (&Sides<Held>, &Look),
        ((before, after), pictured): ((usize, usize), Pictured),
    ) -> Result<Result<HoveredPair, Builds>, Fault> {
        let middle_before = self.camera.middle_of(&pages.before.page, before);
        let middle_before = middle_before.map_err(Build::Before.page_fault())?;
        let middle_after = self.camera.middle_of(&pages.after.page, after);
        let middle_after = middle_after.map_err(Build::After.page_fault())?;
        let covered = (middle_before.is_covered, middle_after.is_covered);
        if let Some(build) = Builds::where_it_holds(covered.0, covered.1) {
            return Ok(Err(build));
        }
        let (page_before, page_after) = (&pages.before.page, &pages.after.page);
        let (hovered_before, read_before) =
            self.hovered_in((page_before, before, Build::Before), pictured)?;
        let (hovered_after, read_after) =
            self.hovered_in((page_after, after, Build::After), pictured)?;
        let is_pictured = match pictured {
            Pictured::Always => true,
            Pictured::WhereTheReadingsDiffer => read_before != read_after,
        };
        let unread = if is_pictured {
            Some(Sides {
                before: self.pictured((page_before, look), (before, Build::Before))?,
                after: self.pictured((page_after, look), (after, Build::After))?,
            })
        } else {
            None
        };
        let left_before = left_changed(&mut self.camera, (page_before, hovered_before));
        let left_before = left_before.map_err(fault_of(Build::Before))?;
        let left_after = left_changed(&mut self.camera, (page_after, hovered_after));
        let left_after = left_after.map_err(fault_of(Build::After))?;
        Ok(Ok(HoveredPair {
            unread,
            left_changed: Sides {
                before: left_before,
                after: left_after,
            },
        }))
    }

    fn hovered_in(
        &mut self,
        (page, pressable, build): (&Page, usize, Build),
        pictured: Pictured,
    ) -> Result<(Hovered, Option<Vec<Change>>), Fault> {
        let fault = build.page_fault();
        let hovered = self.camera.hover(page, pressable).map_err(&fault)?;
        let read = match pictured {
            Pictured::Always => None,
            Pictured::WhereTheReadingsDiffer => {
                Some(self.camera.changes_under(page, pressable).map_err(&fault)?)
            }
        };
        Ok((hovered, read))
    }

    fn pictured(
        &mut self,
        (page, look): (&Page, &Look),
        (pressable, build): (usize, Build),
    ) -> Result<Unread, Fault> {
        let taken = self.camera.picture(page, look);
        Ok(Unread {
            pressable,
            taken: taken.map_err(build.page_fault())?,
            values: Vec::new(),
        })
    }

    fn confirmed(
        &mut self,
        job: &Job,
        differing: Vec<(usize, Vec<Differing>)>,
    ) -> Result<Vec<(usize, Pointed)>, Fault> {
        let mut held = Sides::<Option<Held>>::default();
        let mut confirmed = Vec::new();
        for (number, of_the_look) in differing {
            let Some(look) = self.looks.get(number).cloned() else {
                continue;
            };
            let Ok(pages) = self.both_held_in((job, number), held)? else {
                held = Sides::default();
                continue;
            };
            let shown = ((job.number, number), &look);
            let (pointed, left_changed) = self.confirmed_in(shown, (&pages, of_the_look))?;
            confirmed.push((number, pointed));
            held = kept_pages(pages, left_changed);
        }
        self.let_go(held.before, Build::Before)?;
        self.let_go(held.after, Build::After)?;
        Ok(confirmed)
    }

    fn confirmed_in(
        &mut self,
        (of, look): ((usize, usize), &Look),
        (pages, differing): (&Sides<Held>, Vec<Differing>),
    ) -> Result<(Pointed, Sides<bool>), Fault> {
        let rests = self.rests_of((pages, (of.1, look)), None)?;
        let mut pointed = Pointed::default();
        let mut left_changed = Sides::<bool>::default();
        if unfit_at_rest(&rests.before).is_some() || unfit_at_rest(&rests.after).is_some() {
            return Ok((pointed, left_changed));
        }
        let chosen = self.chosen(pages, &rests)?;
        let rests = &rests;
        thread::scope(|scope| {
            let mut pairs = Vec::new();
            for one in differing {
                if left_changed.before || left_changed.after {
                    break;
                }
                let pair = (one.before, one.after);
                let choice = Choice::Pair {
                    before: pair.0,
                    after: pair.1,
                };
                if !chosen.contains(&choice) {
                    continue;
                }
                let hovered = self.pair_hovered((pages, look), (pair, Pictured::Always))?;
                let Ok(hovered) = hovered else {
                    continue;
                };
                left_changed = hovered.left_changed;
                let Some(Sides { before, after }) = hovered.unread else {
                    continue;
                };
                let readings = Sides {
                    before: scope.spawn(move || before.read_against(&rests.before)),
                    after: scope.spawn(move || after.read_against(&rests.after)),
                };
                pairs.push((one, readings));
            }
            for (one, readings) in pairs {
                let unders = both_joined(readings)?;
                let (unsteady, changed) = self.confirmed_pair((of, rests), (one, unders))?;
                pointed.unsteady.extend(unsteady);
                pointed.changes.extend(changed);
            }
            Ok((pointed, left_changed))
        })
    }

    fn confirmed_pair(
        &self,
        (of, rests): ((usize, usize), &Sides<Rest>),
        (one, unders): (Differing, Sides<Under>),
    ) -> Result<(Vec<Place>, Option<Changed>), Fault> {
        let pair = (one.before, one.after);
        let Sides { before, after } = unders;
        let bytes = Sides {
            before: before.taken.bytes,
            after: after.taken.bytes,
        };
        let pictures = Sides {
            before: before.other_than_at_rest,
            after: after.other_than_at_rest,
        };
        let Some(third) = answered_by_both(rests, (pair, pictures)) else {
            return Ok((Vec::new(), None));
        };
        let verdict = verdict_under_the_pointer(
            (&one.second.before, &one.second.after),
            (&third.before, &third.after),
        );
        let verdict = verdict.map_err(picture_fault)?;
        let (Some(difference), Some(element)) =
            (verdict.difference, rests.after.pressable.get(pair.1))
        else {
            return Ok((verdict.unsteady, None));
        };
        let mut pictures = Sides::<String>::default();
        for (build, bytes, name) in [
            (Build::Before, &bytes.before, &mut pictures.before),
            (Build::After, &bytes.after, &mut pictures.after),
        ] {
            *name = name_of_a_picture_under_the_pointer(of, (pair.1, build));
            self.keep(name, bytes)
                .map_err(|failure| Fault { build, failure })?;
        }
        let changed = Changed {
            element: element.clone(),
            part: difference.part,
            look: difference.look,
            pictures,
        };
        Ok((verdict.unsteady, Some(changed)))
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, choices, paired_pressable};
    use crate::elements::{Sides, names_of_the_styles};
    use crate::hover::Pressable;
    use crate::place::Place;

    fn pressable(tag: &str, width: i64) -> Pressable {
        Pressable {
            tag: tag.to_string(),
            text: String::new(),
            place: Place {
                top: 0,
                left: 0,
                width,
                height: 20,
            },
            styles: vec![String::new(); names_of_the_styles().len()],
        }
    }

    #[test]
    fn a_pressable_element_is_paired_with_the_pressable_element_that_its_element_is_paired_with() {
        let elements = Sides {
            before: vec![Some(3), Some(5), None],
            after: vec![Some(4), Some(7), Some(8), None],
        };
        let pairs = [(0, 0), (5, 4), (3, 7), (6, 8)];
        assert_eq!(
            paired_pressable(&elements, &pairs),
            [Some(1), Some(0), None, None]
        );
    }

    #[test]
    fn the_first_pair_of_each_pair_of_kinds_and_the_first_alone_of_each_kind_are_chosen() {
        let before = [pressable("a", 100), pressable("a", 100)];
        let after = [
            pressable("a", 100),
            pressable("a", 120),
            pressable("a", 100),
            pressable("a", 100),
            pressable("button", 100),
            pressable("a", 100),
        ];
        let paired = [Some(0), Some(1), Some(1), None, None, None];
        assert_eq!(
            choices((&before, &after), &paired),
            [
                Choice::Pair {
                    before: 0,
                    after: 0
                },
                Choice::Pair {
                    before: 1,
                    after: 1
                },
                Choice::Alone(3),
                Choice::Alone(4),
            ]
        );
    }
}
