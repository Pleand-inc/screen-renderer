pub mod facts;
pub mod files;
pub mod hovers;
mod time;

use std::collections::{BTreeMap, BTreeSet};

use crate::elements::{self, Named, Sides, Told};
use crate::hover::compared::Pointed;
use crate::place::Place;
use crate::request::{Request, Screen};
use crate::screen::{Alone, Build, Changed, Compared, Seen, name_of_a_picture, texts_of};
use crate::words::{ChangedWord, changed_words};
use facts::{
    Change, Counting, Cuts, Difference, DiffersAtEachLoad, EndedElsewhere, Files, Look, Materials,
    NotCompared, Page, Shown, State, Text, WholePicture, Word,
};
use hovers::RunOfOneBuild;
use time::written_out;

const VERSION_OF_THE_FILE: u32 = 1;

const MOST_NAMED_OF_A_TAG: usize = 4;

#[derive(Clone, Debug)]
pub struct Scope {
    pub before: String,
    pub after: String,
    pub looks: Vec<Look>,
    pub screens: Vec<Screen>,
}

impl Scope {
    pub fn of(request: Request) -> Self {
        let looks = request.looks.into_iter().map(Look::of_a_request);
        Self {
            before: request.before,
            after: request.after,
            looks: looks.collect(),
            screens: request.screens,
        }
    }
}

pub struct Run {
    pub scope: Scope,
    pub compared: Vec<Compared>,
    pub begun_at: u64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Taken {
    screen: usize,
    look: usize,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Spot {
    taken: Taken,
    state: State,
    part: usize,
}

struct Group {
    look: usize,
    state: State,
    spots: Vec<Spot>,
}

impl Group {
    fn screens(&self) -> BTreeSet<usize> {
        self.spots.iter().map(|spot| spot.taken.screen).collect()
    }
}

#[derive(Default)]
struct Tallied {
    counts: BTreeMap<Taken, usize>,
    named: Vec<Named>,
}

struct Numbered {
    told: Vec<(Told, Tallied)>,
    numbers: BTreeMap<(Taken, usize), usize>,
}

#[derive(Default)]
struct Gathered {
    texts: BTreeSet<(String, Sides<String>)>,
    changes: BTreeSet<usize>,
}

fn cuts_of(number: usize, part: Place) -> Cuts {
    Cuts {
        before: format!("cuts/{number}-before.png"),
        after: format!("cuts/{number}-after.png"),
        place: part,
        holds_the_part: true,
    }
}

pub fn path_of(address: &str) -> &str {
    address.split(['?', '#']).next().unwrap_or(address)
}

fn without_repeats<One: PartialEq>(all: impl IntoIterator<Item = One>) -> Vec<One> {
    let mut kept = Vec::new();
    for one in all {
        if !kept.contains(&one) {
            kept.push(one);
        }
    }
    kept
}

impl Tallied {
    fn add(&mut self, taken: Taken, element: &Named) {
        *self.counts.entry(taken).or_default() += 1;
        let of_the_tag = self.named.iter().filter(|named| named.tag == element.tag);
        if of_the_tag.count() < MOST_NAMED_OF_A_TAG && !self.named.contains(element) {
            self.named.push(element.clone());
        }
    }
}

impl Run {
    fn screen(&self, number: usize) -> Option<&Screen> {
        self.scope.screens.get(number)
    }

    fn shown(&self, number: usize) -> Shown {
        let screen = self.screen(number);
        Shown {
            address: screen.map_or_default(|one| one.address.clone()),
            scene: screen.map_or_default(|one| one.scene.clone()),
        }
    }

    fn name_of_the_look(&self, look: usize) -> String {
        let look = self.scope.looks.get(look);
        look.map_or_default(|look| look.name.clone())
    }

    fn path(&self, number: usize) -> String {
        let screen = self.screen(number);
        screen.map_or_else(String::new, |one| path_of(&one.address).to_string())
    }

    fn all_seen(&self) -> impl Iterator<Item = (Taken, &Seen)> {
        self.compared.iter().flat_map(|compared| {
            let screen = compared.number;
            let looks = compared.looks.iter().enumerate();
            looks.map(move |(look, seen)| (Taken { screen, look }, seen))
        })
    }

    fn all_changed(&self) -> impl Iterator<Item = (Taken, &Changed)> {
        self.all_seen().filter_map(|(taken, seen)| match seen {
            Seen::Changed(changed) => Some((taken, changed)),
            Seen::Same | Seen::Unfit(_) | Seen::Alone(_) => None,
        })
    }

    fn all_alone(&self) -> impl Iterator<Item = (Taken, &Alone)> {
        self.all_seen().filter_map(|(taken, seen)| match seen {
            Seen::Alone(alone) => Some((taken, alone)),
            Seen::Same | Seen::Unfit(_) | Seen::Changed(_) => None,
        })
    }

    fn all_pointed(&self) -> impl Iterator<Item = (Taken, &Pointed)> {
        self.compared.iter().flat_map(|compared| {
            let screen = compared.number;
            let looks = compared.pointed.iter().enumerate();
            looks.map(move |(look, pointed)| (Taken { screen, look }, pointed))
        })
    }

    fn pointed_at(&self, taken: Taken) -> Option<&Pointed> {
        self.compared_at(taken.screen)?.pointed.get(taken.look)
    }

    fn all_parts(&self) -> Vec<(Spot, &str, Place)> {
        let mut parts = Vec::new();
        for (taken, changed) in self.all_changed() {
            let numbered = changed.parts.iter().enumerate();
            parts.extend(numbered.map(|(part, one)| {
                let state = State::Rest;
                (Spot { taken, state, part }, one.look.as_str(), one.place)
            }));
        }
        for (taken, pointed) in self.all_pointed() {
            let numbered = pointed.changes.iter().enumerate();
            parts.extend(numbered.map(|(part, one)| {
                let state = State::Hover;
                (Spot { taken, state, part }, one.look.as_str(), one.part)
            }));
        }
        parts
    }

    fn groups(&self) -> Vec<Group> {
        let mut groups = BTreeMap::<(usize, State, &str), Vec<Spot>>::new();
        for (spot, look, _) in self.all_parts() {
            let key = (spot.taken.look, spot.state, look);
            groups.entry(key).or_default().push(spot);
        }
        let groups = groups.into_iter();
        let mut groups = groups
            .map(|((look, state, _), spots)| Group { look, state, spots })
            .collect::<Vec<_>>();
        let parts = self.all_parts().into_iter();
        let places = parts
            .map(|(spot, _, place)| (spot, place))
            .collect::<BTreeMap<_, _>>();
        groups.sort_by_key(|group| {
            let first = group.spots.first().copied();
            let place = first.and_then(|first| places.get(&first).copied());
            let screen = first.map(|first| first.taken.screen);
            let fewer_screens = usize::MAX - group.screens().len();
            (fewer_screens, group.look, screen, place)
        });
        groups
    }

    fn numbered_differences(&self) -> Numbered {
        let mut numbered = Numbered {
            told: Vec::new(),
            numbers: BTreeMap::new(),
        };
        let mut known = BTreeMap::<Told, usize>::new();
        for (taken, seen) in self.all_seen() {
            let differences = match seen {
                Seen::Changed(changed) => &changed.differences,
                Seen::Alone(alone) => &alone.differences,
                Seen::Same | Seen::Unfit(_) => continue,
            };
            for (index, elements::Difference { told, element, .. }) in
                differences.iter().enumerate()
            {
                let number = *known.entry(told.clone()).or_insert(numbered.told.len());
                if number == numbered.told.len() {
                    numbered.told.push((told.clone(), Tallied::default()));
                }
                if let Some((_, tallied)) = numbered.told.get_mut(number) {
                    tallied.add(taken, element);
                }
                numbered.numbers.insert((taken, index), number + 1);
            }
        }
        numbered
    }

    fn difference(&self, number: usize, (told, tallied): (Told, Tallied)) -> Difference {
        let mut most = BTreeMap::<String, usize>::new();
        for (taken, count) in &tallied.counts {
            let on_the_page = most.entry(self.path(taken.screen)).or_default();
            *on_the_page = (*on_the_page).max(*count);
        }
        let taken = || tallied.counts.keys();
        let mut looks = taken().map(|taken| taken.look).collect::<Vec<_>>();
        looks.sort_unstable();
        let looks = without_repeats(looks).into_iter();
        Difference {
            number,
            told,
            elements: most.values().sum(),
            pages: without_repeats(taken().map(|taken| self.path(taken.screen))),
            looks: looks.map(|look| self.name_of_the_look(look)).collect(),
            scenes: without_repeats(taken().map(|taken| self.shown(taken.screen).scene)),
            named: tallied.named,
        }
    }

    fn pages_of(&self, screens: &BTreeSet<usize>) -> Vec<Page> {
        let mut pages = Vec::<Page>::new();
        for number in screens {
            let path = self.path(*number);
            let Shown { address, scene } = self.shown(*number);
            if let Some(page) = pages.iter_mut().find(|page| page.path == path) {
                page.screens += 1;
                if !page.scenes.contains(&scene) {
                    page.scenes.push(scene);
                }
                continue;
            }
            pages.push(Page {
                path,
                address,
                titles: self.titles_of(*number),
                scenes: vec![scene],
                screens: 1,
            });
        }
        pages
    }

    fn titles_of(&self, number: usize) -> Sides<Option<String>> {
        self.compared_at(number).map_or_default(|compared| {
            let Sides { before, after } = &compared.facts;
            Sides {
                before: before.as_ref().map(|facts| facts.title.clone()),
                after: after.as_ref().map(|facts| facts.title.clone()),
            }
        })
    }

    fn compared_at(&self, number: usize) -> Option<&Compared> {
        let place = self
            .compared
            .partition_point(|compared| compared.number < number);
        let compared = self.compared.get(place);
        compared.filter(|compared| compared.number == number)
    }

    fn changed_at(&self, taken: Taken) -> Option<&Changed> {
        match self.compared_at(taken.screen)?.looks.get(taken.look)? {
            Seen::Changed(changed) => Some(changed),
            Seen::Same | Seen::Unfit(_) | Seen::Alone(_) => None,
        }
    }

    fn change(&self, number: usize, (group, numbers): (&Group, &Numbered)) -> Option<Change> {
        let counts = |spot: &&Spot| {
            self.changed_at(spot.taken)
                .and_then(|changed| changed.parts.get(spot.part))
                .is_some_and(|part| !part.counting.is_empty())
        };
        let shown = group.spots.iter().find(counts).or(group.spots.first())?;
        let with_one = group.spots.iter().filter(counts);
        let with_one = with_one
            .map(|spot| spot.taken.screen)
            .collect::<BTreeSet<_>>();
        let changed = self.changed_at(shown.taken)?;
        let part = changed.parts.get(shown.part)?;
        let counting = part.counting.iter().filter_map(|index| {
            let difference = changed.differences.get(*index)?;
            Some(Counting {
                difference: *numbers.numbers.get(&(shown.taken, *index))?,
                places: difference.places,
            })
        });
        let texts = part.counting.iter().filter_map(|index| {
            let Sides { before, after } = texts_of(changed.differences.get(*index)?)?;
            Some(Text {
                before,
                after,
                places: changed.words.get(index).cloned().unwrap_or_default(),
            })
        });
        let screens = group.screens();
        let without = screens.difference(&with_one);
        let picture = |build| {
            let name = name_of_a_picture((shown.taken.screen, shown.taken.look), build);
            format!("pictures/{name}")
        };
        Some(Change {
            number,
            state: State::Rest,
            element: None,
            look: self.name_of_the_look(group.look),
            screens: screens.len(),
            places: group.spots.len(),
            pages: self.pages_of(&screens),
            shown: self.shown(shown.taken.screen),
            part: part.place,
            cuts: cuts_of(number, part.place),
            pictures: Sides {
                before: picture(Build::Before),
                after: picture(Build::After),
            },
            differences: counting.collect(),
            without_a_difference: without.map(|screen| self.shown(*screen)).collect(),
            texts: texts.collect(),
        })
    }

    fn change_under_the_pointer(&self, number: usize, group: &Group) -> Option<Change> {
        let shown = group.spots.first()?;
        let pointed = self.pointed_at(shown.taken)?;
        let changed = pointed.changes.get(shown.part)?;
        let screens = group.screens();
        let picture = |name: &str| format!("pictures/{name}");
        Some(Change {
            number,
            state: State::Hover,
            element: Some(changed.element.clone()),
            look: self.name_of_the_look(group.look),
            screens: screens.len(),
            places: group.spots.len(),
            pages: self.pages_of(&screens),
            shown: self.shown(shown.taken.screen),
            part: changed.part,
            cuts: cuts_of(number, changed.part),
            pictures: Sides {
                before: picture(&changed.pictures.before),
                after: picture(&changed.pictures.after),
            },
            differences: Vec::new(),
            without_a_difference: Vec::new(),
            texts: Vec::new(),
        })
    }

    fn words(&self, groups: &[Group]) -> Vec<Word> {
        let mut words = BTreeMap::<ChangedWord, Gathered>::new();
        for (number, group) in (1..).zip(groups) {
            for spot in &group.spots {
                for texts in self.texts_in(*spot) {
                    for word in changed_words(&texts.before, &texts.after) {
                        let gathered = words.entry(word).or_default();
                        let path = self.path(spot.taken.screen);
                        gathered.texts.insert((path, texts.clone()));
                        gathered.changes.insert(number);
                    }
                }
            }
        }
        let mut words = words
            .into_iter()
            .map(|(changed, gathered)| Word {
                changed,
                texts: gathered.texts.len(),
                pages: without_repeats(gathered.texts.into_iter().map(|(path, _)| path)),
                changes: gathered.changes.into_iter().collect(),
            })
            .collect::<Vec<_>>();
        words.sort_by_key(|word| usize::MAX - word.texts);
        words
    }

    fn texts_in(&self, spot: Spot) -> Vec<Sides<String>> {
        if spot.state == State::Hover {
            return Vec::new();
        }
        let Some(changed) = self.changed_at(spot.taken) else {
            return Vec::new();
        };
        let part = changed.parts.get(spot.part);
        let counting = part.into_iter().flat_map(|part| &part.counting);
        counting
            .filter_map(|index| texts_of(changed.differences.get(*index)?))
            .collect()
    }

    fn alone(&self, build: Build) -> Vec<facts::Alone> {
        let mut looks = BTreeMap::<usize, Vec<(usize, &str)>>::new();
        for (taken, alone) in self.all_alone() {
            let is_after = self.screen(taken.screen).is_some_and(|one| one.after);
            if is_after == (build == Build::After) {
                let of_the_screen = looks.entry(taken.screen).or_default();
                of_the_screen.push((taken.look, &alone.look));
            }
        }
        let mut told = Vec::<(Vec<(usize, &str)>, facts::Alone)>::new();
        for (screen, looks) in looks {
            let the_same = told.iter_mut().find(|(others, _)| *others == looks);
            if let Some((_, alone)) = the_same {
                alone.screens.push(self.shown(screen));
                continue;
            }
            let Sides { before, after } = self.titles_of(screen);
            let picture = |(look, _): &(usize, &str)| WholePicture {
                look: self.name_of_the_look(*look),
                picture: format!("pictures/{}", name_of_a_picture((screen, *look), build)),
            };
            let alone = facts::Alone {
                title: before.or(after).unwrap_or_default(),
                screens: vec![self.shown(screen)],
                pictures: looks.iter().map(picture).collect(),
            };
            told.push((looks, alone));
        }
        told.into_iter().map(|(_, alone)| alone).collect()
    }

    fn not_compared(&self) -> Vec<NotCompared> {
        let mut named = Vec::new();
        for (taken, seen) in self.all_seen() {
            let Seen::Unfit(unfit) = seen else {
                continue;
            };
            named.extend(unfit.iter().map(|unfit| NotCompared {
                screen: self.shown(taken.screen),
                look: self.name_of_the_look(taken.look),
                unfit: *unfit,
            }));
        }
        named
    }

    fn ended_elsewhere(&self) -> Vec<EndedElsewhere> {
        let ended = self.compared.iter().filter_map(|compared| {
            let Sides { before, after } = &compared.facts;
            let before = before.as_ref().and_then(|facts| facts.ended_at.clone());
            let after = after.as_ref().and_then(|facts| facts.ended_at.clone());
            (before.is_some() || after.is_some()).then(|| EndedElsewhere {
                screen: self.shown(compared.number),
                before,
                after,
            })
        });
        ended.collect()
    }

    fn differs_at_each_load(&self) -> Vec<DiffersAtEachLoad> {
        let mut unsteady = BTreeMap::<Taken, Vec<Place>>::new();
        for (taken, changed) in self.all_changed() {
            unsteady.entry(taken).or_default().extend(&changed.unsteady);
        }
        for (taken, pointed) in self.all_pointed() {
            unsteady.entry(taken).or_default().extend(&pointed.unsteady);
        }
        unsteady
            .into_iter()
            .filter(|(_, places)| !places.is_empty())
            .map(|(taken, places)| DiffersAtEachLoad {
                screen: self.shown(taken.screen),
                look: self.name_of_the_look(taken.look),
                places,
            })
            .collect()
    }

    fn count(&self, is_one: impl Fn(&Screen) -> bool) -> usize {
        let whole = self.compared.iter().filter(|compared| {
            let is_unfit = |seen: &Seen| matches!(seen, Seen::Unfit(_));
            !compared.looks.iter().any(is_unfit)
        });
        let screens = whole.filter_map(|compared| self.screen(compared.number));
        screens.filter(|screen| is_one(screen)).count()
    }

    pub fn counts(&self) -> Counts {
        let (compared, new, gone) = (
            self.count(|screen| screen.before && screen.after),
            self.count(|screen| !screen.before),
            self.count(|screen| !screen.after),
        );
        Counts {
            compared,
            new,
            gone,
            not_compared: self.compared.len() - compared - new - gone,
        }
    }

    pub fn first_when_none_was_compared(&self) -> Option<NotCompared> {
        let stands_in_both = |taken: &Taken| {
            let screen = self.screen(taken.screen);
            screen.is_some_and(|screen| screen.before && screen.after)
        };
        let mut seen = self.all_seen().filter(|(taken, _)| stands_in_both(taken));
        if seen.any(|(_, seen)| !matches!(seen, Seen::Unfit(_))) {
            return None;
        }
        let mut seen = self.all_seen().filter(|(taken, _)| stands_in_both(taken));
        let (first, _) = seen.next()?;
        let mut named = self.not_compared().into_iter();
        named.find(|named| named.screen == self.shown(first.screen))
    }

    pub fn materials(&self, engine: &str) -> Materials {
        let groups = self.groups();
        let numbered = self.numbered_differences();
        let changes = (1..).zip(&groups);
        let changes = changes.filter_map(|(number, group)| match group.state {
            State::Rest => self.change(number, (group, &numbered)),
            State::Hover => self.change_under_the_pointer(number, group),
        });
        let changes = changes.collect();
        let told = (1..).zip(numbered.told);
        let alone = RunOfOneBuild {
            scope: self.scope.clone(),
            drawn: self
                .compared
                .iter()
                .map(|compared| compared.hovers.clone())
                .collect(),
            begun_at: self.begun_at,
        };
        Materials {
            version: VERSION_OF_THE_FILE,
            tool: env!("CARGO_PKG_VERSION").to_string(),
            engine: engine.to_string(),
            begun_at: written_out(self.begun_at),
            before: self.scope.before.clone(),
            after: self.scope.after.clone(),
            looks: self.scope.looks.clone(),
            compared: self.counts().compared,
            not_compared: self.not_compared(),
            changes,
            differences: told
                .map(|(number, told)| self.difference(number, told))
                .collect(),
            words: self.words(&groups),
            new: self.alone(Build::After),
            gone: self.alone(Build::Before),
            ended_elsewhere: self.ended_elsewhere(),
            differs_at_each_load: self.differs_at_each_load(),
            hovers: alone.hovers(),
            not_hovered: alone.not_hovered(|screens| self.pages_of(screens)),
            files: Files::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Counts {
    pub compared: usize,
    pub new: usize,
    pub gone: usize,
    pub not_compared: usize,
}
