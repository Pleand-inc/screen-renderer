#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;

use crate::folder_of_a_test::FolderOfATest;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub struct Place {
    pub top: i64,
    pub left: i64,
    pub width: i64,
    pub height: i64,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct Sides<Side> {
    pub before: Side,
    pub after: Side,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Shown {
    pub address: String,
    pub scene: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Page {
    pub path: String,
    pub address: String,
    pub titles: Sides<Option<String>>,
    pub scenes: Vec<String>,
    pub screens: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cuts {
    pub before: String,
    pub after: String,
    pub place: Place,
    pub holds_the_part: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Counting {
    pub difference: usize,
    pub places: Sides<Option<Place>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Text {
    pub before: String,
    pub after: String,
    pub places: Sides<Vec<Place>>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Change {
    pub number: usize,
    pub state: String,
    pub element: Option<Element>,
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

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum Value {
    Text(String),
    Pixels(u32),
    Of(BTreeMap<String, i64>),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Named {
    pub tag: String,
    pub text: String,
    pub heading: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Difference {
    pub number: usize,
    pub kind: String,
    pub style: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub elements: usize,
    pub named: Vec<Named>,
    pub pages: Vec<String>,
    pub looks: Vec<String>,
    pub scenes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Word {
    pub before: Option<String>,
    pub after: Option<String>,
    pub texts: usize,
    pub pages: Vec<String>,
    pub changes: Vec<usize>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct WholePicture {
    pub look: String,
    pub picture: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Alone {
    pub title: String,
    pub screens: Vec<Shown>,
    pub pictures: Vec<WholePicture>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct NotCompared {
    pub address: String,
    pub scene: String,
    pub look: String,
    pub build: String,
    pub reason: String,
    pub status: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct EndedElsewhere {
    pub address: String,
    pub scene: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct DiffersAtEachLoad {
    pub address: String,
    pub scene: String,
    pub look: String,
    pub places: Vec<Place>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Counted {
    pub files: usize,
    pub bytes: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Files {
    pub cuts: Counted,
    pub pictures: Counted,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Look {
    pub name: String,
    pub width: u32,
    pub height: Option<u32>,
    pub touch: Option<bool>,
    pub scheme: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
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

pub struct Told {
    of_the_test: FolderOfATest,
    pub materials: Materials,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct PageOfOneBuild {
    pub path: String,
    pub address: String,
    pub title: String,
    pub scenes: Vec<String>,
    pub screens: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Element {
    pub tag: String,
    pub text: String,
    pub place: Place,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CutsOfAHover {
    pub rest: String,
    pub hover: String,
    pub place: Place,
    pub holds_the_part: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct States {
    pub rest: String,
    pub hover: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct HoverValue {
    pub style: String,
    pub rest: String,
    pub hover: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Hover {
    pub number: usize,
    pub look: String,
    pub screens: usize,
    pub pages: Vec<PageOfOneBuild>,
    pub shown: Shown,
    pub element: Element,
    pub cuts: CutsOfAHover,
    pub pictures: States,
    pub values: Vec<HoverValue>,
    pub changes_points: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NotHovered<Of> {
    pub tag: String,
    pub text: String,
    pub place: Place,
    pub look: String,
    pub reason: String,
    pub build: Option<String>,
    pub screens: usize,
    pub pages: Vec<Of>,
    pub shown: Shown,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NotDrawn {
    pub address: String,
    pub scene: String,
    pub look: String,
    pub reason: String,
    pub status: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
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

pub struct Drawn {
    of_the_test: FolderOfATest,
    pub materials: MaterialsOfOneBuild,
}

impl Drawn {
    pub fn read(of_the_test: FolderOfATest) -> Self {
        let text = fs::read_to_string(of_the_test.join("out/materials.json")).unwrap();
        let materials = serde_json::from_str(&text).unwrap();
        Self {
            of_the_test,
            materials,
        }
    }

    pub fn folder(&self) -> PathBuf {
        self.of_the_test.join("out")
    }

    pub fn picture(&self, name: &str) -> Picture {
        picture_in(&self.folder(), name)
    }

    pub fn texts(&self) -> Vec<String> {
        let hovers = self.materials.hovers.iter();
        hovers.map(|hover| hover.element.text.clone()).collect()
    }

    pub fn under_the_pointer(&self, hover: usize) -> Picture {
        self.picture(&self.materials.hovers[hover].pictures.hover)
    }

    pub fn at_rest(&self, hover: usize) -> Picture {
        self.picture(&self.materials.hovers[hover].pictures.rest)
    }

    pub fn reasons(&self) -> Vec<(String, String)> {
        let not_hovered = self.materials.not_hovered.iter();
        let named = not_hovered.map(|one| (one.text.clone(), one.reason.clone()));
        named.collect()
    }
}

pub fn picture_in(folder: &std::path::Path, name: &str) -> Picture {
    let mut decoder = png::Decoder::new(
        fs::File::open(folder.join(name))
            .map(std::io::BufReader::new)
            .unwrap(),
    );
    decoder.set_transformations(png::Transformations::ALPHA);
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut bytes).unwrap();
    Picture {
        width: frame.width.try_into().unwrap(),
        height: frame.height.try_into().unwrap(),
        points: bytes[..frame.buffer_size()].as_chunks().0.to_vec(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    points: Vec<[u8; 4]>,
}

impl Picture {
    pub fn at(&self, left: usize, top: usize) -> [u8; 4] {
        assert!(left < self.width && top < self.height, "{left} {top}");
        self.points[top * self.width + left]
    }

    pub fn has(&self, color: [u8; 3]) -> bool {
        self.count_of(color) > 0
    }

    pub fn count_of(&self, color: [u8; 3]) -> usize {
        let points = self.points.iter();
        points
            .filter(|point| point[..3] == color && point[3] > 0)
            .count()
    }
}

impl Told {
    pub fn read(of_the_test: FolderOfATest) -> Self {
        let text = fs::read_to_string(of_the_test.join("out/materials.json")).unwrap();
        let materials = serde_json::from_str(&text).unwrap();
        Self {
            of_the_test,
            materials,
        }
    }

    pub fn folder(&self) -> PathBuf {
        self.of_the_test.join("out")
    }

    pub fn picture(&self, name: &str) -> Picture {
        picture_in(&self.folder(), name)
    }

    pub fn kinds(&self) -> Vec<String> {
        let differences = self.materials.differences.iter();
        differences
            .map(|one| one.style.clone().unwrap_or(one.kind.clone()))
            .collect()
    }
}
