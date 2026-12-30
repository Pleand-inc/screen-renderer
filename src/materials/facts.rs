use serde::Serialize;

use crate::elements::{Named, Sides, Told};
use crate::hover::{Pressable, Reason, Value};
use crate::place::Place;
use crate::request::{self, Scheme};
use crate::screen::{Builds, Reason as Unfitting, Unfit};
use crate::words::ChangedWord;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Materials {
    pub version: u32,
    pub tool: String,
    pub engine: String,
    pub begun_at: String,
    pub before: String,
    pub after: String,
    pub looks: Vec<Look>,
    pub compared: usize,
    pub not_compared: Vec<NotCompared>,
    pub changes: Vec<Change>,
    pub differences: Vec<Difference>,
    pub words: Vec<Word>,
    pub new: Vec<Alone>,
    pub gone: Vec<Alone>,
    pub ended_elsewhere: Vec<EndedElsewhere>,
    pub differs_at_each_load: Vec<DiffersAtEachLoad>,
    pub hovers: Vec<Hover>,
    pub not_hovered: Vec<NotHovered<Page>>,
    pub files: Files,
}

#[derive(Clone, Debug, Serialize)]
pub struct Look {
    pub name: String,
    pub width: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub touch: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheme: Option<Scheme>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grows: Option<u32>,
}

impl Look {
    pub fn of_a_request(look: request::Look) -> Self {
        Self {
            name: look.name,
            width: look.width,
            height: Some(look.height),
            touch: Some(look.touch),
            scheme: Some(look.scheme),
            grows: look.grows,
        }
    }

    pub fn of_a_width(width: u32) -> Self {
        Self {
            name: width.to_string(),
            width,
            height: None,
            touch: None,
            scheme: None,
            grows: None,
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Shown {
    pub address: String,
    pub scene: String,
}

#[derive(Debug, Serialize)]
pub struct NotCompared {
    #[serde(flatten)]
    pub screen: Shown,
    pub look: String,
    #[serde(flatten)]
    pub unfit: Unfit,
}

#[derive(Debug, Serialize)]
pub struct Page {
    pub path: String,
    pub address: String,
    pub titles: Sides<Option<String>>,
    pub scenes: Vec<String>,
    pub screens: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cuts {
    pub before: String,
    pub after: String,
    pub place: Place,
    pub holds_the_part: bool,
}

#[derive(Debug, Serialize)]
pub struct Counting {
    pub difference: usize,
    pub places: Sides<Option<Place>>,
}

#[derive(Debug, Serialize)]
pub struct Text {
    pub before: String,
    pub after: String,
    pub places: Sides<Vec<Place>>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Rest,
    Hover,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub number: usize,
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element: Option<Pressable>,
    pub look: String,
    pub screens: usize,
    pub places: usize,
    pub pages: Vec<Page>,
    pub shown: Shown,
    pub part: Place,
    pub cuts: Cuts,
    pub pictures: Sides<String>,
    pub differences: Vec<Counting>,
    pub without_a_difference: Vec<Shown>,
    pub texts: Vec<Text>,
}

#[derive(Debug, Serialize)]
pub struct Difference {
    pub number: usize,
    #[serde(flatten)]
    pub told: Told,
    pub elements: usize,
    pub named: Vec<Named>,
    pub pages: Vec<String>,
    pub looks: Vec<String>,
    pub scenes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Word {
    #[serde(flatten)]
    pub changed: ChangedWord,
    pub texts: usize,
    pub pages: Vec<String>,
    pub changes: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct WholePicture {
    pub look: String,
    pub picture: String,
}

#[derive(Debug, Serialize)]
pub struct Alone {
    pub title: String,
    pub screens: Vec<Shown>,
    pub pictures: Vec<WholePicture>,
}

#[derive(Debug, Serialize)]
pub struct EndedElsewhere {
    #[serde(flatten)]
    pub screen: Shown,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DiffersAtEachLoad {
    #[serde(flatten)]
    pub screen: Shown,
    pub look: String,
    pub places: Vec<Place>,
}

#[derive(Debug, Serialize)]
pub struct PageOfOneBuild {
    pub path: String,
    pub address: String,
    pub title: String,
    pub scenes: Vec<String>,
    pub screens: usize,
}

#[derive(Debug, Serialize)]
pub struct States {
    pub rest: String,
    pub hover: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CutsOfAHover {
    pub rest: String,
    pub hover: String,
    pub place: Place,
    pub holds_the_part: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hover {
    pub number: usize,
    pub look: String,
    pub screens: usize,
    pub pages: Vec<PageOfOneBuild>,
    pub shown: Shown,
    pub element: Pressable,
    pub cuts: CutsOfAHover,
    pub pictures: States,
    pub values: Vec<Value>,
    pub changes_points: bool,
    #[serde(skip)]
    pub drawn: States,
    #[serde(skip)]
    pub part: Place,
}

#[derive(Debug, Serialize)]
pub struct NotHovered<Of> {
    #[serde(flatten)]
    pub element: Pressable,
    pub look: String,
    pub reason: Reason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<Builds>,
    pub screens: usize,
    pub pages: Vec<Of>,
    pub shown: Shown,
}

#[derive(Debug, Serialize)]
pub struct NotDrawn {
    #[serde(flatten)]
    pub screen: Shown,
    pub look: String,
    #[serde(flatten)]
    pub reason: Unfitting,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialsOfOneBuild {
    pub version: u32,
    pub tool: String,
    pub engine: String,
    pub begun_at: String,
    pub app: String,
    pub looks: Vec<Look>,
    pub drawn: usize,
    pub not_compared: Vec<NotDrawn>,
    pub hovers: Vec<Hover>,
    pub not_hovered: Vec<NotHovered<PageOfOneBuild>>,
    pub files: Files,
}

#[derive(Debug, Default, Eq, PartialEq, Serialize)]
pub struct Files {
    pub cuts: Counted,
    pub pictures: Counted,
}

#[derive(Debug, Default, Eq, PartialEq, Serialize)]
pub struct Counted {
    pub files: usize,
    pub bytes: u64,
}
