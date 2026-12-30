use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::mem;
use std::path::PathBuf;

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
use crate::words::{runs_that_changed, words_of};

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
    pub heights: Vec<u32>,
    pub second_loads: Vec<SecondLoad>,
}

pub struct Opened {
    pub page: Page,
    pub picture: Picture,
    pub bytes: Vec<u8>,
    pub is_too_high: bool,
}

impl Opened {
    pub fn taken(&self) -> Taken {
        Taken {
            bytes: self.bytes.clone(),
            is_too_high: self.is_too_high,
        }
    }
}

pub struct SecondLoad {
    pub look: usize,
    pub opened: Sides<Opened>,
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

pub fn look_of_the_whole(picture: &Picture) -> String {
    let Size { width, height } = picture.size();
    let whole = Place {
        top: 0,
        left: 0,
        width,
        height,
    };
    look_of(&whole, picture, picture)
}

pub fn explained(
    (before, after): (&Picture, &Picture),
    elements: &Sides<Vec<Element>>,
    (places, unsteady): (Vec<Place>, &[Place]),
) -> (Vec<Part>, Vec<Difference>) {
    let mut differences = differences_between(&elements.before, &elements.after);
    differences.retain(|difference| {
        let counts = |place: &Place| difference.counts_for(place);
        places.iter().any(counts) || !unsteady.iter().any(counts)
    });
    let parts = places.into_iter().map(|place| Part {
        look: look_of(&what_differs_in(&place, (before, after)), before, after),
        counting: numbers_of_those_that_count(&differences, &place),
        place,
    });
    let parts = parts.collect();
    (parts, differences)
}

fn those_that_meet(parts: Vec<Place>, others: &[Place]) -> Vec<Place> {
    let meets = |part: &Place| others.iter().any(|other| other.overlaps(part));
    parts.into_iter().filter(meets).collect()
}

impl Studio {
    pub fn begin(&mut self) {
        self.heights = self.looks.iter().map(|look| look.height).collect();
        self.second_loads.clear();
    }

    pub fn height_in(&self, look: usize) -> u32 {
        let height = self.heights.get(look).copied();
        height
            .or_else(|| self.looks.get(look).map(|look| look.height))
            .unwrap_or_default()
    }

    pub fn compare(&mut self, job: &Job) -> Result<Compared, Fault> {
        self.begin();
        let mut compared = match (job.screen.before, job.screen.after) {
            (true, true) => self.compare_both(job),
            (true, false) => self.take_alone(job, Build::Before),
            (false, true | false) => self.take_alone(job, Build::After),
        }?;
        let is_whole = compared
            .looks
            .iter()
            .any(|seen| !matches!(seen, Seen::Unfit(_)));
        if job.screen.hover.0 && is_whole {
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
        }
        for left in mem::take(&mut self.second_loads) {
            self.close(left.opened.before.page, Build::Before)?;
            self.close(left.opened.after.page, Build::After)?;
        }
        Ok(compared)
    }

    pub fn second_load_in(&mut self, look: usize) -> Option<Sides<Opened>> {
        let at = self
            .second_loads
            .iter()
            .position(|kept| kept.look == look)?;
        Some(self.second_loads.remove(at).opened)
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
            Seen::Alone(Alone {
                look: look_of_the_whole(&opened.picture),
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
        let height = self.height_in(look);
        let Some(look) = self.looks.get(look) else {
            return Ok(Err(Reason::NoPicture));
        };
        let page = match self.camera.opened(&visit, (look, height)) {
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

    pub fn rested(&mut self, pages: &[(Build, &Page)], look: usize) -> Result<Vec<bool>, Fault> {
        let from = self.height_in(look);
        let Some(dressed) = self.looks.get(look).cloned() else {
            return Ok(Vec::new());
        };
        let mut fitted = Vec::new();
        for (build, page) in pages {
            self.camera.rest(page).map_err(build.page_fault())?;
            let fit = self.camera.fitted(page, (&dressed, from));
            fitted.push(fit.map_err(build.page_fault())?);
        }
        let ending = fitted.iter().filter(|fit| fit.ends_in_it);
        let Some(height) = ending.map(|fit| fit.height).max() else {
            return Ok(pages.iter().map(|_| true).collect());
        };
        for ((build, page), fit) in pages.iter().zip(&fitted) {
            if fit.ends_in_it && fit.height < height {
                let lower = self.camera.heighten(page, (&dressed, height));
                lower
                    .and_then(|()| self.camera.rest(page))
                    .map_err(build.page_fault())?;
            }
        }
        if let Some(kept) = self.heights.get_mut(look) {
            *kept = height;
        }
        Ok(fitted.iter().map(|fit| !fit.ends_in_it).collect())
    }

    fn at_rest(&mut self, pages: Vec<(Build, Page)>, look: usize) -> Result<Vec<Opened>, Fault> {
        let shown = pages.iter().map(|(build, page)| (*build, page));
        let too_high = self.rested(&shown.collect::<Vec<_>>(), look)?;
        let mut opened = Vec::new();
        for ((build, page), too_high) in pages.into_iter().zip(too_high) {
            let taken = self.take((build, &page), (look, too_high))?;
            opened.push(Opened {
                picture: Picture::read(&taken.bytes).map_err(build.picture_fault())?,
                page,
                bytes: taken.bytes,
                is_too_high: taken.is_too_high,
            });
        }
        Ok(opened)
    }

    fn take(
        &mut self,
        (build, page): (Build, &Page),
        (look, too_high): (usize, bool),
    ) -> Result<Taken, Fault> {
        let no_look = || page::Failure::Script("there is no such look".to_string());
        let look = self.looks.get(look).ok_or_else(no_look);
        let taken = look.and_then(|look| self.camera.picture(page, look));
        let taken = taken.map_err(build.page_fault())?;
        Ok(Taken {
            is_too_high: taken.is_too_high || too_high,
            ..taken
        })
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

    fn reason_of(
        &mut self,
        opened: Result<Page, Reason>,
        build: Build,
    ) -> Result<Option<Reason>, Fault> {
        match opened {
            Ok(page) => self.close(page, build).map(|()| None),
            Err(reason) => Ok(Some(reason)),
        }
    }

    fn dressed_in(&mut self, pages: &Sides<Page>, look: usize) -> Result<(), Fault> {
        let height = self.height_in(look);
        let Some(dressed) = self.looks.get(look).cloned() else {
            return Ok(());
        };
        for (build, page) in [(Build::Before, &pages.before), (Build::After, &pages.after)] {
            let window = (&dressed, height);
            self.camera
                .dress(page, window)
                .map_err(build.page_fault())?;
        }
        Ok(())
    }

    fn first_pictures(&mut self, pages: &Sides<Page>) -> Result<Vec<Sides<Taken>>, Fault> {
        let mut taken = Vec::new();
        for look in 0..self.looks.len() {
            if look > 0 {
                self.dressed_in(pages, look)?;
            }
            let shown = [(Build::Before, &pages.before), (Build::After, &pages.after)];
            let too_high = self.rested(&shown, look)?;
            let too_high = |build: usize| too_high.get(build).copied().unwrap_or_default();
            taken.push(Sides {
                before: self.take(shown[0], (look, too_high(0)))?,
                after: self.take(shown[1], (look, too_high(1)))?,
            });
        }
        Ok(taken)
    }

    fn compare_both(&mut self, job: &Job) -> Result<Compared, Fault> {
        let before = self.open((job, 0), Build::Before)?;
        let after = self.open((job, 0), Build::After)?;
        let pages = match (before, after) {
            (Ok(before), Ok(after)) => Sides { before, after },
            (before, after) => {
                let before = self.reason_of(before, Build::Before)?;
                let after = self.reason_of(after, Build::After)?;
                let unfit = unfit_of_the_loads(before, after);
                let looks = self.looks.iter().map(|_| Seen::Unfit(unfit.clone()));
                return Ok(Compared::at_rest(
                    (job.number, Sides::default()),
                    looks.collect(),
                ));
            }
        };
        let taken = self.first_pictures(&pages)?;
        let mut facts = Sides::default();
        for (build, page, kept) in [
            (Build::Before, &pages.before, &mut facts.before),
            (Build::After, &pages.after, &mut facts.after),
        ] {
            let visit = self.visit(job, build);
            *kept = Some(
                self.camera
                    .facts(page, &visit)
                    .map_err(build.page_fault())?,
            );
        }
        self.close(pages.before, Build::Before)?;
        self.close(pages.after, Build::After)?;
        let mut looks = Vec::new();
        for (look, taken) in taken.iter().enumerate() {
            looks.push(self.compare_the_first((job, look), taken)?);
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
        let (job, look) = of;
        let is_hovered = self.looks.get(look).is_some_and(|look| !look.touch);
        if job.screen.hover.0 && is_hovered && !matches!(seen, Seen::Unfit(_)) {
            let opened = Sides { before, after };
            self.second_loads.push(SecondLoad { look, opened });
        } else {
            self.close(before.page, Build::Before)?;
            self.close(after.page, Build::After)?;
        }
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
        let (parts, differences) = explained((before, after), &elements, (parts, &unsteady));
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

fn unfit_of_the_loads(before: Option<Reason>, after: Option<Reason>) -> Vec<Unfit> {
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
