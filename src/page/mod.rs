pub mod questions;

use std::collections::BTreeSet;
use std::fmt;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::elements::{Element, names_of_the_styles};
use crate::engine::base64::bytes_in;
use crate::engine::pipe::{self, Asking, Engine, Inbox, Line, Nothing, Start};
use crate::engine::traffic::Traffic;
use crate::hover::{Change, Middle, Pressable};
use crate::place::Place;
use crate::request::{Cookie, LARGEST_SIDE, Look, Scheme};
use questions::{
    Attach, Capture, Clip, Context, Document, Evaluate, EvaluateToObjects, Evaluated, Feature,
    ForcedState, Group, Held, KeptCookie, KeptCookies, Media, Metrics, Navigate, Navigated,
    NewContext, NewScript, NewTarget, NewWorld, NoParams, Node, NodeOf, Properties, PropertiesOf,
    Session, Shot, Target, TimeOfThePage, Touch, World,
};

const READER: &str = include_str!(concat!(env!("OUT_DIR"), "/reader.js"));

const GROUP_OF_THE_HOVER: &str = "screen-renderer-hover";

const PLACE_OF_THE_WINDOW: (u32, u32) = (200, 200);

const SAME_FOR_BOTH_BUILDS: &str =
    include_str!(concat!(env!("OUT_DIR"), "/same_for_both_builds.js"));

pub fn calling_the_reader(call: &str) -> String {
    format!("{READER}window.reader.{call}")
}

const LONGEST_UNREST: Duration = Duration::from_secs(5);

const LEAST_TIME_OF_A_GRANT: Duration = Duration::from_millis(250);

const TIME_AFTER_A_CHANGE: u32 = 5_000;

const TIME_OF_A_ROUND: u32 = 1_000;

const TIME_OF_A_HOVER: u32 = 1_000;

const MOST_ROUNDS: usize = 10;

const BEFORE_ANOTHER_TRY: Duration = Duration::from_millis(50);

const LONGEST_WAY_TO_AN_APP: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum Failure {
    Engine(pipe::Failure),
    AppGone(String),
    NoPage(String),
    NotAPicture,
    Script(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Engine(cause) => cause.fmt(formatter),
            Self::AppGone(origin) => write!(formatter, "nothing answers at {origin}"),
            Self::NoPage(cause) => write!(formatter, "the answer is no page: {cause}"),
            Self::NotAPicture => formatter.write_str("the engine gave no picture that can be read"),
            Self::Script(cause) => write!(formatter, "a script failed in the page: {cause}"),
        }
    }
}

pub fn answers_at(origin: &str) -> bool {
    let (scheme, authority) = origin.split_once("://").unwrap_or(("http", origin));
    let port = authority
        .rsplit_once(':')
        .map(|(_, port)| port.parse::<u16>());
    let authority = match port {
        Some(Ok(_)) => authority.to_string(),
        Some(Err(_)) | None => {
            format!("{authority}:{}", if scheme == "https" { 443 } else { 80 })
        }
    };
    authority.to_socket_addrs().is_ok_and(|mut places| {
        places.any(|place| TcpStream::connect_timeout(&place, LONGEST_WAY_TO_AN_APP).is_ok())
    })
}

pub struct Visit {
    pub origin: String,
    pub address: String,
    pub cookies: Vec<Cookie>,
}

pub struct Page {
    context: String,
    session: String,
    frame: String,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Taken {
    pub bytes: Vec<u8>,
    pub is_too_high: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Facts {
    pub title: String,
    pub ended_at: Option<String>,
}

pub struct Hovered {
    nodes: Vec<i64>,
}

#[derive(Deserialize)]
struct Stilled {
    height: u32,
    window: u32,
    is_too_high: bool,
}

#[derive(Deserialize)]
struct Measured {
    foot: u32,
    below: bool,
    scrolls: bool,
    earlier_fits: bool,
}

impl Measured {
    fn fits(&self) -> bool {
        !self.below && !self.scrolls
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fitted {
    pub height: u32,
    pub ends_in_it: bool,
}

impl Fitted {
    fn at(height: u32) -> Self {
        Self {
            height,
            ends_in_it: true,
        }
    }
}

fn next_height((least, step): (u32, u32), (height, foot): (u32, u32)) -> Option<u32> {
    let needed = foot.max(height.checked_add(1)?);
    let steps = needed.saturating_sub(least).div_ceil(step);
    let next = steps.checked_mul(step)?.checked_add(least)?;
    (next <= LARGEST_SIDE).then_some(next)
}

fn policy_of(begun_since: Option<&BTreeSet<String>>) -> &'static str {
    if begun_since.is_some() {
        "advance"
    } else {
        "pauseIfNetworkFetchesPending"
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Words {
    pub element: usize,
    pub from: usize,
    pub to: usize,
}

pub struct Settings {
    pub start: Start,
    pub folder: PathBuf,
    pub patience: Duration,
    pub begun_at: u64,
}

pub struct Camera {
    settings: Settings,
    line: Line,
}

impl Camera {
    pub fn started(settings: Settings, inbox: Inbox) -> Result<Self, Failure> {
        let engine = Engine::started(&settings.start, &settings.folder, &inbox);
        let line = Line {
            engine: engine.map_err(Failure::Engine)?,
            inbox,
        };
        let mut camera = Self { settings, line };
        camera.greet()?;
        Ok(camera)
    }

    fn greet(&mut self) -> Result<(), Failure> {
        let failure = match self.ask_the_engine("Browser.getVersion", NoParams {}) {
            Ok(Nothing {}) => return Ok(()),
            Err(Failure::Engine(pipe::Failure::Ended | pipe::Failure::NotTold(_))) => {
                let said = self.line.engine.said();
                Failure::Engine(pipe::Failure::EndedAtItsStart(said))
            }
            Err(failure) => failure,
        };
        self.end()?;
        Err(failure)
    }

    pub fn start_anew(&mut self) -> Result<(), Failure> {
        self.end()?;
        let Settings { start, folder, .. } = &self.settings;
        let engine = Engine::started(start, folder, &self.line.inbox);
        self.line.engine = engine.map_err(Failure::Engine)?;
        self.greet()
    }

    pub fn end(&mut self) -> Result<(), Failure> {
        self.line.engine.end().map_err(Failure::Engine)
    }

    fn asking(&self, method: &str, session: Option<&str>) -> Asking {
        Asking {
            method: method.to_string(),
            session: session.map(str::to_string),
            deadline: Instant::now() + self.settings.patience,
        }
    }

    fn ask_the_engine<Content: DeserializeOwned>(
        &mut self,
        method: &str,
        params: impl Serialize,
    ) -> Result<Content, Failure> {
        let asking = self.asking(method, None);
        self.line.ask(&asking, params).map_err(Failure::Engine)
    }

    fn ask<Content: DeserializeOwned>(
        &mut self,
        page: &Page,
        (method, params): (&str, impl Serialize),
    ) -> Result<Content, Failure> {
        let asking = self.asking(method, Some(&page.session));
        self.line.ask(&asking, params).map_err(Failure::Engine)
    }

    fn tell(&mut self, page: &Page, told: (&str, impl Serialize)) -> Result<(), Failure> {
        self.ask(page, told).map(|Nothing {}| ())
    }

    fn traffic(&mut self, page: &Page) -> &mut Traffic {
        self.line.engine.traffic_of(&page.session)
    }

    pub fn opened(&mut self, visit: &Visit, window: (&Look, u32)) -> Result<Page, Failure> {
        let new = NewContext {
            dispose_on_detach: true,
        };
        let context = self.ask_the_engine::<Context>("Target.createBrowserContext", new)?;
        let (left, top) = PLACE_OF_THE_WINDOW;
        let new = NewTarget {
            url: "about:blank".to_string(),
            browser_context_id: context.browser_context_id.clone(),
            left,
            top,
        };
        let Target { target_id } = self.ask_the_engine("Target.createTarget", new)?;
        let attach = Attach {
            target_id,
            flatten: true,
        };
        let Session { session_id } = self.ask_the_engine("Target.attachToTarget", attach)?;
        let mut page = Page {
            context: context.browser_context_id,
            session: session_id,
            frame: String::new(),
        };
        self.prepare(&page, visit)?;
        self.dress(&page, window)?;
        match self.load(&mut page, visit) {
            Err(Failure::NoPage(cause)) => {
                self.close(page)?;
                Err(Failure::NoPage(cause))
            }
            Err(failure) => Err(failure),
            Ok(()) => Ok(page),
        }
    }

    fn prepare(&mut self, page: &Page, visit: &Visit) -> Result<(), Failure> {
        self.tell(page, ("Page.enable", NoParams {}))?;
        self.tell(page, ("Network.enable", NoParams {}))?;
        let source = format!(
            "{{ const startOfTheRun = {}; {SAME_FOR_BOTH_BUILDS} }}",
            self.settings.begun_at
        );
        let script = (
            "Page.addScriptToEvaluateOnNewDocument",
            NewScript { source },
        );
        self.ask::<Nothing>(page, script)?;
        self.hold_the_time(page)?;
        let kept = |cookie: &Cookie| KeptCookie {
            name: cookie.name.clone(),
            value: cookie.value.clone(),
            url: visit.origin.clone(),
        };
        let cookies = visit.cookies.iter().map(kept).collect();
        self.tell(page, ("Network.setCookies", KeptCookies { cookies }))
    }

    pub fn heighten(&mut self, page: &Page, (look, height): (&Look, u32)) -> Result<(), Failure> {
        let metrics = Metrics {
            width: look.width,
            height,
            device_scale_factor: 1,
            mobile: false,
        };
        self.tell(page, ("Emulation.setDeviceMetricsOverride", metrics))
    }

    pub fn dress(&mut self, page: &Page, (look, height): (&Look, u32)) -> Result<(), Failure> {
        self.heighten(page, (look, height))?;
        let touch = Touch {
            enabled: look.touch,
            max_touch_points: 1,
        };
        self.tell(page, ("Emulation.setTouchEmulationEnabled", touch))?;
        let scheme = Feature {
            name: "prefers-color-scheme".to_string(),
            value: match look.scheme {
                Scheme::Light => "light".to_string(),
                Scheme::Dark => "dark".to_string(),
            },
        };
        let features = vec![scheme];
        self.tell(page, ("Emulation.setEmulatedMedia", Media { features }))?;
        if self.traffic(page).loaded {
            self.grant(page, (TIME_AFTER_A_CHANGE, None))?;
        }
        Ok(())
    }

    fn load(&mut self, page: &mut Page, visit: &Visit) -> Result<(), Failure> {
        let deadline = Instant::now() + self.settings.patience;
        let navigate = Navigate {
            url: format!("{}{}", visit.origin, visit.address),
        };
        let navigated = self.ask::<Navigated>(page, ("Page.navigate", navigate))?;
        if let Some(cause) = navigated.error_text {
            return Err(if answers_at(&visit.origin) {
                Failure::NoPage(cause)
            } else {
                Failure::AppGone(visit.origin.clone())
            });
        }
        page.frame = navigated.frame_id;
        self.grant(page, (TIME_AFTER_A_CHANGE, None))?;
        while !self.traffic(page).loaded {
            self.line.hear_until(deadline).map_err(Failure::Engine)?;
        }
        Ok(())
    }

    pub fn status_of(&mut self, page: &Page) -> Option<u32> {
        let frame = page.frame.clone();
        self.traffic(page).status_of(&frame)
    }

    fn world(&mut self, page: &Page) -> Result<i64, Failure> {
        if let Some(kept) = self.traffic(page).world() {
            return Ok(kept);
        }
        let world = NewWorld {
            frame_id: page.frame.clone(),
            world_name: "screen-renderer".to_string(),
        };
        let world = self.ask::<World>(page, ("Page.createIsolatedWorld", world))?;
        self.traffic(page)
            .keep_the_world(world.execution_context_id);
        Ok(world.execution_context_id)
    }

    fn held<Content: DeserializeOwned>(
        &mut self,
        page: &Page,
        (call, evaluate): (&str, impl Serialize),
    ) -> Result<Held<Content>, Failure> {
        let evaluated = self.ask::<Evaluated<Content>>(page, ("Runtime.evaluate", evaluate))?;
        if let Some(exception) = evaluated.exception_details {
            let thrown = exception.exception.and_then(|thrown| thrown.description);
            return Err(Failure::Script(thrown.unwrap_or(exception.text)));
        }
        let held = evaluated.result;
        held.ok_or_else(|| Failure::Script(format!("`{call}` gave nothing")))
    }

    fn evaluated<Content: DeserializeOwned>(
        &mut self,
        page: &Page,
        call: &str,
    ) -> Result<Content, Failure> {
        let evaluate = Evaluate {
            expression: calling_the_reader(call),
            context_id: self.world(page)?,
            await_promise: true,
            return_by_value: true,
        };
        let value = self.held::<Content>(page, (call, evaluate))?.value;
        value.ok_or_else(|| Failure::Script(format!("`{call}` gave nothing")))
    }

    fn elements_given_by(&mut self, page: &Page, call: &str) -> Result<Vec<String>, Failure> {
        let evaluate = EvaluateToObjects {
            expression: calling_the_reader(call),
            context_id: self.world(page)?,
            object_group: GROUP_OF_THE_HOVER.to_string(),
        };
        let held = self.held::<Nothing>(page, (call, evaluate))?;
        let object_id = held
            .object_id
            .ok_or_else(|| Failure::Script(format!("`{call}` gave nothing")))?;
        let asked = Properties {
            object_id,
            own_properties: true,
        };
        let PropertiesOf { result } = self.ask(page, ("Runtime.getProperties", asked))?;
        let objects = result.into_iter().filter_map(|property| property.value);
        let elements = objects.filter(|object| object.subtype.as_deref() == Some("node"));
        Ok(elements.filter_map(|element| element.object_id).collect())
    }

    fn hold_the_time(&mut self, page: &Page) -> Result<(), Failure> {
        let held = TimeOfThePage {
            policy: "pause".to_string(),
            budget: None,
        };
        self.tell(page, ("Emulation.setVirtualTimePolicy", held))
    }

    fn grant(
        &mut self,
        page: &Page,
        (milliseconds, begun_since): (u32, Option<&BTreeSet<String>>),
    ) -> Result<(), Failure> {
        let granted = TimeOfThePage {
            policy: policy_of(begun_since).to_string(),
            budget: Some(milliseconds),
        };
        self.traffic(page).grant(Instant::now());
        self.tell(page, ("Emulation.setVirtualTimePolicy", granted))
    }

    fn spent(&mut self, page: &Page, limit: Instant) -> Result<bool, Failure> {
        let limit = limit.max(Instant::now() + LEAST_TIME_OF_A_GRANT);
        let mut spent = true;
        while !self.traffic(page).has_spent_the_grant() {
            match self.line.hear_until(limit) {
                Ok(_) => {}
                Err(pipe::Failure::Late) => {
                    self.hold_the_time(page)?;
                    spent = false;
                    break;
                }
                Err(failure) => return Err(Failure::Engine(failure)),
            }
        }
        self.traffic(page).close_the_grant();
        Ok(spent)
    }

    pub fn rest(&mut self, page: &Page) -> Result<(), Failure> {
        let granted_at = self.traffic(page).granted_at();
        if granted_at.is_none() {
            self.grant(page, (TIME_AFTER_A_CHANGE, None))?;
        }
        let limit = granted_at.unwrap_or_else(Instant::now) + LONGEST_UNREST;
        if self.spent(page, limit)? {
            self.rounds(page, (limit, None))?;
        }
        Ok(())
    }

    fn rounds(
        &mut self,
        page: &Page,
        (limit, begun_since): (Instant, Option<&BTreeSet<String>>),
    ) -> Result<(), Failure> {
        for _ in 0..MOST_ROUNDS {
            match self.round(page, (limit, begun_since)) {
                Ok(true) => {}
                Ok(false) => return Ok(()),
                Err(Failure::Engine(pipe::Failure::Refused(_)) | Failure::Script(_))
                    if Instant::now() < limit =>
                {
                    let moment = Instant::now() + BEFORE_ANOTHER_TRY;
                    self.wait_until(moment)?;
                }
                Err(failure) => return Err(failure),
            }
        }
        Ok(())
    }

    fn round(
        &mut self,
        page: &Page,
        (limit, begun_since): (Instant, Option<&BTreeSet<String>>),
    ) -> Result<bool, Failure> {
        self.evaluated::<bool>(page, "beginARound()")?;
        self.grant(page, (TIME_OF_A_ROUND, begun_since))?;
        let spent = self.spent(page, limit)?;
        if let Some(open) = begun_since {
            self.wait_for_the_requests(page, (open, limit))?;
        }
        let changed = self.evaluated::<u32>(page, "changesOfTheRound()")? > 0;
        Ok(spent && changed)
    }

    pub fn fitted(&mut self, page: &Page, (look, from): (&Look, u32)) -> Result<Fitted, Failure> {
        let Some(step) = look.grows else {
            return Ok(Fitted::at(look.height));
        };
        let mut height = from;
        let mut measured = self.evaluated::<Measured>(page, "measure(true)")?;
        loop {
            if measured.fits() {
                return Ok(Fitted::at(height));
            }
            let Some(next) = next_height((look.height, step), (height, measured.foot)) else {
                return Ok(Fitted {
                    height,
                    ends_in_it: false,
                });
            };
            self.heighten(page, (look, next))?;
            self.rest(page)?;
            let after = self.evaluated::<Measured>(page, "measure(false)")?;
            if after.earlier_fits && !measured.scrolls {
                self.heighten(page, (look, height))?;
                self.rest(page)?;
                return Ok(Fitted::at(height));
            }
            (height, measured) = (next, after);
        }
    }

    fn wait_for_the_requests(
        &mut self,
        page: &Page,
        (open, limit): (&BTreeSet<String>, Instant),
    ) -> Result<(), Failure> {
        while !self.traffic(page).has_ended_each_begun_since(open) {
            match self.line.hear_until(limit) {
                Ok(_) => {}
                Err(pipe::Failure::Late) => return Ok(()),
                Err(failure) => return Err(Failure::Engine(failure)),
            }
        }
        Ok(())
    }

    pub fn picture(&mut self, page: &Page, look: &Look) -> Result<Taken, Failure> {
        let stilled = self.evaluated::<Stilled>(page, "still()")?;
        let height = if look.grows.is_some() {
            stilled.window
        } else {
            stilled.height
        };
        let capture = Capture {
            format: "png".to_string(),
            optimize_for_speed: true,
            clip: Clip {
                x: 0,
                y: 0,
                width: look.width,
                height,
                scale: 1,
            },
        };
        let Shot { data } = self.ask(page, ("Page.captureScreenshot", capture))?;
        Ok(Taken {
            bytes: bytes_in(&data).ok_or(Failure::NotAPicture)?,
            is_too_high: stilled.is_too_high,
        })
    }

    pub fn wait_until(&mut self, moment: Instant) -> Result<(), Failure> {
        self.line.wait_until(moment).map_err(Failure::Engine)
    }

    pub fn facts(&mut self, page: &Page, visit: &Visit) -> Result<Facts, Failure> {
        let address = serde_json::to_string(&visit.address);
        let address = address.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("facts({address})"))
    }

    pub fn elements(&mut self, page: &Page) -> Result<Vec<Element>, Failure> {
        let names = serde_json::to_string(&names_of_the_styles());
        let names = names.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("elements({names})"))
    }

    pub fn places(&mut self, page: &Page, words: &[Words]) -> Result<Vec<Vec<Place>>, Failure> {
        let words = serde_json::to_string(words);
        let words = words.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("places({words})"))
    }

    pub fn pressable(&mut self, page: &Page) -> Result<Vec<Pressable>, Failure> {
        let names = serde_json::to_string(&names_of_the_styles());
        let names = names.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("pressable({names})"))
    }

    pub fn elements_of_the_pressable(
        &mut self,
        page: &Page,
    ) -> Result<Vec<Option<usize>>, Failure> {
        self.evaluated(page, "elementsOfThePressable()")
    }

    pub fn middle_of(&mut self, page: &Page, pressable: usize) -> Result<Middle, Failure> {
        self.evaluated(page, &format!("isCovered({pressable})"))
    }

    pub fn styles_of(&mut self, page: &Page, pressable: usize) -> Result<Vec<String>, Failure> {
        let names = serde_json::to_string(&names_of_the_styles());
        let names = names.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("stylesOf({pressable}, {names})"))
    }

    pub fn hold_the_rest(&mut self, page: &Page, names: &[String]) -> Result<(), Failure> {
        self.tell(page, ("DOM.enable", NoParams {}))?;
        self.tell(page, ("CSS.enable", NoParams {}))?;
        self.tell(page, ("DOM.getDocument", Document { depth: 0 }))?;
        let names = serde_json::to_string(names);
        let names = names.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated::<bool>(page, &format!("holdTheRest({names})"))
            .map(|_| ())
    }

    pub fn hover(&mut self, page: &Page, pressable: usize) -> Result<Hovered, Failure> {
        let open = self.traffic(page).open();
        let elements = self.elements_given_by(page, &format!("chainToHover({pressable})"))?;
        let mut nodes = Vec::new();
        for object_id in elements {
            let Node { node_id } = self.ask(page, ("DOM.requestNode", NodeOf { object_id }))?;
            nodes.push(node_id);
        }
        let group = Group {
            object_group: GROUP_OF_THE_HOVER.to_string(),
        };
        self.tell(page, ("Runtime.releaseObjectGroup", group))?;
        let hovered = Hovered { nodes };
        self.force(page, (&hovered, &["hover"]))?;
        self.settled(page, ("enter()", &open))?;
        Ok(hovered)
    }

    pub fn end_the_hover(&mut self, page: &Page, hovered: &Hovered) -> Result<(), Failure> {
        let open = self.traffic(page).open();
        self.force(page, (hovered, &[]))?;
        self.settled(page, ("leave()", &open))
    }

    fn force(
        &mut self,
        page: &Page,
        (hovered, classes): (&Hovered, &[&str]),
    ) -> Result<(), Failure> {
        for node_id in hovered.nodes.iter().copied() {
            let forced = ForcedState {
                node_id,
                forced_pseudo_classes: classes.iter().map(ToString::to_string).collect(),
            };
            self.tell(page, ("CSS.forcePseudoState", forced))?;
        }
        Ok(())
    }

    fn settled(
        &mut self,
        page: &Page,
        (call, open): (&str, &BTreeSet<String>),
    ) -> Result<(), Failure> {
        let limit = Instant::now() + LONGEST_UNREST;
        self.evaluated::<bool>(page, call)?;
        self.grant(page, (TIME_OF_A_HOVER, Some(open)))?;
        let spent = self.spent(page, limit)?;
        self.wait_for_the_requests(page, (open, limit))?;
        if spent {
            self.rounds(page, (limit, Some(open)))?;
        }
        Ok(())
    }

    pub fn changes_under(&mut self, page: &Page, pressable: usize) -> Result<Vec<Change>, Failure> {
        self.evaluated(page, &format!("changesUnder({pressable})"))
    }

    pub fn differs_from_the_rest(&mut self, page: &Page) -> Result<bool, Failure> {
        self.evaluated(page, "differsFromTheRest()")
    }

    pub fn close(&mut self, page: Page) -> Result<(), Failure> {
        self.line.engine.forget(&page.session);
        let context = Context {
            browser_context_id: page.context,
        };
        let closed = self.ask_the_engine::<Nothing>("Target.disposeBrowserContext", context);
        closed.map(|Nothing {}| ())
    }
}

#[cfg(test)]
mod tests {
    use super::{next_height, policy_of};
    use std::collections::BTreeSet;

    #[test]
    fn the_next_height_is_the_lowest_whole_step_that_holds_the_foot() {
        let grows = (768, 512);
        assert_eq!(next_height(grows, (768, 2000)), Some(2304));
        assert_eq!(next_height(grows, (768, 1280)), Some(1280));
        assert_eq!(next_height(grows, (768, 1281)), Some(1792));
        assert_eq!(next_height(grows, (1280, 0)), Some(1792));
        assert_eq!(next_height(grows, (15_616, 16_100)), Some(16_128));
    }

    #[test]
    fn no_height_is_next_above_the_largest_side() {
        assert_eq!(next_height((768, 512), (768, 20_000)), None);
        assert_eq!(next_height((768, 512), (16_128, 0)), None);
        assert_eq!(next_height((16_383, 1), (16_383, 0)), Some(16_384));
        assert_eq!(next_height((16_384, 1), (16_384, 0)), None);
        assert_eq!(next_height((1, 1), (u32::MAX, 0)), None);
    }

    #[test]
    fn the_time_stands_still_for_requests_except_during_a_hover() {
        assert_eq!(policy_of(None), "pauseIfNetworkFetchesPending");
        assert_eq!(policy_of(Some(&BTreeSet::new())), "advance");
    }
}
