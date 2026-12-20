use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct NoParams {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewContext {
    pub dispose_on_detach: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub browser_context_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewTarget {
    pub url: String,
    pub browser_context_id: String,
    pub left: u32,
    pub top: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Target {
    pub target_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attach {
    pub target_id: String,
    pub flatten: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub session_id: String,
}

#[derive(Serialize)]
pub struct NewScript {
    pub source: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metrics {
    pub width: u32,
    pub height: u32,
    pub device_scale_factor: u32,
    pub mobile: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Touch {
    pub enabled: bool,
    pub max_touch_points: u32,
}

#[derive(Serialize)]
pub struct Feature {
    pub name: String,
    pub value: String,
}

#[derive(Serialize)]
pub struct Media {
    pub features: Vec<Feature>,
}

#[derive(Serialize)]
pub struct KeptCookie {
    pub name: String,
    pub value: String,
    pub url: String,
}

#[derive(Serialize)]
pub struct KeptCookies {
    pub cookies: Vec<KeptCookie>,
}

#[derive(Serialize)]
pub struct Navigate {
    pub url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Navigated {
    pub frame_id: String,
    pub error_text: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewWorld {
    pub frame_id: String,
    pub world_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub execution_context_id: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evaluate {
    pub expression: String,
    pub context_id: i64,
    pub await_promise: bool,
    pub return_by_value: bool,
}

#[derive(Deserialize)]
pub struct Held<Content> {
    pub value: Option<Content>,
}

#[derive(Deserialize)]
pub struct Thrown {
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct Exception {
    pub text: String,
    pub exception: Option<Thrown>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Evaluated<Content> {
    pub result: Option<Held<Content>>,
    pub exception_details: Option<Exception>,
}

#[derive(Serialize)]
pub struct Clip {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub scale: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub format: String,
    pub optimize_for_speed: bool,
    pub clip: Clip,
}

#[derive(Deserialize)]
pub struct Shot {
    pub data: String,
}

#[derive(Serialize)]
pub struct MouseMoved {
    #[serde(rename = "type")]
    pub event: String,
    pub x: f64,
    pub y: f64,
}
