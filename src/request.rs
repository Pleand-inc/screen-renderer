use std::collections::BTreeSet;
use std::fmt;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

pub const LARGEST_SIDE: u32 = 16_384;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    Light,
    Dark,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub touch: bool,
    pub scheme: Scheme,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grows: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cookie {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub name: String,
    pub cookies: Vec<Cookie>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Written {
    Truth(bool),
    Other(IgnoredAny),
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(try_from = "Written")]
pub struct Asked(pub bool);

#[derive(Debug)]
pub struct NotATruth;

impl fmt::Display for NotATruth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("`hover` is neither true nor false")
    }
}

impl TryFrom<Written> for Asked {
    type Error = NotATruth;

    fn try_from(written: Written) -> Result<Self, NotATruth> {
        match written {
            Written::Truth(truth) => Ok(Self(truth)),
            Written::Other(_) => Err(NotATruth),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    pub address: String,
    pub scene: String,
    pub before: bool,
    pub after: bool,
    #[serde(default)]
    pub hover: Asked,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub before: String,
    pub after: String,
    pub looks: Vec<Look>,
    pub scenes: Vec<Scene>,
    pub screens: Vec<Screen>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenOfOneBuild {
    pub address: String,
    pub scene: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestOfOneBuild {
    pub app: String,
    pub looks: Vec<Look>,
    pub scenes: Vec<Scene>,
    pub screens: Vec<ScreenOfOneBuild>,
}

#[derive(Debug)]
pub enum Failure {
    NotARequest(serde_json::Error),
    NotAnOrigin(String),
    NotAnAddress(String),
    NotASide { look: String, pixels: u32 },
    NotAStep { look: String, pixels: u32 },
    NoLook,
    NoLookWithAPointer,
    NoScreen,
    TwoLooks(String),
    TwoScenes(String),
    TwoScreens { address: String, scene: String },
    NoSuchScene { address: String, scene: String },
    InNeitherBuild(String),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotARequest(cause) => write!(formatter, "the request cannot be read: {cause}"),
            Self::NotAnOrigin(text) => write!(
                formatter,
                "`{text}` is no origin, such as `http://127.0.0.1:3000`"
            ),
            Self::NotAnAddress(text) => {
                write!(
                    formatter,
                    "the address `{text}` does not begin with one `/`"
                )
            }
            Self::NotASide { look, pixels } => write!(
                formatter,
                "the look `{look}` has a side of {pixels} pixels, and one of 1 to {LARGEST_SIDE} can be used"
            ),
            Self::NotAStep { look, pixels } => write!(
                formatter,
                "the look `{look}` grows by {pixels} pixels, and a step of 1 to {LARGEST_SIDE} can be used"
            ),
            Self::NoLook => formatter.write_str("`looks` holds no look"),
            Self::NoLookWithAPointer => {
                formatter.write_str("`looks` holds no look without a touch screen")
            }
            Self::NoScreen => formatter.write_str("`screens` holds no screen"),
            Self::TwoLooks(name) => write!(formatter, "two looks have the name `{name}`"),
            Self::TwoScenes(name) => write!(formatter, "two scenes have the name `{name}`"),
            Self::TwoScreens { address, scene } => write!(
                formatter,
                "`screens` holds the address `{address}` twice in the scene `{scene}`"
            ),
            Self::NoSuchScene { address, scene } => write!(
                formatter,
                "the screen `{address}` names the scene `{scene}`, which `scenes` does not hold"
            ),
            Self::InNeitherBuild(address) => write!(
                formatter,
                "the screen `{address}` stands neither in `before` nor in `after`"
            ),
        }
    }
}

pub fn host_of(origin: &str) -> Option<&str> {
    let authority = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))?;
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !port.ends_with(']') => (host, Some(port)),
        Some(_) | None => (authority, None),
    };
    let is_a_port = port.is_none_or(|port| port.parse::<u16>().is_ok());
    let in_brackets = host.starts_with('[') && host.ends_with(']');
    let fits = |letter: char| {
        letter.is_ascii_alphanumeric()
            || matches!(letter, '.' | '-')
            || (in_brackets && matches!(letter, '[' | ']' | ':'))
    };
    (is_a_port && !host.is_empty() && host.chars().all(fits)).then_some(host)
}

fn check_the_looks(looks: &[Look]) -> Result<(), Failure> {
    if looks.is_empty() {
        return Err(Failure::NoLook);
    }
    let mut names = BTreeSet::new();
    for Look {
        name,
        width,
        height,
        grows,
        ..
    } in looks
    {
        if !names.insert(name) {
            return Err(Failure::TwoLooks(name.clone()));
        }
        for pixels in [*width, *height] {
            if !(1..=LARGEST_SIDE).contains(&pixels) {
                return Err(Failure::NotASide {
                    look: name.clone(),
                    pixels,
                });
            }
        }
        if let Some(pixels) = *grows
            && !(1..=LARGEST_SIDE).contains(&pixels)
        {
            return Err(Failure::NotAStep {
                look: name.clone(),
                pixels,
            });
        }
    }
    Ok(())
}

fn check_the_screen(screen: &Screen, scenes: &BTreeSet<&String>) -> Result<(), Failure> {
    let Screen {
        address,
        scene,
        before,
        after,
        ..
    } = screen;
    if !address.starts_with('/') || address.starts_with("//") {
        return Err(Failure::NotAnAddress(address.clone()));
    }
    if !scenes.contains(scene) {
        return Err(Failure::NoSuchScene {
            address: address.clone(),
            scene: scene.clone(),
        });
    }
    if !before && !after {
        return Err(Failure::InNeitherBuild(address.clone()));
    }
    Ok(())
}

fn check_the_screens(request: &Request) -> Result<(), Failure> {
    if request.screens.is_empty() {
        return Err(Failure::NoScreen);
    }
    let mut scenes = BTreeSet::new();
    for Scene { name, .. } in &request.scenes {
        if !scenes.insert(name) {
            return Err(Failure::TwoScenes(name.clone()));
        }
    }
    let mut screens = BTreeSet::new();
    for screen in &request.screens {
        check_the_screen(screen, &scenes)?;
        if !screens.insert((&screen.scene, &screen.address)) {
            return Err(Failure::TwoScreens {
                address: screen.address.clone(),
                scene: screen.scene.clone(),
            });
        }
    }
    Ok(())
}

fn checked(request: Request) -> Result<Request, Failure> {
    for origin in [&request.before, &request.after] {
        if host_of(origin).is_none() {
            return Err(Failure::NotAnOrigin(origin.clone()));
        }
    }
    check_the_looks(&request.looks)?;
    check_the_screens(&request)?;
    Ok(request)
}

pub fn request_in(text: &str) -> Result<Request, Failure> {
    checked(serde_json::from_str::<Request>(text).map_err(Failure::NotARequest)?)
}

pub fn request_of_one_build_in(text: &str) -> Result<Request, Failure> {
    let one = serde_json::from_str::<RequestOfOneBuild>(text).map_err(Failure::NotARequest)?;
    let in_the_build = |screen: ScreenOfOneBuild| Screen {
        address: screen.address,
        scene: screen.scene,
        before: false,
        after: true,
        hover: Asked(false),
    };
    let request = checked(Request {
        before: one.app.clone(),
        after: one.app,
        looks: one.looks,
        scenes: one.scenes,
        screens: one.screens.into_iter().map(in_the_build).collect(),
    })?;
    if request.looks.iter().all(|look| look.touch) {
        return Err(Failure::NoLookWithAPointer);
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::{host_of, request_in};

    const WHOLE: &str = r#"{
        "before": "http://127.0.0.1:3000",
        "after": "http://127.0.0.1:3001",
        "looks": [{"name": "wide", "width": 1440, "height": 4000, "touch": false, "scheme": "light"}],
        "scenes": [{"name": "first", "cookies": [{"name": "a", "value": "b"}]}],
        "screens": [{"address": "/", "scene": "first", "before": true, "after": true}]
    }"#;

    const LOOK: &str =
        r#"{"name": "wide", "width": 1440, "height": 4000, "touch": false, "scheme": "light"}"#;
    const SCENE: &str = r#"{"name": "first", "cookies": [{"name": "a", "value": "b"}]}"#;
    const SCREEN: &str = r#"{"address": "/", "scene": "first", "before": true, "after": true}"#;

    fn refusal_with(part: &str, other: &str) -> String {
        assert!(WHOLE.contains(part), "{part}");
        request_in(&WHOLE.replacen(part, other, 1))
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn a_whole_request_is_read() {
        let request = request_in(WHOLE).unwrap();
        assert_eq!(request.screens.len(), 1);
        assert_eq!(request.looks.first().unwrap().width, 1440);
    }

    #[test]
    fn each_fault_of_the_shape_is_refused_by_its_name() {
        let twice = |part: &str| format!("{part}, {part}");
        for (part, other, named) in [
            (WHOLE, "no JSON", "expected"),
            (r#""before": "http://127.0.0.1:3000","#, "", "`before`"),
            (r#""touch": false, "#, "", "`touch`"),
            (r#""looks""#, r#""lanes": 4, "looks""#, "`lanes`"),
            (r#""touch""#, r#""density": 2, "touch""#, "`density`"),
            (r#""cookies""#, r#""storage": 1, "cookies""#, "`storage`"),
            (r#""value""#, r#""path": "/", "value""#, "`path`"),
            (r#""address""#, r#""title": "", "address""#, "`title`"),
            (r#""light""#, r#""blue""#, "`blue`"),
            (LOOK, "", "`looks`"),
            (SCREEN, "", "`screens`"),
            (r#""scene": "first""#, r#""scene": "other""#, "`other`"),
            (LOOK, &twice(LOOK), "`wide`"),
            (SCENE, &twice(SCENE), "`first`"),
            (SCREEN, &twice(SCREEN), "`/` twice"),
            (
                r#""before": true, "after": true"#,
                r#""before": false, "after": false"#,
                "`/` stands neither",
            ),
        ] {
            let refusal = refusal_with(part, other);
            assert!(refusal.contains(named), "{named}: {refusal}");
        }
    }

    #[test]
    fn each_value_that_cannot_be_used_is_refused_by_its_name() {
        for (part, other, named) in [
            ("1440", "0", "`wide` has a side of 0"),
            ("1440", "16385", "`wide` has a side of 16385"),
            ("4000", "20000", "`wide` has a side of 20000"),
            ("4000", "0", "`wide` has a side of 0"),
            (
                r#""light"}"#,
                r#""light", "grows": 0}"#,
                "`wide` grows by 0",
            ),
            (
                r#""light"}"#,
                r#""light", "grows": 20000}"#,
                "`wide` grows by 20000",
            ),
            ("http://127.0.0.1:3000", "localhost", "`localhost`"),
            (
                "http://127.0.0.1:3001",
                "http://127.0.0.1:3001/a",
                "`http://127.0.0.1:3001/a`",
            ),
            (r#""address": "/""#, r#""address": "list""#, "`list`"),
            (r#""address": "/""#, r#""address": "//list""#, "`//list`"),
        ] {
            let refusal = refusal_with(part, other);
            assert!(refusal.contains(named), "{named}: {refusal}");
        }
    }

    #[test]
    fn one_address_may_stand_in_two_scenes_and_in_one_build() {
        let scenes = format!(r#"{SCENE}, {{"name": "second", "cookies": []}}"#);
        let screens = format!(
            r#"{SCREEN}, {{"address": "/", "scene": "second", "before": false, "after": true}},
            {{"address": "/old", "scene": "second", "before": true, "after": false}}"#
        );
        let text = WHOLE
            .replacen(SCENE, &scenes, 1)
            .replacen(SCREEN, &screens, 1);
        assert_eq!(request_in(&text).unwrap().screens.len(), 3);
    }

    #[test]
    fn the_largest_and_the_smallest_side_are_taken() {
        for side in ["1", "16384"] {
            assert!(request_in(&WHOLE.replacen("1440", side, 1)).is_ok());
            let grows = format!(r#""light", "grows": {side}}}"#);
            let request = request_in(&WHOLE.replacen(r#""light"}"#, &grows, 1)).unwrap();
            assert_eq!(
                request
                    .looks
                    .first()
                    .unwrap()
                    .grows
                    .map(|step| step.to_string()),
                Some(side.to_string())
            );
        }
        assert_eq!(
            request_in(WHOLE).unwrap().looks.first().unwrap().grows,
            None
        );
    }

    #[test]
    fn the_host_of_an_origin_is_read() {
        for (origin, host) in [
            ("http://127.0.0.1:3000", Some("127.0.0.1")),
            ("https://my-app.localhost", Some("my-app.localhost")),
            ("http://[::1]:3000", Some("[::1]")),
            ("http://[::1]", Some("[::1]")),
            ("http://", None),
            ("http://:3000", None),
            ("http://a:b", None),
            ("http://a b", None),
            ("http://a?b", None),
            ("http://a::1", None),
            ("ftp://a", None),
            ("http://a:70000", None),
            ("http://[::1", None),
        ] {
            assert_eq!(host_of(origin), host, "{origin}");
        }
    }
}
