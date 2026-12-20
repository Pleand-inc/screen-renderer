use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::elements::{
    Difference, Element, Kind, Sides, Value, differences_between, what_does_not_fit_in,
};
use crate::hover::HoversOfAScreen;
use crate::hover::compared::Pointed;
use crate::page::{self, Camera, Facts, Page, Taken, Visit, Words};
use crate::place::Place;
use crate::points::{
    self, Picture, Size, Squares, look_of, parts_of, squares_that_differ, what_differs_in,
};
use crate::request::{Cookie, Look, Screen};
use crate::resting::Resting;
use crate::words::{runs_that_changed, words_of};

const BETWEEN_PICTURES: Duration = Duration::from_millis(250);

const FIRST_STATUS_OF_A_FAULT: u32 = 500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Build {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Builds {
    Before,
    After,
    Both,
}

impl Builds {
    pub fn of(build: Build) -> Self {
        match build {
            Build::Before => Self::Before,
            Build::After => Self::After,
        }
    }

    pub fn where_it_holds(before: bool, after: bool) -> Option<Self> {
        match (before, after) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::Before),
            (false, true) => Some(Self::After),
            (false, false) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "reason")]
pub enum Reason {
    Status { status: u32 },
    OneColor,
    TooHigh,
    NoPicture,
    NoPage,
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status { status } => write!(formatter, "it answers with the status {status}"),
            Self::OneColor => formatter.write_str("it shows one color alone"),
            Self::TooHigh => formatter.write_str("it is higher than the look"),
            Self::NoPicture => formatter.write_str("it gives no picture"),
            Self::NoPage => formatter.write_str("the answer is no page"),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Unfit {
    pub build: Builds,
    #[serde(flatten)]
    pub reason: Reason,
}

#[derive(Debug)]
pub enum Failure {
    Page(page::Failure),
    Picture(points::Failure),
    NotKept(PathBuf, io::Error),
    Stopped(Box<dyn Any + Send>),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Page(cause) => cause.fmt(formatter),
            Self::Picture(cause) => cause.fmt(formatter),
            Self::NotKept(path, cause) => {
                write!(formatter, "`{}` cannot be written: {cause}", path.display())
            }
            Self::Stopped(_) => formatter.write_str("a thread that reads a picture stopped"),
        }
    }
}

#[derive(Debug)]
pub struct Fault {
    pub build: Build,
    pub failure: Failure,
}

impl Build {
    pub fn name(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
        }
    }

    pub fn page_fault(self) -> impl Fn(page::Failure) -> Fault {
        move |cause| Fault {
            build: self,
            failure: Failure::Page(cause),
        }
    }

    fn picture_fault(self) -> impl Fn(points::Failure) -> Fault {
        move |cause| Fault {
            build: self,
            failure: Failure::Picture(cause),
        }
    }
}

pub struct Job {
    pub number: usize,
    pub screen: Screen,
    pub cookies: Vec<Cookie>,
}

pub struct Part {
    pub place: Place,
    pub look: String,
    pub counting: Vec<usize>,
}

pub struct Changed {
    pub parts: Vec<Part>,
    pub differences: Vec<Difference>,
    pub words: BTreeMap<usize, Sides<Vec<Place>>>,
    pub unsteady: Vec<Place>,
}

pub struct Alone {
    pub look: String,
    pub differences: Vec<Difference>,
}

pub enum Seen {
    Same,
    Unfit(Vec<Unfit>),
    Changed(Changed),
    Alone(Alone),
}

pub struct Compared {
    pub number: usize,
    pub facts: Sides<Option<Facts>>,
    pub looks: Vec<Seen>,
    pub hovers: HoversOfAScreen,
    pub pointed: Vec<Pointed>,
}

impl Compared {
    pub fn at_rest((number, facts): (usize, Sides<Option<Facts>>), looks: Vec<Seen>) -> Self {
        Self {
            number,
            facts,
            looks,
            hovers: HoversOfAScreen {
                number,
                facts: None,
                looks: Vec::new(),
            },
            pointed: Vec::new(),
        }
    }
}

pub struct Studio {
    pub camera: Camera,
    pub origins: Sides<String>,
    pub looks: Vec<Look>,
    pub pictures: PathBuf,
}

enum First {
    Unfit(Reason),
    Loaded { facts: Facts, taken: Vec<Taken> },
}

struct Opened {
    page: Page,
    picture: Picture,
    bytes: Vec<u8>,
    is_too_high: bool,
}

pub fn name_of_a_picture((number, look): (usize, usize), build: Build) -> String {
    format!("{}-{}-{}.png", number + 1, look + 1, build.name())
}

fn unfit_in_both(before: &Opened, after: &Opened) -> Option<Unfit> {
    let are_too_high = Builds::where_it_holds(before.is_too_high, after.is_too_high);
    let show_nothing = before.picture.shows_one_color() && after.picture.shows_one_color();
    unfit_of(are_too_high, show_nothing)
}

fn unfit_of(are_too_high: Option<Builds>, show_nothing: bool) -> Option<Unfit> {
    let too_high = are_too_high.map(|build| Unfit {
        build,
        reason: Reason::TooHigh,
    });
    too_high.or(show_nothing.then_some(Unfit {
        build: Builds::Both,
        reason: Reason::OneColor,
    }))
}

fn those_that_meet(parts: Vec<Place>, others: &[Place]) -> Vec<Place> {
    let meets = |part: &Place| others.iter().any(|other| other.overlaps(part));
    parts.into_iter().filter(meets).collect()
}

impl Studio {
    pub fn compare(&mut self, job: &Job) -> Result<Compared, Fault> {
        let mut compared = match (job.screen.before, job.screen.after) {
            (true, true) => self.compare_both(job),
            (true, false) => self.take_alone(job, Build::Before),
            (false, true | false) => self.take_alone(job, Build::After),
        }?;
        let is_whole = compared
            .looks
            .iter()
            .any(|seen| !matches!(seen, Seen::Unfit(_)));
        if !job.screen.hover.0 || !is_whole {
            return Ok(compared);
        }
        match (job.screen.before, job.screen.after) {
            (true, true) => {
                let under = self.hovers_compared(job)?;
                compared.hovers.facts.clone_from(&compared.facts.after);
                compared.hovers.looks = under.looks;
                compared.pointed = under.pointed;
            }
            (false, true) => {
                compared.hovers = self.hovers_alone(job, Build::After)?;
                compared.hovers.name_the_build(Builds::After);
            }
            (true | false, false) => {}
        }
        Ok(compared)
    }

    pub fn visit(&self, job: &Job, build: Build) -> Visit {
        let origin = match build {
            Build::Before => &self.origins.before,
            Build::After => &self.origins.after,
        };
        Visit {
            origin: origin.clone(),
            address: job.screen.address.clone(),
            cookies: job.cookies.clone(),
        }
    }

    fn take_alone(&mut self, job: &Job, build: Build) -> Result<Compared, Fault> {
        let mut compared = Compared::at_rest((job.number, Sides::default()), Vec::new());
        for look in 0..self.looks.len() {
            let (seen, facts) = self.take_one_alone((job, look), build)?;
            compared.looks.push(seen);
            match build {
                Build::Before => compared.facts.before = compared.facts.before.or(facts),
                Build::After => compared.facts.after = compared.facts.after.or(facts),
            }
        }
        Ok(compared)
    }

    fn take_one_alone(
        &mut self,
        (job, look): (&Job, usize),
        build: Build,
    ) -> Result<(Seen, Option<Facts>), Fault> {
        let fault = build.page_fault();
        let unfit = |reason| {
            Seen::Unfit(vec![Unfit {
                build: Builds::of(build),
                reason,
            }])
        };
        let opened = match self.open_at_rest((job, look), build)? {
            Ok(opened) => opened,
            Err(reason) => return Ok((unfit(reason), None)),
        };
        let visit = self.visit(job, build);
        let facts = self.camera.facts(&opened.page, &visit).map_err(&fault)?;
        let seen = if opened.is_too_high {
            unfit(Reason::TooHigh)
        } else if opened.picture.shows_one_color() {
            unfit(Reason::OneColor)
        } else {
            self.keep(&name_of_a_picture((job.number, look), build), &opened.bytes)
                .map_err(|failure| Fault { build, failure })?;
            let differences = match build {
                Build::Before => Vec::new(),
                Build::After => {
                    what_does_not_fit_in(&self.camera.elements(&opened.page).map_err(&fault)?)
                }
            };
            let Size { width, height } = opened.picture.size();
            let whole = Place {
                top: 0,
                left: 0,
                width,
                height,
            };
            Seen::Alone(Alone {
                look: look_of(&whole, &opened.picture, &opened.picture),
                differences,
            })
        };
        self.close(opened.page, build)?;
        Ok((seen, Some(facts)))
    }

    pub fn keep(&self, name: &str, bytes: &[u8]) -> Result<(), Failure> {
        let path = self.pictures.join(name);
        fs::write(&path, bytes).map_err(|cause| Failure::NotKept(path, cause))
    }

    pub fn open(
        &mut self,
        (job, look): (&Job, usize),
        build: Build,
    ) -> Result<Result<Page, Reason>, Fault> {
        let fault = build.page_fault();
        let visit = self.visit(job, build);
        let Some(look) = self.looks.get(look) else {
            return Ok(Err(Reason::NoPicture));
        };
        let page = match self.camera.opened(&visit, look) {
            Err(page::Failure::NoPage(_)) => return Ok(Err(Reason::NoPage)),
            opened => opened.map_err(&fault)?,
        };
        if let Some(reason) = self.camera.status_of(&page).and_then(reason_of_the_status) {
            self.close(page, build)?;
            return Ok(Err(reason));
        }
        Ok(Ok(page))
    }

    pub fn close(&mut self, page: Page, build: Build) -> Result<(), Fault> {
        self.camera.close(page).map_err(build.page_fault())
    }

    fn at_rest(&mut self, pages: Vec<(Build, Page)>, look: usize) -> Result<Vec<Opened>, Fault> {
        let mut restings = Vec::new();
        let mut next = Instant::now();
        for (build, page) in &pages {
            self.camera.rest(page).map_err(build.page_fault())?;
            next = Instant::now() + BETWEEN_PICTURES;
            restings.push(Resting::begun_with(self.take((*build, page), look)?));
        }
        while restings.iter().any(|resting| !resting.is_over()) {
            for (resting, (build, page)) in restings.iter_mut().zip(&pages) {
                let waited = self.camera.wait_until(next);
                waited.map_err(build.page_fault())?;
                if !resting.is_over() {
                    resting.add(self.take((*build, page), look)?);
                }
            }
            next = Instant::now() + BETWEEN_PICTURES;
        }
        let taken = restings.into_iter().map(Resting::picture).zip(pages);
        taken
            .map(|(taken, (build, page))| {
                Ok(Opened {
                    page,
                    picture: Picture::read(&taken.bytes).map_err(build.picture_fault())?,
                    bytes: taken.bytes,
                    is_too_high: taken.is_too_high,
                })
            })
            .collect()
    }

    fn take(&mut self, (build, page): (Build, &Page), look: usize) -> Result<Taken, Fault> {
        let no_look = || page::Failure::Script("there is no such look".to_string());
        let look = self.looks.get(look).ok_or_else(no_look);
        let taken = look.and_then(|look| self.camera.picture(page, look));
        taken.map_err(build.page_fault())
    }

    fn open_at_rest(
        &mut self,
        (job, look): (&Job, usize),
        build: Build,
    ) -> Result<Result<Opened, Reason>, Fault> {
        let page = match self.open((job, look), build)? {
            Ok(page) => page,
            Err(reason) => return Ok(Err(reason)),
        };
        let mut opened = self.at_rest(vec![(build, page)], look)?;
        Ok(opened.pop().ok_or(Reason::NoPicture))
    }

    fn first_load(&mut self, job: &Job, build: Build) -> Result<First, page::Failure> {
        let visit = self.visit(job, build);
        let Some(look) = self.looks.first() else {
            return Ok(First::Unfit(Reason::NoPicture));
        };
        let page = match self.camera.opened(&visit, look) {
            Err(page::Failure::NoPage(_)) => return Ok(First::Unfit(Reason::NoPage)),
            opened => opened?,
        };
        if let Some(reason) = self.camera.status_of(&page).and_then(reason_of_the_status) {
            self.camera.close(page)?;
            return Ok(First::Unfit(reason));
        }
        let mut taken = Vec::new();
        for (number, look) in self.looks.iter().enumerate() {
            if number > 0 {
                self.camera.dress(&page, look)?;
            }
            self.camera.rest(&page)?;
            taken.push(self.camera.picture(&page, look)?);
        }
        let facts = self.camera.facts(&page, &visit)?;
        self.camera.close(page)?;
        Ok(First::Loaded { facts, taken })
    }

    fn compare_both(&mut self, job: &Job) -> Result<Compared, Fault> {
        let before = self.first_load(job, Build::Before);
        let before = before.map_err(Build::Before.page_fault())?;
        let after = self.first_load(job, Build::After);
        let after = after.map_err(Build::After.page_fault())?;
        let mut facts = Sides::default();
        let mut looks = Vec::new();
        match (before, after) {
            (
                First::Loaded {
                    facts: facts_before,
                    taken: before,
                },
                First::Loaded {
                    facts: facts_after,
                    taken: after,
                },
            ) => {
                facts.before = Some(facts_before);
                facts.after = Some(facts_after);
                for (look, (before, after)) in before.into_iter().zip(after).enumerate() {
                    looks.push(self.compare_the_first((job, look), &Sides { before, after })?);
                }
            }
            (before, after) => {
                let unfit = unfit_of_the_loads(&before, &after);
                looks.extend(self.looks.iter().map(|_| Seen::Unfit(unfit.clone())));
            }
        }
        Ok(Compared::at_rest((job.number, facts), looks))
    }

    fn compare_the_first(
        &mut self,
        of: (&Job, usize),
        taken: &Sides<Taken>,
    ) -> Result<Seen, Fault> {
        let Sides { before, after } = taken;
        let are_too_high = Builds::where_it_holds(before.is_too_high, after.is_too_high);
        let first = Picture::read(&before.bytes).map_err(Build::Before.picture_fault())?;
        let is_the_same = before.bytes == after.bytes;
        let other = if is_the_same {
            first.clone()
        } else {
            Picture::read(&after.bytes).map_err(Build::After.picture_fault())?
        };
        let show_nothing = first.shows_one_color() && (is_the_same || other.shows_one_color());
        if let Some(unfit) = unfit_of(are_too_high, show_nothing) {
            return Ok(Seen::Unfit(vec![unfit]));
        }
        if is_the_same || squares_that_differ(&first, &other).is_empty() {
            return Ok(Seen::Same);
        }
        let pictures = Sides {
            before: first,
            after: other,
        };
        self.compare_the_second(of, &pictures)
    }

    fn compare_the_second(
        &mut self,
        of: (&Job, usize),
        firsts: &Sides<Picture>,
    ) -> Result<Seen, Fault> {
        let unfit = |build, reason| Ok(Seen::Unfit(vec![Unfit { build, reason }]));
        let before = match self.open(of, Build::Before)? {
            Ok(page) => page,
            Err(reason) => return unfit(Builds::Before, reason),
        };
        let after = match self.open(of, Build::After)? {
            Ok(page) => page,
            Err(reason) => {
                self.close(before, Build::Before)?;
                return unfit(Builds::After, reason);
            }
        };
        let pages = vec![(Build::Before, before), (Build::After, after)];
        let mut opened = self.at_rest(pages, of.1)?.into_iter();
        let (Some(before), Some(after)) = (opened.next(), opened.next()) else {
            return unfit(Builds::Both, Reason::NoPicture);
        };
        let seen = match unfit_in_both(&before, &after) {
            Some(unfit) => Seen::Unfit(vec![unfit]),
            None => self.confirm(
                of,
                (
                    firsts,
                    &Sides {
                        before: &before,
                        after: &after,
                    },
                ),
            )?,
        };
        self.close(before.page, Build::Before)?;
        self.close(after.page, Build::After)?;
        Ok(seen)
    }

    fn confirm(
        &mut self,
        of: (&Job, usize),
        (firsts, seconds): (&Sides<Picture>, &Sides<&Opened>),
    ) -> Result<Seen, Fault> {
        let (before, after) = (&seconds.before.picture, &seconds.after.picture);
        let at_first = parts_of(
            &squares_that_differ(&firsts.before, &firsts.after),
            Size::around(&firsts.before, &firsts.after),
        );
        let size = Size::around(before, after);
        let squares = squares_that_differ(before, after);
        let parts = those_that_meet(parts_of(&squares, size), &at_first);
        if parts.is_empty() {
            return Ok(Seen::Same);
        }
        let mut unsteady = Squares::new();
        for (build, first, second) in [
            (Build::Before, &firsts.before, before),
            (Build::After, &firsts.after, after),
        ] {
            let own = squares_that_differ(first, second);
            let own = parts_of(&own, Size::around(first, second));
            if !those_that_meet(own, &parts).is_empty() {
                unsteady.extend(self.what_a_third_load_changes((of.0, of.1, second), build)?);
            }
        }
        let squares = squares.difference(&unsteady).copied().collect();
        let parts = those_that_meet(parts_of(&squares, size), &at_first);
        let unsteady = parts_of(&unsteady, size);
        if parts.is_empty() {
            return Ok(Seen::Changed(Changed {
                parts: Vec::new(),
                differences: Vec::new(),
                words: BTreeMap::new(),
                unsteady,
            }));
        }
        self.keep_both(of, seconds)?;
        let elements = self.elements_of(seconds)?;
        let mut differences = differences_between(&elements.before, &elements.after);
        differences.retain(|difference| {
            let counts = |place: &Place| difference.counts_for(place);
            parts.iter().any(counts) || !unsteady.iter().any(counts)
        });
        let parts = parts
            .into_iter()
            .map(|place| Part {
                look: look_of(&what_differs_in(&place, (before, after)), before, after),
                counting: numbers_of_those_that_count(&differences, &place),
                place,
            })
            .collect::<Vec<_>>();
        Ok(Seen::Changed(Changed {
            words: self.places_of_the_words(seconds, (&differences, &parts))?,
            parts,
            differences,
            unsteady,
        }))
    }

    fn keep_both(
        &mut self,
        (job, look): (&Job, usize),
        seconds: &Sides<&Opened>,
    ) -> Result<(), Fault> {
        for (build, opened) in [
            (Build::Before, seconds.before),
            (Build::After, seconds.after),
        ] {
            let name = name_of_a_picture((job.number, look), build);
            self.keep(&name, &opened.bytes)
                .map_err(|failure| Fault { build, failure })?;
        }
        Ok(())
    }

    fn what_a_third_load_changes(
        &mut self,
        (job, look, second): (&Job, usize, &Picture),
        build: Build,
    ) -> Result<Squares, Fault> {
        let Ok(third) = self.open_at_rest((job, look), build)? else {
            return Ok(Squares::new());
        };
        self.camera.close(third.page).map_err(build.page_fault())?;
        Ok(squares_that_differ(second, &third.picture))
    }

    fn elements_of(&mut self, seconds: &Sides<&Opened>) -> Result<Sides<Vec<Element>>, Fault> {
        let before = self.camera.elements(&seconds.before.page);
        let after = self.camera.elements(&seconds.after.page);
        Ok(Sides {
            before: before.map_err(Build::Before.page_fault())?,
            after: after.map_err(Build::After.page_fault())?,
        })
    }

    fn places_of_the_words(
        &mut self,
        seconds: &Sides<&Opened>,
        (differences, parts): (&[Difference], &[Part]),
    ) -> Result<BTreeMap<usize, Sides<Vec<Place>>>, Fault> {
        let mut asked = Sides::<Vec<(usize, Words)>>::default();
        let mut places = BTreeMap::<usize, Sides<Vec<Place>>>::new();
        for (number, difference) in differences.iter().enumerate() {
            if parts.iter().any(|part| part.counting.contains(&number))
                && let Some(words) = words_that_changed(difference)
            {
                places.insert(number, Sides::default());
                asked
                    .before
                    .extend(words.before.into_iter().map(|words| (number, words)));
                asked
                    .after
                    .extend(words.after.into_iter().map(|words| (number, words)));
            }
        }
        let before = self.places_in(&seconds.before.page, asked.before);
        for (number, found) in before.map_err(Build::Before.page_fault())? {
            places.entry(number).or_default().before.extend(found);
        }
        let after = self.places_in(&seconds.after.page, asked.after);
        for (number, found) in after.map_err(Build::After.page_fault())? {
            places.entry(number).or_default().after.extend(found);
        }
        Ok(places)
    }

    fn places_in(
        &mut self,
        page: &Page,
        asked: Vec<(usize, Words)>,
    ) -> Result<Vec<(usize, Vec<Place>)>, page::Failure> {
        let (numbers, words) = asked.into_iter().unzip::<_, _, Vec<_>, Vec<_>>();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let places = self.camera.places(page, &words)?;
        Ok(numbers.into_iter().zip(places).collect())
    }
}

fn reason_of_the_status(status: u32) -> Option<Reason> {
    (status >= FIRST_STATUS_OF_A_FAULT).then_some(Reason::Status { status })
}

fn unfit_of_the_loads(before: &First, after: &First) -> Vec<Unfit> {
    let reason_of = |first: &First| match first {
        First::Unfit(reason) => Some(*reason),
        First::Loaded { .. } => None,
    };
    let (before, after) = (reason_of(before), reason_of(after));
    if before == after {
        let of_both = |reason| Unfit {
            build: Builds::Both,
            reason,
        };
        return before.map(of_both).into_iter().collect();
    }
    let of = |build| move |reason| Unfit { build, reason };
    let before = before.map(of(Builds::Before));
    before
        .into_iter()
        .chain(after.map(of(Builds::After)))
        .collect()
}

fn numbers_of_those_that_count(differences: &[Difference], part: &Place) -> Vec<usize> {
    let numbered = differences.iter().enumerate();
    let counting = numbered.filter(|(_, difference)| difference.counts_for(part));
    counting.map(|(number, _)| number).collect()
}

pub fn texts_of(difference: &Difference) -> Option<Sides<String>> {
    match (
        difference.told.kind,
        &difference.told.before,
        &difference.told.after,
    ) {
        (Kind::Text, Some(Value::Text(before)), Some(Value::Text(after))) => Some(Sides {
            before: before.clone(),
            after: after.clone(),
        }),
        (_, _, _) => None,
    }
}

fn words_that_changed(difference: &Difference) -> Option<Sides<Vec<Words>>> {
    let texts = texts_of(difference)?;
    let elements = Sides {
        before: difference.elements.before?,
        after: difference.elements.after?,
    };
    let mut words = Sides::<Vec<Words>>::default();
    for run in runs_that_changed(&words_of(&texts.before), &words_of(&texts.after)) {
        if !run.before.is_empty() {
            words.before.push(Words {
                element: elements.before,
                from: run.before.start,
                to: run.before.end,
            });
        }
        if !run.after.is_empty() {
            words.after.push(Words {
                element: elements.after,
                from: run.after.start,
                to: run.after.end,
            });
        }
    }
    Some(words)
}

#[cfg(test)]
mod tests {
    use super::Failure;

    #[test]
    fn a_thread_that_stopped_reading_is_told_in_words() {
        let told = Failure::Stopped(Box::new(())).to_string();
        assert_eq!(told, "a thread that reads a picture stopped");
    }
}
