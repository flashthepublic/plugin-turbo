#[allow(dead_code)]
#[path = "../src/turbo.rs"]
mod turbo;

use rs_plugin_common_interfaces::{RsFileType, RsRequest, RsRequestStatus};
use turbo::{permanent_request, sign_url, signed_request, video_id, Signed};

#[test]
fn a_video_s_page_and_embed_give_its_id() {
    assert_eq!(
        video_id("https://turbo.cr/v/abc_D-9").as_deref(),
        Some("abc_D-9")
    );
    assert_eq!(
        video_id("https://www.turbo.cr/embed/abc123?t=4").as_deref(),
        Some("abc123")
    );
    assert_eq!(video_id("https://turbo.cr/a/album1"), None);
    assert_eq!(video_id("https://turbo.cr/embed/"), None);
    assert_eq!(video_id("https://turbo.cr/embed/../x"), None);
    assert_eq!(video_id("https://video.example/embed/abc123"), None);
    assert_eq!(sign_url("abc123"), "https://turbo.cr/api/sign?v=abc123");
}

fn signed(json: &str) -> Signed {
    serde_json::from_str(json).expect("a sign answer")
}

#[test]
fn the_signed_file_plays_as_it_is_with_its_name() {
    let asked = RsRequest {
        url: "https://turbo.cr/embed/abc123".into(),
        status: RsRequestStatus::Unprocessed,
        referer: Some("https://forum.example/".into()),
        title: Some("A thread".into()),
        ..Default::default()
    };
    let file = signed_request(
        &asked,
        signed(r#"{"success":true,"url":"https://cdn.example/abc123.mp4?exp=1&token=t","filename":"abc123.mp4","original_filename":"clip.mp4"}"#),
    )
    .expect("its file");
    assert_eq!(file.url, "https://cdn.example/abc123.mp4?exp=1&token=t");
    assert_eq!(file.status, RsRequestStatus::FinalPublic);
    assert!(!file.permanent);
    assert_eq!(file.kind, Some(RsFileType::Video));
    assert_eq!(file.filename.as_deref(), Some("clip.mp4"));
    assert_eq!(file.referer, None);
    assert_eq!(file.title.as_deref(), Some("A thread"));
}

#[test]
fn a_video_without_a_file_says_why() {
    let asked = RsRequest::default();
    let gone = signed_request(
        &asked,
        signed(r#"{"error":"video not found","success":false}"#),
    );
    assert_eq!(gone.unwrap_err(), "video not found");
    let empty = signed_request(&asked, signed(r#"{"success":true}"#));
    assert!(empty.is_err());
}

#[test]
fn a_turbo_link_is_permanent_as_it_is() {
    let asked = RsRequest {
        url: "https://turbo.cr/embed/abc123".into(),
        status: RsRequestStatus::Unprocessed,
        referer: Some("https://forum.example/".into()),
        ..Default::default()
    };
    let permanent = permanent_request(&asked).expect("a Turbo link");
    assert!(permanent.permanent);
    assert_eq!(permanent.url, asked.url);
    assert_eq!(permanent.status, RsRequestStatus::Unprocessed);
    assert_eq!(permanent.kind, Some(RsFileType::Video));
    assert_eq!(permanent.referer, asked.referer);

    let other = RsRequest {
        url: "https://video.example/embed/abc123".into(),
        ..Default::default()
    };
    assert_eq!(permanent_request(&other), None);
}
