# CLAUDE.md — WorldBox-RS Engineering Guide

## Stack & Repository Layout
- `crates/worldbox-core`: Deterministic 2D world simulation, 240×150 Northern California town (`norcal-town`), 19 hi-res multi-room interiors, 7×7 neighboring worlds (`ways`), Dry Gulch crater, pixel-art validator/renderer, and `ItemRarity` system.
- `crates/worldbox-game`: Bevy 0.15 game client compiled to `wasm32-unknown-unknown` (loaded by `web/index.html` via `wasm-bindgen`). Bevy 0.15 `.chain()` tuple limit is 20 systems per group.
- `crates/worldbox-server`: Authoritative Axum HTTP/WebSocket + MCP server deployed on Render (`https://worldbox-server-h2hh.onrender.com`) backed by Supabase Postgres (`Dockerfile` builds this crate only).
- `web/`: Static frontend (`index.html`, `agent-town.js`, `local-play.js`, `map.html`, `404.html`, `ways.json`) deployed to GitHub Pages (`https://minzznguyen.github.io/worldbox-rs/`) and bundled into the desktop app.
- `src-tauri/`: Standalone Tauri 2 desktop shell (excluded from root Rust workspace so Render `Dockerfile` and server builds never require GTK/WebKit desktop libs).

## Non-Negotiable Invariants
1. **Single Source of Truth:** On `minzznguyen.github.io` and in the Tauri desktop app, default to the live Render backend (`https://worldbox-server-h2hh.onrender.com`). Server-free `STANDALONE` mode must remain opt-in via `?standalone`.
2. **Render Docker Isolation:** `Dockerfile` copies only `Cargo.toml`, `Cargo.lock`, `crates/worldbox-core`, `crates/worldbox-server`, `crates/worldbox-game/Cargo.toml`, and `supabase/`. Never add `src-tauri` to root `[workspace].members`.
3. **Desktop URL Routing:** Inside Tauri (`tauri://` or `http://tauri.localhost`), keep URLs at `/?world=<slug>` (never `/<slug>` path segments that 404 on reload).
4. **Mobile Touch Parity:** `Touch.identifier` on iOS Safari can be negative; normalize unsigned (`>>> 0`) in JS and parse signed (`i64`) in Rust. Keep `web/index.html` touch listeners compatible with Bevy UI taps.
5. **Rarity Consistency:** Common = `#409cff` (50%), Uncommon = `#38da72` (39%), Epic = `#ba55ff` (10%), Legendary = `#ffe830` (1%). Weapons are auto-prefixed (`Common/Uncommon/Epic/Legendary <X>`).

## Verification Commands
```bash
cargo test -p worldbox-core
cargo test -p worldbox-server
cargo check -p worldbox-game --target wasm32-unknown-unknown
cargo check --manifest-path src-tauri/Cargo.toml
node --check web/agent-town.js && node --check web/local-play.js
```
