mod questions;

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
use crate::hover::{Middle, Pressable};
use crate::place::Place;
use crate::request::{Cookie, Look, Scheme};
use questions::{
    Attach, Capture, Clip, Context, Evaluate, Evaluated, Feature, KeptCookie, KeptCookies, Media,
    Metrics, MouseMoved, Navigate, Navigated, NewContext, NewScript, NewTarget, NewWorld, NoParams,
    Session, Shot, Target, Touch, World,
};

const READER: &str = include_str!("reader.js");

const OFF_THE_PAGE: (f64, f64) = (-1.0, -1.0);

const SAME_FOR_BOTH_BUILDS: &str = include_str!("same_for_both_builds.js");

const LONGEST_UNREST: Duration = Duration::from_secs(5);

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

fn probe_variant() -> String {
    std::env::var("SCREEN_RENDERER_PROBE").unwrap_or_default()
}

fn probe(step: &str) {
    if probe_variant().is_empty() {
        return;
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let now = now.map_or(0, |since| since.as_millis());
    eprintln!("probe {now} {step}");
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbeWindow {
    window_id: i64,
    bounds: ProbeBounds,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbeBounds {
    left: Option<i64>,
    top: Option<i64>,
    width: Option<i64>,
    height: Option<i64>,
}

fn told_window(window: &Result<ProbeWindow, Failure>) -> String {
    match window {
        Ok(ProbeWindow { window_id, bounds }) => format!(
            "{window_id} {:?} {:?} {:?} {:?}",
            bounds.left, bounds.top, bounds.width, bounds.height
        ),
        Err(failure) => format!("{failure}"),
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

#[derive(Deserialize)]
struct Stilled {
    height: u32,
    is_too_high: bool,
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

    pub fn opened(&mut self, visit: &Visit, look: &Look) -> Result<Page, Failure> {
        let new = NewContext {
            dispose_on_detach: true,
        };
        let context = self.ask_the_engine::<Context>("Target.createBrowserContext", new)?;
        let variant = probe_variant();
        let new = if variant == "create" {
            serde_json::json!({ "url": "about:blank", "browserContextId": context.browser_context_id.clone(), "left": 200, "top": 200 })
        } else {
            serde_json::to_value(NewTarget {
                url: "about:blank".to_string(),
                browser_context_id: context.browser_context_id.clone(),
            })
            .unwrap_or_default()
        };
        let Target { target_id } = self.ask_the_engine("Target.createTarget", new)?;
        probe("created");
        if !variant.is_empty() {
            let window = self.ask_the_engine::<ProbeWindow>(
                "Browser.getWindowForTarget",
                serde_json::json!({ "targetId": target_id.clone() }),
            );
            probe(&format!("window {}", told_window(&window)));
            if variant == "bounds"
                && let Ok(found) = &window
            {
                let moved = self
                    .ask_the_engine::<Nothing>(
                        "Browser.setWindowBounds",
                        serde_json::json!({ "windowId": found.window_id, "bounds": { "left": 200, "top": 200 } }),
                    )
                    .map(|Nothing {}| ());
                probe(&format!("moved {moved:?}"));
                let window = self.ask_the_engine::<ProbeWindow>(
                    "Browser.getWindowForTarget",
                    serde_json::json!({ "targetId": target_id.clone() }),
                );
                probe(&format!("window after {}", told_window(&window)));
            }
        }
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
        if variant == "ignore" {
            let ignored = self
                .ask::<Nothing>(
                    &page,
                    (
                        "Input.setIgnoreInputEvents",
                        serde_json::json!({ "ignore": true }),
                    ),
                )
                .map(|Nothing {}| ());
            probe(&format!("ignored {ignored:?}"));
        }
        self.dress(&page, look)?;
        if variant == "blank" {
            self.point_off_the_page(&page)?;
        }
        probe("loading");
        let loaded = self.load(&mut page, visit);
        probe("loaded");
        match loaded {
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
        let source = format!("{SAME_FOR_BOTH_BUILDS}({})", self.settings.begun_at);
        let script = (
            "Page.addScriptToEvaluateOnNewDocument",
            NewScript { source },
        );
        self.ask::<Nothing>(page, script)?;
        let kept = |cookie: &Cookie| KeptCookie {
            name: cookie.name.clone(),
            value: cookie.value.clone(),
            url: visit.origin.clone(),
        };
        let cookies = visit.cookies.iter().map(kept).collect();
        self.tell(page, ("Network.setCookies", KeptCookies { cookies }))
    }

    pub fn dress(&mut self, page: &Page, look: &Look) -> Result<(), Failure> {
        let metrics = Metrics {
            width: look.width,
            height: look.height,
            device_scale_factor: 1,
            mobile: false,
        };
        probe("dress");
        if probe_variant() == "position" {
            self.tell(
                page,
                (
                    "Emulation.setDeviceMetricsOverride",
                    serde_json::json!({ "width": metrics.width, "height": metrics.height, "deviceScaleFactor": 1, "mobile": false, "positionX": 200, "positionY": 200, "screenWidth": 4000, "screenHeight": 4000 }),
                ),
            )?;
        } else {
            self.tell(page, ("Emulation.setDeviceMetricsOverride", metrics))?;
        }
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
        self.tell(page, ("Emulation.setEmulatedMedia", Media { features }))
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
        while !self.traffic(page).loaded {
            self.line.hear_until(deadline).map_err(Failure::Engine)?;
        }
        Ok(())
    }

    pub fn status_of(&mut self, page: &Page) -> Option<u32> {
        let frame = page.frame.clone();
        self.traffic(page).status_of(&frame)
    }

    fn evaluated<Content: DeserializeOwned>(
        &mut self,
        page: &Page,
        call: &str,
    ) -> Result<Content, Failure> {
        let world = NewWorld {
            frame_id: page.frame.clone(),
            world_name: "screen-renderer".to_string(),
        };
        let world = self.ask::<World>(page, ("Page.createIsolatedWorld", world))?;
        let evaluate = Evaluate {
            expression: format!("{}.{call}", READER.trim_end()),
            context_id: world.execution_context_id,
            await_promise: true,
            return_by_value: true,
        };
        let evaluated = self.ask::<Evaluated<Content>>(page, ("Runtime.evaluate", evaluate))?;
        if let Some(exception) = evaluated.exception_details {
            let thrown = exception.exception.and_then(|thrown| thrown.description);
            return Err(Failure::Script(thrown.unwrap_or(exception.text)));
        }
        let value = evaluated.result.and_then(|held| held.value);
        value.ok_or_else(|| Failure::Script(format!("`{call}` gave nothing")))
    }

    pub fn rest(&mut self, page: &Page) -> Result<(), Failure> {
        let limit = Instant::now() + LONGEST_UNREST;
        loop {
            let left = limit.saturating_duration_since(Instant::now()).as_millis();
            match self.evaluated::<bool>(page, &format!("rest({left})")) {
                Ok(_) if self.traffic(page).is_quiet() || Instant::now() >= limit => return Ok(()),
                Ok(_) => self.wait_for_the_requests(page, limit)?,
                Err(Failure::Engine(pipe::Failure::Refused(_)) | Failure::Script(_))
                    if Instant::now() < limit =>
                {
                    let moment = Instant::now() + BEFORE_ANOTHER_TRY;
                    self.wait_until(moment)?;
                }
                Err(failure) => return Err(failure),
            }
        }
    }

    fn wait_for_the_requests(&mut self, page: &Page, limit: Instant) -> Result<(), Failure> {
        while !self.traffic(page).is_quiet() {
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
        let capture = Capture {
            format: "png".to_string(),
            optimize_for_speed: true,
            clip: Clip {
                x: 0,
                y: 0,
                width: look.width,
                height: stilled.height,
                scale: 1,
            },
        };
        probe("picture");
        let Shot { data } = self.ask(page, ("Page.captureScreenshot", capture))?;
        probe("pictured");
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
        self.evaluated(page, &format!("middleOf({pressable})"))
    }

    pub fn styles_of(&mut self, page: &Page, pressable: usize) -> Result<Vec<String>, Failure> {
        let names = serde_json::to_string(&names_of_the_styles());
        let names = names.map_err(|cause| Failure::Script(cause.to_string()))?;
        self.evaluated(page, &format!("stylesOf({pressable}, {names})"))
    }

    pub fn point_at(&mut self, page: &Page, (x, y): (f64, f64)) -> Result<(), Failure> {
        let moved = MouseMoved {
            event: "mouseMoved".to_string(),
            x,
            y,
        };
        probe(&format!("point {x} {y}"));
        self.tell(page, ("Input.dispatchMouseEvent", moved))
    }

    pub fn point_off_the_page(&mut self, page: &Page) -> Result<(), Failure> {
        self.point_at(page, OFF_THE_PAGE)
    }

    pub fn close(&mut self, page: Page) -> Result<(), Failure> {
        probe("close");
        self.line.engine.forget(&page.session);
        let context = Context {
            browser_context_id: page.context,
        };
        let closed = self.ask_the_engine::<Nothing>("Target.disposeBrowserContext", context);
        closed.map(|Nothing {}| ())
    }
}
