# Turbo plugin for Redseat

A request plugin: a Turbo video's link, its page (`https://turbo.cr/v/<id>`) or its embed
(`https://turbo.cr/embed/<id>`), becomes its file, for the server to play or download.

- The file's link is the one Turbo's player asks for (`/api/sign?v=<id>`): it plays and
  downloads as it is, with no referer or cookie, for a few hours. It is `finalPublic`,
  not permanent, and marked a video, named as it was uploaded.
- The video's own link is its permanent link (`request_permanent`), `unprocessed`: the
  server keeps it and has this plugin sign it again when it downloads it. Adding a
  video needs it.
- A video Turbo no longer has answers 410, a rate limit 429; any other link is not this
  plugin's (404).
- When Turbo moves, put its new domain first in `DOMAINS` (`src/turbo.rs`).

The SimpCity plugin marks the videos embedded in a thread's posts as videos, with their
poster: with this plugin, they preview and import.

## Build and test

```
cargo build --release --target wasm32-unknown-unknown
cargo test                                            # the link and answer parsing
TURBO_VIDEO=<a video's link> cargo test -- --ignored  # the built plugin, on Turbo
```

A version bump of `Cargo.toml` on `main` publishes a release with
`plugin_turbo.wasm`. The version Redseat shows is the minor (0.N.0 is N): every release
bumps it.
