# WorldBox — Rust + Bevy 0.15 + WebAssembly God Simulator

An open-world **WorldBox (God Simulator)** MVP rebuilt in **Rust** with the **Bevy 0.15** game engine, compiled to **WebAssembly (WebGL2)** and hosted via a multithreaded gzip-enabled **Rust HTTP server**.

## Play it

- **On the web:** https://edwardloesch10-coder.github.io/worldbox-rs/ runs the whole town in your browser: the Northern California town, its 15 residents (Banker Bill included), the woodland critters, the areas off the edges of the map, and your own characters with their coins, gems, quests and notebook. Characters are saved in your browser. Connecting an AI to a character needs a game server, so it isn't available there.
- **Run your own (everything, including AI characters):**

  ```bash
  git clone https://github.com/edwardloesch10-coder/worldbox-rs
  cd worldbox-rs
  docker build -t worldbox . && docker run -p 8080:8080 worldbox
  ```

  Then open http://localhost:8080 (or your server's address). Without Docker: install Rust, then `cargo build -p worldbox-server --release && PORT=8080 ./target/release/worldbox-server web`. The page talks to the server it was loaded from; add `?api=<server address>` to use another one, or `?standalone` to run in the browser only.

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

## Agent Town (Personal AI Characters: Daily Routines + One-Time Ad-hoc Tasks)

Connect any personal AI client (Claude, ChatGPT, Antigravity, or custom MCP client) to `POST /mcp` to create a persistent character whose behavior runs 24/7 inside `worldbox-core` with zero continuous LLM token burn:

1. **Daily Routines (`set_routine`):** Non-overlapping 24h `HH:MM` blocks (midnight wrap-around supported) executed automatically every day.
2. **One-Time Ad-hoc Actions (`schedule_adhoc_action`):** Scheduled for a specific UTC timestamp (or `"now"`). Preempts the active routine when due, executes once (or expires after `ttl_seconds`), and automatically resumes the daily routine.
3. **Priority Stack:** `Emergency (Fire) > Ad-hoc > Routine > Idle`.

### Run with Supabase PostgreSQL

Apply [001_agent_town.sql](supabase/migrations/001_agent_town.sql) (also auto-applied on server startup) and start `worldbox-server` with your Supabase Postgres connection string:

```bash
DATABASE_URL="postgresql://postgres.<project-ref>:<password>@aws-0-<region>.pooler.supabase.com:5432/postgres" \
SUPABASE_URL="https://xkbhexrteplnywparwys.supabase.co" \
PORT=8080 cargo run -p worldbox-server -- web
```

If `DATABASE_URL` is omitted, `worldbox-server` runs with an automatic in-memory store for instant local testing.

