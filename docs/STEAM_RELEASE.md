# WorldBox Desktop & Steam Release Guide (Test Free First, Pay Last)

This repository packages WorldBox as a lightweight **Tauri 2** desktop app (`src-tauri/`) for **Windows, macOS, and Linux** that bundles your compiled Bevy 0.15 WebAssembly game + Start Screen + Notebook + Talk UI and connects to your live Render/Supabase backend by default (with `?standalone` offline mode still supported).

---

## Phase 1 & 2 — Free Multi-Platform Builds & Playtesting (\$0)

### 1. Build Installers Automatically on GitHub Actions (Free)
You do **not** need a Steamworks account or \$100 fee to build and distribute desktop installers:

1. Open your GitHub repository → **Actions** → **Build & Publish Free Desktop Releases (Windows, macOS, Linux)**.
2. Click **Run workflow** (or push a tag like `git tag v0.1.0-alpha.1 && git push origin v0.1.0-alpha.1`).
3. Wait for all 3 jobs to finish (`verify-and-build-wasm`, `build-desktop` for Windows/macOS/Linux, and `publish-release`).
4. Go to **Releases** on GitHub and download the installer for your machine:
   - **Windows:** `.exe` (NSIS) or `.msi`
   - **macOS (Apple Silicon):** `.dmg`
   - **Linux:** `.AppImage` or `.deb`

### 2. Test Inside the Real Steam Client for \$0
1. Install and run the downloaded WorldBox desktop app once to verify launch, `F11` fullscreen, sound/controls, and **Quit to desktop** on the Start Screen.
2. Open the **Steam** desktop client → **Games** → **Add a Non-Steam Game to My Library...** → browse to the installed WorldBox executable.
3. Launch WorldBox from Steam and verify:
   - **Steam Overlay (`Shift+Tab`)** opens and closes cleanly over the game.
   - Windowed / fullscreen (`F11` or `Alt+Enter`) transitions cleanly.
   - Reloading or traveling to neighboring worlds (including Dry Gulch) never 404s.
   - Character creation, Notebook rarity auras, and AI weapon crafting work end-to-end.

*(Optional local dev SDK check: once you add `steamworks-rs` later, placing a `steam_appid.txt` containing `480` next to the binary lets you test Steamworks API calls locally against Valve's free Spacewar dev app before paying \$100.)*

---

## Phase 3 — Switching to Official Steam Release (Only After Playtesting Passes)

Once everything works to your satisfaction:
1. Register a Steamworks Partner account at `partner.steamgames.com`, complete tax/payout paperwork, and pay the **\$100 Steam Direct fee** to receive your `AppID` and depot IDs.
2. Add optional `steamworks-rs` integration in `src-tauri/` with your real `AppID` (achievements, Steam Cloud, Rich Presence).
3. Add SteamPipe build scripts (`steam/app_build.vdf` + Windows/macOS/Linux depot VDFs) and store your dedicated Steam build-account credentials in GitHub Actions Secrets (`STEAM_USERNAME`, `STEAM_CONFIG_VDF`, `STEAM_APP_ID`).
4. Upload your first build to Steam's `beta` branch, complete Valve's store page & pre-release review checklist, and press **Release**.
