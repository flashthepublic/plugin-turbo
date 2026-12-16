//! Calls the built plugin on Turbo itself (`cargo build --release --target
//! wasm32-unknown-unknown` first): `TURBO_VIDEO=<a video's link> cargo test -- --ignored`.

use extism::*;
use rs_plugin_common_interfaces::{
    request::{RsRequest, RsRequestPluginRequest},
    RsFileType, RsRequestStatus,
};

fn build_plugin() -> Plugin {
    let wasm = Wasm::file("target/wasm32-unknown-unknown/release/plugin_turbo.wasm");
    let manifest = Manifest::new([wasm]).with_allowed_host("*");
    Plugin::new(&manifest, [], true).expect("Failed to create plugin")
}

fn process(plugin: &mut Plugin, url: &str) -> Result<RsRequest, Error> {
    call(plugin, "process", url)
}

fn call(plugin: &mut Plugin, export: &str, url: &str) -> Result<RsRequest, Error> {
    let input = RsRequestPluginRequest {
        request: RsRequest {
            url: url.into(),
            status: RsRequestStatus::NeedParsing,
            ..Default::default()
        },
        credential: None,
        params: None,
    };
    let input = serde_json::to_string(&input).unwrap();
    let output = plugin.call::<&str, &str>(export, &input)?;
    Ok(serde_json::from_str(output).unwrap())
}

#[test]
#[ignore = "calls Turbo"]
fn a_video_link_gives_its_signed_file() {
    let video = std::env::var("TURBO_VIDEO").expect("TURBO_VIDEO: a video's link");
    let mut plugin = build_plugin();
    let file = process(&mut plugin, &video).expect("its file");
    assert_eq!(file.status, RsRequestStatus::FinalPublic);
    assert_eq!(file.kind, Some(RsFileType::Video));
    assert!(file.url.starts_with("https://"), "{}", file.url);
    assert!(file.filename.is_some());
}

#[test]
fn other_links_are_not_its() {
    let mut plugin = build_plugin();
    let error = process(&mut plugin, "https://video.example/v/abc").unwrap_err();
    assert!(error.to_string().contains("Not supported"), "{error}");
}

#[test]
fn a_video_link_is_its_permanent_link() {
    let mut plugin = build_plugin();
    let link = "https://turbo.cr/embed/abc123";
    let permanent = call(&mut plugin, "request_permanent", link).expect("a permanent link");
    assert!(permanent.permanent);
    assert_eq!(permanent.url, link);
    assert_eq!(permanent.status, RsRequestStatus::Unprocessed);
    let error = call(&mut plugin, "request_permanent", "https://video.example/v/abc").unwrap_err();
    assert!(error.to_string().contains("Not supported"), "{error}");
}
