use std::collections::{BTreeMap, BTreeSet};

use super::{
    Drawn, Failure, Held, NotHovered, OfALook, Pressable, Reason, Rest, Under, hover_one,
    name_of_a_picture_at_rest, name_of_a_picture_under_the_pointer, page_at_rest,
    under_the_pointer, unfit_at_rest,
};
use crate::elements::{Sides, pairs_between};
use crate::page::Page;
use crate::place::Place;
use crate::points::{self, Answered, Picture, differ_under_the_pointer, verdict_under_the_pointer};
use crate::request::Look;
use crate::screen::{self, Build, Builds, Fault, Job, Studio, Unfit};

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

fn answered(rest: &Rest, (pressable, under): (usize, Picture)) -> Option<Answered> {
    let corner = rest.pressable.get(pressable)?.place;
    Some(Answered {
        corner,
        rest: rest.picture.clone(),
        under,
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
            let pages = match self.both_held_in((job, number), held)? {
                Ok(pages) => pages,
                Err(unfit) => {
                    drawn.push(OfALook::Unfit(unfit));
                    held = Sides::default();
                    continue;
                }
            };
            let looking = self.looked_in(((job.number, number), look), &pages)?;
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

    fn rests_of(&mut self, (pages, look): (&Sides<Held>, &Look)) -> Result<Sides<Rest>, Fault> {
        let before = page_at_rest(&mut self.camera, (&pages.before.page, look));
        let before = before.map_err(fault_of(Build::Before))?;
        let after = page_at_rest(&mut self.camera, (&pages.after.page, look));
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
        pages: &Sides<Held>,
    ) -> Result<Looking, Fault> {
        let rests = self.rests_of((pages, look))?;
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
        for choice in self.chosen(pages, &rests)? {
            match choice {
                Choice::Alone(after) => {
                    let shown = (of, look, &pages.after.page, at_rest.as_str());
                    self.alone_looked_at(shown, (&rests.after, after, &mut looking))?;
                }
                Choice::Pair { before, after } => {
                    let pair = (&rests, (before, after), &mut looking);
                    self.pair_looked_at((pages, look), pair)?;
                }
            }
        }
        Ok(looking)
    }

    fn alone_looked_at(
        &mut self,
        (of, look, page, at_rest): ((usize, usize), &Look, &Page, &str),
        (rest, after, looking): (&Rest, usize, &mut Looking),
    ) -> Result<(), Fault> {
        let named = |reason| {
            rest.pressable.get(after).map(|element| NotHovered {
                element: element.clone(),
                reason,
                build: Some(Builds::After),
            })
        };
        if looking.left_changed.after {
            looking.drawn.not_hovered.extend(named(Reason::PageChanged));
            return Ok(());
        }
        let hovered = hover_one(&mut self.camera, (page, look), (rest, after));
        match hovered.map_err(fault_of(Build::After))? {
            Ok((under, left_changed)) => {
                looking.left_changed.after = left_changed;
                let kept = self.kept((of, Build::After), (&rest.pressable, at_rest, under))?;
                looking.drawn.hovers.extend(kept);
            }
            Err(reason) => looking.drawn.not_hovered.extend(named(reason)),
        }
        Ok(())
    }

    fn pair_looked_at(
        &mut self,
        shown: (&Sides<Held>, &Look),
        (rests, (before, after), looking): (&Sides<Rest>, (usize, usize), &mut Looking),
    ) -> Result<(), Fault> {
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
            return Ok(());
        }
        let unders = match self.pair_hovered(shown, (rests, (before, after)))? {
            Ok(unders) => unders,
            Err(build) => {
                looking
                    .drawn
                    .not_hovered
                    .extend(named((Reason::Covered, build)));
                return Ok(());
            }
        };
        looking.left_changed = Sides {
            before: unders.before.1,
            after: unders.after.1,
        };
        let second = Sides {
            before: answered(&rests.before, (before, unders.before.0.picture)),
            after: answered(&rests.after, (after, unders.after.0.picture)),
        };
        if let Sides {
            before: Some(before_answered),
            after: Some(after_answered),
        } = second
        {
            let pair = (&before_answered, &after_answered);
            if differ_under_the_pointer(pair).map_err(picture_fault)? {
                looking.differing.push(Differing {
                    before,
                    after,
                    second: Sides {
                        before: before_answered,
                        after: after_answered,
                    },
                });
            }
        }
        Ok(())
    }

    fn pair_hovered(
        &mut self,
        (pages, look): (&Sides<Held>, &Look),
        (rests, (before, after)): (&Sides<Rest>, (usize, usize)),
    ) -> Result<Result<Sides<(Under, bool)>, Builds>, Fault> {
        let middle_before = self.camera.middle_of(&pages.before.page, before);
        let middle_before = middle_before.map_err(Build::Before.page_fault())?;
        let middle_after = self.camera.middle_of(&pages.after.page, after);
        let middle_after = middle_after.map_err(Build::After.page_fault())?;
        let covered = (middle_before.is_covered, middle_after.is_covered);
        if let Some(build) = Builds::where_it_holds(covered.0, covered.1) {
            return Ok(Err(build));
        }
        let under_before = under_the_pointer(
            &mut self.camera,
            (&pages.before.page, look),
            (&rests.before, before, middle_before),
        );
        let under_before = under_before.map_err(fault_of(Build::Before))?;
        let under_after = under_the_pointer(
            &mut self.camera,
            (&pages.after.page, look),
            (&rests.after, after, middle_after),
        );
        let under_after = under_after.map_err(fault_of(Build::After))?;
        Ok(Ok(Sides {
            before: under_before,
            after: under_after,
        }))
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
        let rests = self.rests_of((pages, look))?;
        let mut pointed = Pointed::default();
        let mut left_changed = Sides::<bool>::default();
        if unfit_at_rest(&rests.before).is_some() || unfit_at_rest(&rests.after).is_some() {
            return Ok((pointed, left_changed));
        }
        let chosen = self.chosen(pages, &rests)?;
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
            let Ok(unders) = self.pair_hovered((pages, look), (&rests, pair))? else {
                continue;
            };
            left_changed = Sides {
                before: unders.before.1,
                after: unders.after.1,
            };
            let (under_before, under_after) = (unders.before.0, unders.after.0);
            let (bytes_before, bytes_after) = (under_before.taken.bytes, under_after.taken.bytes);
            let third = (
                answered(&rests.before, (pair.0, under_before.picture)),
                answered(&rests.after, (pair.1, under_after.picture)),
            );
            let (Some(third_before), Some(third_after)) = third else {
                continue;
            };
            let verdict = verdict_under_the_pointer(
                (&one.second.before, &one.second.after),
                (&third_before, &third_after),
            );
            let verdict = verdict.map_err(picture_fault)?;
            pointed.unsteady.extend(verdict.unsteady);
            let (Some(difference), Some(element)) =
                (verdict.difference, rests.after.pressable.get(pair.1))
            else {
                continue;
            };
            let mut pictures = Sides::<String>::default();
            for (build, bytes, name) in [
                (Build::Before, &bytes_before, &mut pictures.before),
                (Build::After, &bytes_after, &mut pictures.after),
            ] {
                *name = name_of_a_picture_under_the_pointer(of, (pair.1, build));
                self.keep(name, bytes)
                    .map_err(|failure| Fault { build, failure })?;
            }
            pointed.changes.push(Changed {
                element: element.clone(),
                part: difference.part,
                look: difference.look,
                pictures,
            });
        }
        Ok((pointed, left_changed))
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
