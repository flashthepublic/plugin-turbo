//! Turbo videos: their links, and the signed file a link plays. No Extism calls, so it
//! is testable natively.

use rs_plugin_common_interfaces::{
    request::{RsRequest, RsRequestStatus},
    RsFileType,
};
use serde::Deserialize;
use url::Url;

/// The Turbo domains a link is read from, with or without `www.`. The first one is the
/// current domain, the one asked for the signed file. When the site moves, put the new
/// domain first and keep the old ones, so their links still work.
pub const DOMAINS: &[&str] = &["turbo.cr"];

pub fn current_domain() -> &'static str {
    DOMAINS[0]
}

/// A video's id, from its link on any of the `DOMAINS`: its page (`/v/<id>`) or its
/// embed (`/embed/<id>`). Anything else is `None`.
pub fn video_id(url: &str) -> Option<String> {
    let parsed = Url::parse(url).ok()?;
    let host = parsed.host_str()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    if !DOMAINS.contains(&host) {
        return None;
    }
    let mut segments = parsed.path_segments()?;
    match (segments.next(), segments.next()) {
        (Some("v" | "embed"), Some(id))
            if !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') =>
        {
            Some(id.to_string())
        }
        _ => None,
    }
}

/// Where the video's signed file is asked for (what its player asks).
pub fn sign_url(id: &str) -> String {
    format!("https://{}/api/sign?v={}", current_domain(), id)
}

/// The answer of [`sign_url`].
#[derive(Debug, Deserialize)]
pub struct Signed {
    #[serde(default)]
    pub success: bool,
    pub url: Option<String>,
    pub original_filename: Option<String>,
    pub filename: Option<String>,
    pub error: Option<String>,
}

/// The request for the video's file, from the signed answer: its link plays and
/// downloads as it is, for a few hours (it is not permanent). `Err` says why there is
/// none.
pub fn signed_request(request: &RsRequest, signed: Signed) -> Result<RsRequest, String> {
    let url = match (signed.success, signed.url) {
        (true, Some(url)) if !url.is_empty() => url,
        _ => {
            return Err(signed
                .error
                .unwrap_or_else(|| "Turbo gave no file for this video".into()))
        }
    };
    let filename = (signed.original_filename)
        .or(signed.filename)
        .filter(|name| !name.is_empty());
    Ok(RsRequest {
        url,
        status: RsRequestStatus::FinalPublic,
        permanent: false,
        mime: Some("video/mp4".into()),
        kind: Some(RsFileType::Video),
        filename: request.filename.clone().or(filename),
        // The signed link wants nothing more: the site that linked the video (its
        // referer) is not sent with it.
        referer: None,
        ..request.clone()
    })
}

/// A Turbo video's link is permanent: it stays valid, and is signed again whenever it is
/// read (`process`). The request keeps its link, as a video, `Unprocessed`: the server
/// has request plugins read that (it gives `NeedParsing` to yt-dlp instead). `None` for
/// any other link.
pub fn permanent_request(request: &RsRequest) -> Option<RsRequest> {
    video_id(&request.url)?;
    Some(RsRequest {
        status: RsRequestStatus::Unprocessed,
        permanent: true,
        kind: request.kind.clone().or(Some(RsFileType::Video)),
        ..request.clone()
    })
}
