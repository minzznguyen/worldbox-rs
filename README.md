# WorldBox — Rust + Bevy 0.15 + WebAssembly God Simulator

An open-world **WorldBox (God Simulator)** MVP rebuilt in **Rust** with the **Bevy 0.15** game engine, compiled to **WebAssembly (WebGL2)** and hosted via a multithreaded gzip-enabled **Rust HTTP server**.

## Workspace Layout

- `crates/worldbox-core` — Pure Rust simulation engine (`160×100` procedural continents, cellular automata for fire/lava/rain/forests, 4 fantasy races, traits including `Genius`/`Stupid`/`Blessed`/`Cursed`/`Strong`, kingdoms with colored borders, tech levels, diplomacy & warfare, disasters).
- `crates/worldbox-game` — Bevy 0.15 WebGL2/WASM frontend: real-time `480×300` GPU pixel-art renderer, pan/zoom camera, categorized God Powers dock, brush sizes, time speed controls (`Pause / 1x / 3x / 8x`), live World Event Log, and Unit/Kingdom Inspector.
- `crates/worldbox-server` — Zero-dependency multithreaded Rust HTTP/1.1 static file server with automatic `Accept-Encoding: gzip` serving for fast `.wasm` delivery.
- `web/` — Hostable static site (`index.html` + `pkg/worldbox_game.js` + `pkg/worldbox_game_bg.wasm`).

## Build & Run

```bash
chmod +x build.sh
./build.sh
PORT=8080 ./target/release/worldbox-server web
```
