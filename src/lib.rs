use extism_pdk::{http, plugin_fn, FnResult, HttpRequest, Json, WithReturnCode};
use rs_plugin_common_interfaces::{
    request::{RsRequest, RsRequestPluginRequest},
    PluginInformation, PluginType,
};

pub mod turbo;

use turbo::{permanent_request, sign_url, signed_request, video_id, Signed};

/// The version Redseat shows for the plugin: the minor of the crate version
/// (0.N.0 is version N), so a release can't report an older number.
const PLUGIN_VERSION: u16 = parse_version(env!("CARGO_PKG_VERSION_MINOR"));

const fn parse_version(digits: &str) -> u16 {
    let bytes = digits.as_bytes();
    let mut value = 0u16;
    let mut i = 0;
    while i < bytes.len() {
        value = value * 10 + (bytes[i] - b'0') as u16;
        i += 1;
    }
    value
}

#[plugin_fn]
pub fn infos() -> FnResult<Json<PluginInformation>> {
    Ok(Json(PluginInformation {
        name: "Turbo".into(),
        capabilities: vec![PluginType::Request],
        version: PLUGIN_VERSION,
        interface_version: 1,
        repo: Some("https://github.com/flashthepublic/plugin-turbo".into()),
        publisher: "lamruil".into(),
        description: "Turbo videos: a video's page or embed link (turbo.cr/v/… or /embed/…) plays and downloads its file.".into(),
        ..Default::default()
    }))
}

fn error(message: impl Into<String>, code: i32) -> WithReturnCode<extism_pdk::Error> {
    WithReturnCode::new(extism_pdk::Error::msg(message.into()), code)
}

/// A Turbo video's link becomes its file's signed link; any other link is not ours (404).
#[plugin_fn]
pub fn process(Json(input): Json<RsRequestPluginRequest>) -> FnResult<Json<RsRequest>> {
    let request = input.request;
    let Some(id) = video_id(&request.url) else {
        return Err(error("Not supported", 404));
    };
    let ask = HttpRequest::new(sign_url(&id)).with_header("Accept", "application/json");
    let answer = http::request::<()>(&ask, None)?;
    let status = answer.status_code();
    if status == 404 {
        return Err(error("This Turbo video is gone", 410));
    }
    if status == 429 {
        return Err(error("Turbo asks to wait (429)", 429));
    }
    if !(200..300).contains(&status) {
        return Err(error(format!("Turbo answered {status}"), 502));
    }
    let signed: Signed = answer.json()?;
    signed_request(&request, signed)
        .map(Json)
        .map_err(|message| error(message, 502))
}

/// A Turbo video's link, kept as it is: the server reads it again (`process`) when it
/// downloads it. Any other link is not ours (404).
#[plugin_fn]
pub fn request_permanent(Json(input): Json<RsRequestPluginRequest>) -> FnResult<Json<RsRequest>> {
    permanent_request(&input.request)
        .map(Json)
        .ok_or_else(|| error("Not supported", 404))
}
