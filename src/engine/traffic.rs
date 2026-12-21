use std::collections::BTreeSet;
use std::time::Instant;

use serde::Deserialize;

#[derive(Debug, PartialEq)]
pub enum Event {
    Asked(String),
    Ended(String),
    Answered { frame: String, status: u32 },
    Loaded,
    Navigated,
    DialogOpened,
    GrantSpent,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Named {
    method: Option<String>,
    session_id: Option<String>,
}

#[derive(Deserialize)]
struct With<Params> {
    params: Params,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OfARequest {
    request_id: String,
}

#[derive(Deserialize)]
struct Response {
    status: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OfAResponse {
    r#type: String,
    frame_id: Option<String>,
    response: Response,
}

fn id_in(text: &[u8]) -> serde_json::Result<String> {
    serde_json::from_slice::<With<OfARequest>>(text).map(|event| event.params.request_id)
}

impl Event {
    pub fn read(text: &[u8]) -> serde_json::Result<Option<(String, Self)>> {
        let named = serde_json::from_slice::<Named>(text)?;
        let (Some(method), Some(session)) = (named.method, named.session_id) else {
            return Ok(None);
        };
        let event = match method.as_str() {
            "Network.requestWillBeSent" => Self::Asked(id_in(text)?),
            "Network.loadingFinished" | "Network.loadingFailed" => Self::Ended(id_in(text)?),
            "Network.responseReceived" => {
                let OfAResponse {
                    r#type,
                    frame_id,
                    response,
                } = serde_json::from_slice::<With<OfAResponse>>(text)?.params;
                match frame_id {
                    Some(frame) if r#type == "Document" => Self::Answered {
                        frame,
                        status: response.status,
                    },
                    Some(_) | None => return Ok(None),
                }
            }
            "Page.loadEventFired" => Self::Loaded,
            "Page.frameNavigated" => Self::Navigated,
            "Page.javascriptDialogOpening" => Self::DialogOpened,
            "Emulation.virtualTimeBudgetExpired" => Self::GrantSpent,
            _ => return Ok(None),
        };
        Ok(Some((session, event)))
    }
}

#[derive(Debug, Default)]
pub struct Traffic {
    open: BTreeSet<String>,
    answers: Vec<(String, u32)>,
    pub loaded: bool,
    grants_spent: u64,
    granted: Option<(u64, Instant)>,
    world: Option<i64>,
}

impl Traffic {
    pub fn note(&mut self, event: Event) {
        match event {
            Event::Asked(request) => {
                self.open.insert(request);
            }
            Event::Ended(request) => {
                self.open.remove(&request);
            }
            Event::Answered { frame, status } => self.answers.push((frame, status)),
            Event::Loaded => self.loaded = true,
            Event::Navigated => self.world = None,
            Event::DialogOpened => {}
            Event::GrantSpent => self.grants_spent += 1,
        }
    }

    pub fn grant(&mut self, at: Instant) {
        self.granted = Some((self.grants_spent, at));
    }

    pub fn granted_at(&self) -> Option<Instant> {
        self.granted.map(|(_, at)| at)
    }

    pub fn has_spent_the_grant(&self) -> bool {
        self.granted
            .is_none_or(|(spent, _)| self.grants_spent > spent)
    }

    pub fn close_the_grant(&mut self) {
        self.granted = None;
    }

    pub fn world(&self) -> Option<i64> {
        self.world
    }

    pub fn keep_the_world(&mut self, world: i64) {
        self.world = Some(world);
    }

    pub fn open(&self) -> BTreeSet<String> {
        self.open.clone()
    }

    pub fn has_ended_each_begun_since(&self, open: &BTreeSet<String>) -> bool {
        self.open.is_subset(open)
    }

    pub fn status_of(&self, frame: &str) -> Option<u32> {
        let mut answers = self.answers.iter().rev();
        answers
            .find(|(of, _)| of == frame)
            .map(|(_, status)| *status)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::{Event, Traffic};

    fn read(text: &str) -> Option<(String, Event)> {
        Event::read(text.as_bytes()).unwrap()
    }

    #[test]
    fn each_event_that_is_followed_is_read_with_its_session() {
        let of = |method: &str, params: &str| {
            read(&format!(
                r#"{{"method": "{method}", "sessionId": "s", "params": {params}}}"#
            ))
        };
        let request = r#"{"requestId": "r", "type": "Fetch"}"#;
        let answer = |kind| {
            format!(
                r#"{{"requestId": "r", "type": "{kind}", "frameId": "f", "response": {{"status": 404}}}}"#
            )
        };
        let is = |event| Some(("s".to_string(), event));
        assert_eq!(
            of("Network.requestWillBeSent", request),
            is(Event::Asked("r".to_string()))
        );
        assert_eq!(
            of("Network.loadingFinished", request),
            is(Event::Ended("r".to_string()))
        );
        assert_eq!(
            of("Network.loadingFailed", request),
            is(Event::Ended("r".to_string()))
        );
        assert_eq!(of("Page.loadEventFired", "{}"), is(Event::Loaded));
        assert_eq!(of("Page.frameNavigated", "{}"), is(Event::Navigated));
        assert_eq!(
            of("Page.javascriptDialogOpening", "{}"),
            is(Event::DialogOpened)
        );
        assert_eq!(
            of("Emulation.virtualTimeBudgetExpired", "{}"),
            is(Event::GrantSpent)
        );
        let answered = Event::Answered {
            frame: "f".to_string(),
            status: 404,
        };
        assert_eq!(
            of("Network.responseReceived", &answer("Document")),
            is(answered)
        );
        assert_eq!(of("Network.responseReceived", &answer("Image")), None);
        assert_eq!(of("Page.frameStartedLoading", "{}"), None);
        assert_eq!(read(r#"{"id": 1, "sessionId": "s", "result": {}}"#), None);
    }

    #[test]
    fn a_grant_is_spent_by_the_first_end_that_the_engine_tells_after_it() {
        let mut traffic = Traffic::default();
        assert_eq!(traffic.granted_at(), None);
        assert!(traffic.has_spent_the_grant());
        traffic.note(Event::GrantSpent);
        let at = Instant::now();
        traffic.grant(at);
        assert_eq!(traffic.granted_at(), Some(at));
        assert!(!traffic.has_spent_the_grant());
        traffic.note(Event::GrantSpent);
        assert!(traffic.has_spent_the_grant());
        traffic.close_the_grant();
        assert_eq!(traffic.granted_at(), None);
    }

    #[test]
    fn the_world_of_a_document_is_kept_until_the_page_shows_another() {
        let mut traffic = Traffic::default();
        assert_eq!(traffic.world(), None);
        traffic.keep_the_world(7);
        traffic.note(Event::Loaded);
        assert_eq!(traffic.world(), Some(7));
        traffic.note(Event::Navigated);
        assert_eq!(traffic.world(), None);
    }

    #[test]
    fn the_requests_begun_since_a_moment_have_ended_when_each_that_is_open_was_open_then() {
        let mut traffic = Traffic::default();
        traffic.note(Event::Asked("earlier".to_string()));
        let open = traffic.open();
        assert!(traffic.has_ended_each_begun_since(&open));
        traffic.note(Event::Asked("later".to_string()));
        assert!(!traffic.has_ended_each_begun_since(&open));
        traffic.note(Event::Ended("later".to_string()));
        assert!(traffic.has_ended_each_begun_since(&open));
        traffic.note(Event::Ended("earlier".to_string()));
        assert!(traffic.has_ended_each_begun_since(&open));
    }

    #[test]
    fn the_status_of_a_frame_is_that_of_its_last_answer() {
        let mut traffic = Traffic::default();
        for (frame, status) in [("f", 307), ("f", 200), ("other", 500)] {
            traffic.note(Event::Answered {
                frame: frame.to_string(),
                status,
            });
        }
        assert_eq!(traffic.status_of("f"), Some(200));
        assert_eq!(traffic.status_of("none"), None);
    }
}
