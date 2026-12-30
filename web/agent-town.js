// WorldBox Live Persistence, Realtime Agent Sync, Personality Cache & Beginner "Spawn your agent here" CTA
(function () {
  const SUPABASE_URL = "https://xkbhexrteplnywparwys.supabase.co";
  const SUPABASE_KEY = "sb_publishable_-8xukKbeX7bd-47Rivv-hw_S-g0iQe-";
  const DEFAULT_WORLD_ID = "agent-city";

  const params = new URLSearchParams(window.location.search);
  let currentWorldId = (
    window.__wbCurrentServerId ||
    params.get("world") ||
    ""
  )
    .toLowerCase()
    .replace(/[^a-z0-9_-]+/g, "-")
    .replace(/^-+|-+$/g, "");

  // Where the game server is: ?api= if given (and allowlisted), else the live Render backend.
  // Pass ?standalone to run the town in the browser via window.__wbLocalApi (local-play.js).
  const DEFAULT_RENDER_API = "https://worldbox-server-h2hh.onrender.com";
  function parseAllowedApiBase(raw) {
    if (!raw) return "";
    try {
      const u = new URL(String(raw).trim());
      const host = u.hostname.toLowerCase();
      const isLoopback = host === "localhost" || host === "127.0.0.1" || host === "[::1]";
      const isTrusted =
        (u.protocol === "https:" && host === "worldbox-server-h2hh.onrender.com") ||
        (isLoopback && (u.protocol === "http:" || u.protocol === "https:")) ||
        ((u.protocol === "http:" || u.protocol === "https:") && u.origin === window.location.origin);
      if (!isTrusted) return "";
      return `${u.origin}${u.pathname}`.replace(/\/+$/, "");
    } catch {
      return "";
    }
  }
  const SAFE_API_PARAM = parseAllowedApiBase(params.get("api"));
  // (A copy of the site published to run without any server says so itself: window.__wbServerFree.)
  const STANDALONE = !SAFE_API_PARAM && (params.has("standalone") || window.__wbServerFree === true);
  window.__wbStandalone = STANDALONE;
  const LOCAL_API_BASE = "https://local.worldbox";
  const AUTH_SERVER_HTTP = (
    SAFE_API_PARAM ||
    (STANDALONE ? LOCAL_API_BASE : DEFAULT_RENDER_API)
  ).replace(/\/$/, "");
  const AUTH_SERVER_WS = AUTH_SERVER_HTTP.replace(/^http/, "ws");
  let apiBase = AUTH_SERVER_HTTP;

  // The town clock (as worldbox_core::daytime): a town minute is a real second, a town day 24 real
  // minutes, the same in every world. Set right by the server's clock, not this computer's.
  // ?time=21:30 holds the page at that hour, to see how things look then.
  const TOWN_DAY_MS = 1440 * 1000;
  const heldTime = /^([01]?\d|2[0-3]):([0-5]\d)$/.exec(params.get("time") || "");
  let clockSkew = 0;
  window.__wbNowMs = () => {
    const now = Date.now() + clockSkew;
    return heldTime ? now - (now % TOWN_DAY_MS) + (Number(heldTime[1]) * 60 + Number(heldTime[2])) * 1000 : now;
  };
  const townMinute = () => Math.floor((window.__wbNowMs() % TOWN_DAY_MS) / 1000);
  if (!STANDALONE) {
    const asked = Date.now();
    fetch(`${AUTH_SERVER_HTTP}/api/time`)
      .then((res) => (res.ok ? res.json() : null))
      .then((t) => { if (t && t.now_ms) clockSkew = t.now_ms - (asked + Date.now()) / 2; })
      .catch(() => {});
  }

  window.__wbRestoreQueue = window.__wbRestoreQueue || [];
  window.__wbAgentSyncQueue = window.__wbAgentSyncQueue || [];
  window.__wbAgentPersonalities = window.__wbAgentPersonalities || {};
  window.__wbFlushSnapshotRequested = false;
  window.__wbAuthoritativeMode = !STANDALONE;
  window.__wbLatestAuthFrame = "";
  window.__wbLatestUnitDeltas = "";
  window.__wbUnitDeltaQueue = [];

  let latestSnap = null;
  let knownAgentIds = new Set();
  let completedTaskIds = new Set();
  let lastSavedRemoteTick = -1;
  let authWs = null;
  let authPingTimer = null;
  let authReconnectTimer = null;
  let worldStoppedByServer = false;
  let stoppedInfo = null;
  let stoppedCardDismissed = false;
  let serverOpenWorlds = [];
  let serverMaxOpen = 3;
  let serverConnState = "connecting"; // "connecting" | "live" | "stopped" | "restarting"
  let serverActionBusy = false;

  function escapeHtml(s) {
    return String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function supaHeaders() {
    return {
      "Content-Type": "application/json",
      apikey: SUPABASE_KEY,
      Authorization: `Bearer ${SUPABASE_KEY}`,
    };
  }

  function sanitizeField(s) {
    return String(s ?? "").replace(/[\t\r\n]+/g, " ").trim();
  }

  const SKILL_MD_URL = "https://raw.githubusercontent.com/minzznguyen/worldbox-rs/main/SKILL.md";

  function getCurrentServerId() {
    return window.__wbCurrentServerId || currentWorldId || DEFAULT_WORLD_ID;
  }

  function cacheAgentPersonalities(chars) {
    if (!Array.isArray(chars)) return;
    window.__wbAgentPersonalities = window.__wbAgentPersonalities || {};
    for (const c of chars) {
      const key = String(c?.name || "").trim().toLowerCase();
      if (!key) continue;
      if (c.personality || c.bio) {
        window.__wbAgentPersonalities[key] = {
          personality: String(c.personality || "").trim(),
          bio: String(c.bio || "").trim(),
        };
      }
    }
  }

  // ── Unified Top-Right "Spawn your agent here" Button & Beginner shadcn Modal ──
  const style = document.createElement("style");
  style.textContent = `
    #at-top-right {
      position: fixed;
      top: 10px;
      right: 10px;
      z-index: 46;
      display: flex;
      flex-direction: row;
      align-items: center;
      gap: 8px;
      pointer-events: none;
    }
    #at-top-right > * {
      pointer-events: auto;
    }
    #at-spawn-cta {
      height: 30px;
      padding: 0 12px;
      border-radius: 8px;
      background: rgba(42, 44, 48, 0.94);
      border: 1px solid rgba(97, 102, 112, 0.88);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      font-size: 0.76rem;
      font-weight: 800;
      letter-spacing: -0.01em;
      white-space: nowrap;
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 5px;
      box-shadow: 0 2px 12px rgba(0, 0, 0, 0.35), 0 0 14px rgba(255, 115, 0, 0.18);
      backdrop-filter: blur(10px);
      transition: transform 120ms ease, background 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
    }
    @keyframes atFireFlow {
      0%   { background-position: 0% 50%; }
      100% { background-position: 200% 50%; }
    }
    #at-spawn-cta span {
      background: linear-gradient(
        90deg,
        #fff257 0%,
        #ff9900 25%,
        #ff2a00 50%,
        #ff9900 75%,
        #fff257 100%
      );
      background-size: 200% 100%;
      animation: atFireFlow 2.4s linear infinite;
      -webkit-background-clip: text;
      background-clip: text;
      color: transparent;
      -webkit-text-fill-color: transparent;
      filter: drop-shadow(0 0 6px rgba(255, 128, 0, 0.55));
    }
    #at-spawn-cta:hover {
      background: rgba(56, 59, 65, 0.97);
      border-color: rgba(255, 153, 0, 0.8);
      box-shadow: 0 2px 14px rgba(0, 0, 0, 0.42), 0 0 20px rgba(255, 94, 0, 0.35);
      transform: translateY(-0.5px);
    }

    @media (max-width: 640px) {
      #at-top-right {
        top: max(8px, env(safe-area-inset-top));
        right: 8px;
        left: 8px;
        justify-content: flex-end;
        flex-wrap: wrap;
        gap: 6px;
      }
      #at-spawn-cta, .pc-top-btn {
        height: 34px;
        padding: 0 10px;
        font-size: 0.72rem;
      }
    }

    #at-spawn-modal-backdrop {
      position: fixed;
      inset: 0;
      z-index: 60;
      background: rgba(24, 25, 28, 0.72);
      backdrop-filter: blur(8px);
      display: none;
      align-items: center;
      justify-content: center;
      padding: 16px;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #at-spawn-modal-backdrop.open { display: flex; }
    .at-modal-card {
      width: 100%;
      max-width: 440px;
      background: #2a2c30;
      border: 1px solid #525660;
      border-radius: 12px;
      box-shadow: 0 24px 64px rgba(0, 0, 0, 0.65);
      color: #fafafa;
      padding: 18px 20px;
      display: flex;
      flex-direction: column;
      gap: 12px;
    }
    .at-modal-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
    }
    .at-modal-title {
      font-size: 1rem;
      font-weight: 600;
      letter-spacing: -0.02em;
      color: #fafafa;
      margin: 0;
    }
    .at-modal-sub {
      font-size: 0.8rem;
      color: #c2c6ce;
      margin: -4px 0 0;
    }
    .at-close {
      background: transparent;
      border: 1px solid transparent;
      border-radius: 6px;
      color: #c2c6ce;
      width: 24px;
      height: 24px;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      font-size: 1rem;
      line-height: 1;
      cursor: pointer;
      transition: background 120ms ease, color 120ms ease;
    }
    .at-close:hover { background: #3f424a; color: #fafafa; }
    .at-copy-box {
      background: #1f2125;
      border: 1px solid #454852;
      border-radius: 8px;
      padding: 11px 12px;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.76rem;
      color: #f1f3f5;
      overflow-wrap: anywhere;
      word-break: normal;
      line-height: 1.5;
    }
    .at-btn-row {
      display: flex;
      gap: 8px;
    }
    .at-btn {
      flex: 1;
      background: #fafafa;
      color: #1c1d20;
      border: 1px solid #fafafa;
      border-radius: 6px;
      padding: 8px 12px;
      font-weight: 600;
      font-size: 0.8rem;
      cursor: pointer;
      transition: background 120ms ease;
    }
    .at-btn:hover { background: #e4e4e7; border-color: #e4e4e7; }
    .at-btn-sec {
      background: #383a3f;
      color: #fafafa;
      border: 1px solid #525660;
      border-radius: 6px;
      padding: 8px 12px;
      font-weight: 500;
      font-size: 0.8rem;
      cursor: pointer;
      transition: background 120ms ease, border-color 120ms ease;
    }
    .at-btn-sec:hover { background: #494b51; border-color: #6b707c; }

    #at-stopped-overlay {
      position: fixed;
      inset: 0;
      z-index: 55;
      display: none;
      align-items: center;
      justify-content: center;
      padding: 16px;
      pointer-events: none;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #at-stopped-overlay.open {
      display: flex;
    }
    .at-stopped-card {
      pointer-events: auto;
      width: 100%;
      max-width: 420px;
      background: rgba(22, 24, 29, 0.96);
      border: 1px solid rgba(245, 158, 11, 0.65);
      border-radius: 14px;
      box-shadow: 0 24px 64px rgba(0, 0, 0, 0.72), 0 0 28px rgba(245, 158, 11, 0.14);
      backdrop-filter: blur(12px);
      color: #fafafa;
      padding: 18px 20px;
      display: flex;
      flex-direction: column;
      gap: 11px;
    }
    .at-stopped-badge {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      align-self: flex-start;
      font-size: 0.68rem;
      font-weight: 800;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      color: #fbbf24;
      background: rgba(245, 158, 11, 0.14);
      border: 1px solid rgba(245, 158, 11, 0.35);
      border-radius: 999px;
      padding: 3px 9px;
    }
    .at-stopped-title {
      margin: 0;
      font-size: 1.02rem;
      font-weight: 700;
      letter-spacing: -0.02em;
      color: #fafafa;
    }
    .at-stopped-reason {
      margin: 0;
      font-size: 0.8rem;
      line-height: 1.45;
      color: #d4d4d8;
    }
    .at-stopped-rooms {
      background: rgba(15, 17, 21, 0.85);
      border: 1px solid rgba(63, 66, 76, 0.8);
      border-radius: 8px;
      padding: 8px 10px;
      font-size: 0.74rem;
      color: #a1a1aa;
      display: flex;
      flex-direction: column;
      gap: 6px;
    }
    .at-stopped-chips {
      display: flex;
      flex-wrap: wrap;
      gap: 6px;
    }
    .at-room-chip {
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.72rem;
      color: #fde68a;
      background: rgba(39, 42, 50, 0.95);
      border: 1px solid rgba(97, 102, 112, 0.75);
      border-radius: 6px;
      padding: 2px 7px;
    }
    .at-btn-gold {
      flex: 1;
      background: #f59e0b;
      color: #18181b;
      border: 1px solid #fbbf24;
      border-radius: 7px;
      padding: 9px 14px;
      font-weight: 700;
      font-size: 0.82rem;
      cursor: pointer;
      transition: background 120ms ease, transform 120ms ease;
    }
    .at-btn-gold:hover:not(:disabled) {
      background: #fbbf24;
      transform: translateY(-0.5px);
    }
    .at-btn-gold:disabled {
      opacity: 0.6;
      cursor: wait;
    }
  `;
  document.head.appendChild(style);

  const topRight = document.createElement("div");
  topRight.id = "at-top-right";
  document.body.appendChild(topRight);
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    topRight.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }

  const stoppedOverlay = document.createElement("div");
  stoppedOverlay.id = "at-stopped-overlay";
  stoppedOverlay.setAttribute("role", "dialog");
  stoppedOverlay.setAttribute("aria-modal", "false");
  document.body.appendChild(stoppedOverlay);
  stoppedOverlay.addEventListener("keydown", (e) => e.stopPropagation());
  stoppedOverlay.addEventListener("wheel", (e) => e.stopPropagation());

  const spawnCta = document.createElement("button");
  spawnCta.id = "at-spawn-cta";
  spawnCta.innerHTML = `<span>+ Spawn your agent here</span>`;
  topRight.appendChild(spawnCta);

  const spawnModal = document.createElement("div");
  spawnModal.id = "at-spawn-modal-backdrop";
  spawnModal.setAttribute("role", "dialog");
  spawnModal.setAttribute("aria-modal", "true");
  document.body.appendChild(spawnModal);
  spawnModal.addEventListener("keydown", (e) => e.stopPropagation());
  spawnModal.addEventListener("wheel", (e) => e.stopPropagation());
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    spawnModal.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  spawnModal.addEventListener("click", (e) => {
    if (e.target === spawnModal) spawnModal.classList.remove("open");
  });

  function renderServerControls() {
    const activeWid = window.__wbCurrentServerId || currentWorldId;
    if (!activeWid) {
      stoppedOverlay.classList.remove("open");
      return;
    }
    const wid = activeWid;

    if (worldStoppedByServer && !stoppedCardDismissed) {
      const info = stoppedInfo || {};
      const activeList = Array.isArray(info.open_worlds) ? info.open_worlds : serverOpenWorlds;
      const maxOpen = Number(info.max_open) || serverMaxOpen || 3;
      const reason =
        info.reason ||
        `This room server is stopped (max ${maxOpen} active room servers in dev mode).`;
      const chipsHtml =
        activeList.length > 0
          ? activeList.map((r) => `<span class="at-room-chip">${escapeHtml(r)}</span>`).join("")
          : `<span class="at-room-chip">None running</span>`;

      stoppedOverlay.innerHTML = `
        <div class="at-stopped-card">
          <div class="at-stopped-badge">● Room Server Stopped</div>
          <h2 class="at-stopped-title">Room "${escapeHtml(wid)}" is currently stopped</h2>
          <p class="at-stopped-reason">${escapeHtml(reason)}</p>
          <div class="at-stopped-rooms">
            <div>Active room servers (${activeList.length}/${maxOpen} dev limit):</div>
            <div class="at-stopped-chips">${chipsHtml}</div>
          </div>
          <div class="at-btn-row">
            <button type="button" class="at-btn-gold" id="at-overlay-restart" ${serverActionBusy ? "disabled" : ""}>
              ${serverActionBusy ? "Restarting Server…" : "↻ Restart Server"}
            </button>
            <button type="button" class="at-btn-sec" id="at-overlay-dismiss">View Snapshot</button>
          </div>
        </div>
      `;
      stoppedOverlay.classList.add("open");
      stoppedOverlay.querySelector("#at-overlay-restart")?.addEventListener("click", () => restartRoomServer(wid));
      stoppedOverlay.querySelector("#at-overlay-dismiss")?.addEventListener("click", () => {
        stoppedCardDismissed = true;
        stoppedOverlay.classList.remove("open");
      });
    } else {
      stoppedOverlay.classList.remove("open");
    }
  }

  function enterStoppedState(info) {
    worldStoppedByServer = true;
    stoppedCardDismissed = false;
    stoppedInfo = info || {};
    if (Array.isArray(stoppedInfo.open_worlds)) {
      serverOpenWorlds = stoppedInfo.open_worlds;
    }
    if (Number(stoppedInfo.max_open) > 0) {
      serverMaxOpen = Number(stoppedInfo.max_open);
    }
    serverConnState = "stopped";
    if (authReconnectTimer) {
      clearTimeout(authReconnectTimer);
      authReconnectTimer = null;
    }
    if (authPingTimer) {
      clearInterval(authPingTimer);
      authPingTimer = null;
    }
    if (authWs) {
      try { authWs.onclose = null; authWs.close(); } catch {}
      authWs = null;
    }
    renderServerControls();
  }

  async function restartRoomServer(rawWid) {
    if (STANDALONE) return;
    const wid = rawWid || getCurrentServerId();
    if (!wid || serverActionBusy) return;
    serverActionBusy = true;
    serverConnState = "restarting";
    renderServerControls();
    try {
      const res = await fetch(`${AUTH_SERVER_HTTP}/api/worlds/${encodeURIComponent(wid)}/restart`, {
        method: "POST",
      });
      if (res.ok) {
        const data = await res.json().catch(() => ({}));
        if (Array.isArray(data.open_worlds)) serverOpenWorlds = data.open_worlds;
        if (Number(data.max_open_worlds) > 0) serverMaxOpen = Number(data.max_open_worlds);
        worldStoppedByServer = false;
        stoppedInfo = null;
        stoppedCardDismissed = false;
        serverConnState = "connecting";
        serverActionBusy = false;
        renderServerControls();
        connectAuthoritativeServer(wid);
        return;
      }
    } catch {}
    serverActionBusy = false;
    serverConnState = worldStoppedByServer ? "stopped" : "connecting";
    renderServerControls();
  }

  async function stopRoomServer(rawWid) {
    if (STANDALONE) return;
    const wid = rawWid || getCurrentServerId();
    if (!wid || serverActionBusy) return;
    serverActionBusy = true;
    renderServerControls();
    try {
      const res = await fetch(`${AUTH_SERVER_HTTP}/api/worlds/${encodeURIComponent(wid)}/stop`, {
        method: "POST",
      });
      const data = res.ok ? await res.json().catch(() => ({})) : {};
      serverActionBusy = false;
      enterStoppedState({
        world_id: wid,
        reason: "Stopped by user. Click Restart Server whenever you want to bring this room back online.",
        max_open: Number(data.max_open_worlds) || serverMaxOpen,
        open_worlds: Array.isArray(data.open_worlds) ? data.open_worlds : serverOpenWorlds.filter((r) => r !== wid),
      });
      return;
    } catch {}
    serverActionBusy = false;
    renderServerControls();
  }

  renderServerControls();

  function renderSpawnModal() {
    const serverId = getCurrentServerId();
    const promptText = `Read ${SKILL_MD_URL} and spawn my character in server "${serverId}" (ask me for name & personality if I haven't provided them).`;
    spawnModal.innerHTML = `
      <div class="at-modal-card">
        <div class="at-modal-head">
          <h2 class="at-modal-title">Spawn Your AI Agent</h2>
          <button class="at-close" id="at-modal-close" aria-label="Close">&times;</button>
        </div>
        <div class="at-modal-sub">Paste this into ChatGPT, Claude, Gemini, or any AI:</div>
        <div class="at-copy-box" id="at-modal-prompt">${escapeHtml(promptText)}</div>
        <div class="at-btn-row">
          <button class="at-btn" id="at-modal-copy-prompt">Copy and paste to your AI</button>
        </div>
      </div>
    `;
    spawnModal.querySelector("#at-modal-close")?.addEventListener("click", () => spawnModal.classList.remove("open"));
    spawnModal.querySelector("#at-modal-copy-prompt")?.addEventListener("click", (e) => {
      navigator.clipboard?.writeText(promptText);
      e.currentTarget.textContent = "Copied!";
    });
  }

  spawnCta.addEventListener("click", () => {
    renderSpawnModal();
    spawnModal.classList.add("open");
  });

  // ── World Server Registration & Persistent Snapshot / Live Agent Sync ──

  async function ensureWorldExists(slug, displayName) {
    if (STANDALONE) return;
    try {
      const res = await fetch(`${apiBase}/api/worlds`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ world_id: slug, name: displayName || slug }),
      });
      if (res.ok) return;
    } catch {}
    await fetch(`${SUPABASE_URL}/rest/v1/rpc/create_agent_world`, {
      method: "POST",
      headers: supaHeaders(),
      body: JSON.stringify({ p_world_id: slug, p_name: displayName || slug }),
    }).catch(() => {});
  }

  function formatAgentLines(chars, routines, dueTasks) {
    const lines = [];
    const charById = new Map();
    for (const c of chars || []) {
      charById.set(c.id, c);
      const myRoutines = (routines || [])
        .filter((r) => r.character_id === c.id)
        .map((r) => {
          const poi = sanitizeField(r.action_params?.target_poi || "");
          return `${r.start_minute},${r.end_minute},${sanitizeField(r.action_type)},${poi}`;
        })
        .join(";");
      lines.push(
        `A\t${sanitizeField(c.name)}\t${sanitizeField(c.race || "Human")}\t${c.home_x ?? 80}\t${c.home_y ?? 50}\t${myRoutines}`
      );
    }
    const matchedTasks = [];
    for (const t of dueTasks || []) {
      const ch = charById.get(t.character_id);
      if (!ch || completedTaskIds.has(t.id)) continue;
      const paramsObj = t.action_params || {};
      let target = "";
      if (Number.isFinite(Number(paramsObj.x)) && Number.isFinite(Number(paramsObj.y))) {
        target = `${Math.round(Number(paramsObj.x))},${Math.round(Number(paramsObj.y))}`;
      } else {
        target = sanitizeField(paramsObj.target_character || paramsObj.target_poi || "");
      }
      const msg = sanitizeField(paramsObj.message || "");
      lines.push(
        `H\t${sanitizeField(ch.name)}\t${sanitizeField(t.action_type)}\t${target}\t${msg}`
      );
      matchedTasks.push({ id: t.id, speaker: ch.name, message: msg });
    }
    return { lines, matchedTasks };
  }

  function connectAuthoritativeServer(wid) {
    if (STANDALONE) return;
    if (!wid || worldStoppedByServer) return;
    if (authReconnectTimer) {
      clearTimeout(authReconnectTimer);
      authReconnectTimer = null;
    }
    if (authPingTimer) {
      clearInterval(authPingTimer);
      authPingTimer = null;
    }
    if (authWs) {
      try { authWs.onclose = null; authWs.close(); } catch {}
      authWs = null;
    }
    window.__wbLatestAuthFrame = "";
    window.__wbLatestUnitDeltas = "";
    window.__wbUnitDeltaQueue = [];
    serverConnState = "connecting";
    renderServerControls();

    try {
      const wsUrl = `${AUTH_SERVER_WS}/ws/worlds/${encodeURIComponent(wid)}`;
      const ws = new WebSocket(wsUrl);
      authWs = ws;

      ws.onopen = () => {
        if (authWs !== ws) return;
        authPingTimer = setInterval(() => {
          if (authWs === ws && ws.readyState === WebSocket.OPEN && document.visibilityState !== "hidden") {
            ws.send(JSON.stringify({ type: "ping" }));
          }
        }, 25000);
      };

      ws.onmessage = (ev) => {
        if (authWs !== ws) return;
        try {
          const msg = JSON.parse(ev.data);
          if (msg.type === "world_stopped") {
            enterStoppedState(msg);
            return;
          }
          if (msg.type === "snapshot") {
            if (Array.isArray(msg.open_worlds)) serverOpenWorlds = msg.open_worlds;
            if (Number(msg.max_open_worlds) > 0) serverMaxOpen = Number(msg.max_open_worlds);
            worldStoppedByServer = false;
            stoppedInfo = null;
            serverConnState = "live";
            renderServerControls();
          } else if (msg.type === "world_state" && typeof msg.state_b64 === "string" && msg.state_b64.length > 0) {
            window.__wbAuthoritativeMode = true;
            window.__wbRestorePending = false;
            window.__wbLatestAuthFrame = `${msg.state_b64}\n${msg.theme_line || ""}`;
            if (serverConnState !== "live") {
              worldStoppedByServer = false;
              stoppedInfo = null;
              serverConnState = "live";
              renderServerControls();
            }
          } else if (msg.type === "unit_deltas" && Array.isArray(msg.units)) {
            window.__wbAuthoritativeMode = true;
            const rows = [`${Number(msg.tick) || 0}\t${Number(msg.sim_speed) || 0}`];
            for (const u of msg.units) {
              const hx = Array.isArray(u.inside_home) ? u.inside_home[0] : -1;
              const hy = Array.isArray(u.inside_home) ? u.inside_home[1] : -1;
              rows.push(
                `${u.id}\t${u.x}\t${u.y}\t${u.hp}\t${u.wood}\t${u.stone}\t${u.has_boat ? 1 : 0}\t${u.attack_flash || 0}\t${hx}\t${hy}\t${u.home_room_x || 0}\t${u.home_room_y || 0}`
              );
            }
            const encoded = rows.join("\n");
            window.__wbLatestUnitDeltas = encoded;
            if (!Array.isArray(window.__wbUnitDeltaQueue)) window.__wbUnitDeltaQueue = [];
            window.__wbUnitDeltaQueue.push(encoded);
            if (window.__wbUnitDeltaQueue.length > 12) {
              window.__wbUnitDeltaQueue.splice(0, window.__wbUnitDeltaQueue.length - 12);
            }
            if (serverConnState !== "live") {
              serverConnState = "live";
              renderServerControls();
            }
          }
        } catch {}
      };

      ws.onerror = () => {
        if (authWs !== ws) return;
        try { ws.close(); } catch {}
      };

      ws.onclose = () => {
        if (authWs !== ws) return;
        if (authPingTimer) {
          clearInterval(authPingTimer);
          authPingTimer = null;
        }
        if (worldStoppedByServer) {
          serverConnState = "stopped";
          renderServerControls();
          return;
        }
        serverConnState = "connecting";
        renderServerControls();
        const activeWid = window.__wbCurrentServerId || currentWorldId;
        if (activeWid === wid) {
          authReconnectTimer = setTimeout(() => {
            if (!worldStoppedByServer && (window.__wbCurrentServerId || currentWorldId) === wid) {
              connectAuthoritativeServer(wid);
            }
          }, 2000);
        }
      };
    } catch {}
  }

  window.__wbSendAuthSpeed = (speed) => {
    if (authWs && authWs.readyState === WebSocket.OPEN) {
      try {
        authWs.send(JSON.stringify({ type: "set_speed", speed: Number(speed) || 0 }));
      } catch {}
    }
  };

  window.__wbSendAuthEquip = (unitId, itemName) => {
    if (authWs && authWs.readyState === WebSocket.OPEN) {
      try {
        authWs.send(
          JSON.stringify({
            type: "equip_item",
            unit_id: Number(unitId) || 0,
            item_name: String(itemName || ""),
          })
        );
      } catch {}
    }
  };

  window.__wbSendAuthToggleHome = (unitId, enter, hx, hy) => {
    if (authWs && authWs.readyState === WebSocket.OPEN) {
      try {
        authWs.send(
          JSON.stringify({
            type: "toggle_home",
            unit_id: Number(unitId) || 0,
            enter: Boolean(enter),
            hx: Number(hx) || 0,
            hy: Number(hy) || 0,
          })
        );
      } catch {}
    }
  };

  // Strictly read-only browser camera: the cloud server + database is the ONLY source of truth.
  // The browser never writes snapshots to Supabase or localStorage.
  window.__wbOnWorldSnapshot = () => {};

  window.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") {
      const wid = window.__wbCurrentServerId || currentWorldId;
      if (!wid || worldStoppedByServer) return;
      if (!authWs || authWs.readyState !== WebSocket.OPEN) {
        connectAuthoritativeServer(wid);
      } else {
        try {
          authWs.send(JSON.stringify({ type: "sync_now" }));
        } catch {}
      }
    }
  });
  window.addEventListener("online", () => {
    const wid = window.__wbCurrentServerId || currentWorldId;
    if (wid && !worldStoppedByServer) connectAuthoritativeServer(wid);
  });

  async function markAdhocCompleted(tasks) {
    for (const t of tasks) {
      completedTaskIds.add(t.id);
      fetch(`${SUPABASE_URL}/rest/v1/rpc/complete_agent_adhoc`, {
        method: "POST",
        headers: supaHeaders(),
        body: JSON.stringify({
          p_task_id: t.id,
          p_speaker: t.speaker,
          p_message: t.message || null,
        }),
      }).catch(() => {});
    }
  }

  window.__wbLoadPersistentWorld = async (serverId) => {
    if (STANDALONE) { window.__wbRestorePending = false; return; }
    const wid = String(serverId || currentWorldId || DEFAULT_WORLD_ID)
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, "-")
      .replace(/^-+|-+$/g, "")
      .slice(0, 48) || DEFAULT_WORLD_ID;

    currentWorldId = wid;
    window.__wbCurrentServerId = wid;
    localStorage.setItem("wb_agent_world_id", wid);
    knownAgentIds.clear();
    lastSavedRemoteTick = -1;
    worldStoppedByServer = false;
    stoppedInfo = null;
    stoppedCardDismissed = false;
    serverConnState = "connecting";
    renderServerControls();

    // Immediately connect to the authoritative Render simulation server!
    connectAuthoritativeServer(wid);

    const enc = encodeURIComponent(wid);
    const nowIso = encodeURIComponent(new Date().toISOString());
    const headers = supaHeaders();

    let remoteSnap = null;
    let chars = [];
    let routines = [];
    let dueTasks = [];

    try {
      const [snapRes, charsRes, routinesRes, adhocRes] = await Promise.all([
        fetch(`${SUPABASE_URL}/rest/v1/world_snapshots?world_id=eq.${enc}&select=state_b64,theme_line,tick_count,saved_at`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/characters?world_id=eq.${enc}&select=id,name,race,bio,personality,home_x,home_y`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/routine_blocks?select=character_id,start_minute,end_minute,action_type,action_params`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/adhoc_tasks?status=eq.pending&execute_at=lte.${nowIso}&select=id,character_id,action_type,action_params,execute_at&order=execute_at.asc`, { headers }),
      ]);
      if (snapRes.ok) {
        const arr = await snapRes.json();
        if (Array.isArray(arr) && arr.length > 0) remoteSnap = arr[0];
      }
      if (charsRes.ok) chars = await charsRes.json();
      if (routinesRes.ok) routines = await routinesRes.json();
      if (adhocRes.ok) dueTasks = await adhocRes.json();
    } catch {}

    cacheAgentPersonalities(chars);
    for (const c of chars) knownAgentIds.add(c.id);

    // Cloud DB is the sole source of truth (never read/write localStorage snapshots).
    // Seed initial visual frame from Supabase if Render WebSocket hasn't delivered its first frame yet.
    if (remoteSnap?.state_b64 && !window.__wbLatestAuthFrame) {
      window.__wbLatestAuthFrame = `${remoteSnap.state_b64}\n${remoteSnap.theme_line || ""}`;
    }
    window.__wbRestorePending = false;
    return !!remoteSnap;
  };

  let syncInFlight = false;
  let lastRoutineSig = "";
  async function syncLiveAgentsNow() {
    if (STANDALONE) return;
    const wid = window.__wbCurrentServerId || currentWorldId;
    if (!wid || syncInFlight || document.visibilityState === "hidden") return;
    syncInFlight = true;
    try {
      const enc = encodeURIComponent(wid);
      const headers = supaHeaders();
      if (window.__wbAuthoritativeMode) {
        const charsRes = await fetch(
          `${SUPABASE_URL}/rest/v1/characters?world_id=eq.${enc}&select=id,name,bio,personality`,
          { headers }
        );
        if (charsRes.ok) {
          cacheAgentPersonalities(await charsRes.json());
        }
        return;
      }

      const nowIso = encodeURIComponent(new Date().toISOString());
      const [charsRes, routinesRes, adhocRes] = await Promise.all([
        fetch(`${SUPABASE_URL}/rest/v1/characters?world_id=eq.${enc}&select=id,name,race,bio,personality,home_x,home_y`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/routine_blocks?select=character_id,start_minute,end_minute,action_type,action_params`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/adhoc_tasks?status=eq.pending&execute_at=lte.${nowIso}&select=id,character_id,action_type,action_params,execute_at&order=execute_at.asc`, { headers }),
      ]);
      if (!charsRes.ok) return;
      const chars = await charsRes.json();
      cacheAgentPersonalities(chars);
      const routines = routinesRes.ok ? await routinesRes.json() : [];
      const dueTasks = adhocRes.ok ? await adhocRes.json() : [];

      const charIdSet = new Set(chars.map((c) => c.id));
      const worldRoutines = routines.filter((r) => charIdSet.has(r.character_id));
      const routineSig = JSON.stringify(worldRoutines);
      const routinesChanged = lastRoutineSig !== "" && routineSig !== lastRoutineSig;
      lastRoutineSig = routineSig;

      const newChars = chars.filter((c) => !knownAgentIds.has(c.id));
      const { lines, matchedTasks } = formatAgentLines(
        newChars.length > 0 || dueTasks.length > 0 || routinesChanged ? chars : [],
        worldRoutines,
        dueTasks
      );
      if (newChars.length > 0 || matchedTasks.length > 0 || routinesChanged) {
        for (const c of newChars) knownAgentIds.add(c.id);
        window.__wbAgentSyncQueue.push([String(townMinute()), ...lines].join("\n"));
        if (matchedTasks.length > 0) {
          markAdhocCompleted(matchedTasks);
        }
      }
    } catch {}
    finally {
      syncInFlight = false;
    }
  }

  let supaWs = null;
  let supaHeartbeat = null;
  function connectSupabaseRealtime() {
    if (STANDALONE) return;
    if (supaHeartbeat) {
      clearInterval(supaHeartbeat);
      supaHeartbeat = null;
    }
    if (supaWs) {
      try { supaWs.close(); } catch {}
      supaWs = null;
    }
    const activeWid = window.__wbCurrentServerId || currentWorldId;
    if (!activeWid) return;
    try {
      const rtUrl =
        SUPABASE_URL.replace(/^http/, "ws") +
        `/realtime/v1/websocket?apikey=${encodeURIComponent(SUPABASE_KEY)}&vsn=1.0.0`;
      supaWs = new WebSocket(rtUrl);
      let ref = 1;
      supaWs.onopen = () => {
        const wid = window.__wbCurrentServerId || currentWorldId;
        if (!wid) return;
        supaWs.send(
          JSON.stringify({
            topic: `realtime:public:world:${wid}`,
            event: "phx_join",
            payload: {
              config: {
                postgres_changes: [
                  { event: "*", schema: "public", table: "characters", filter: `world_id=eq.${wid}` },
                  { event: "*", schema: "public", table: "routine_blocks" },
                  { event: "INSERT", schema: "public", table: "adhoc_tasks" },
                ],
              },
            },
            ref: String(ref++),
          })
        );
        supaHeartbeat = setInterval(() => {
          if (supaWs && supaWs.readyState === WebSocket.OPEN) {
            supaWs.send(
              JSON.stringify({
                topic: "phoenix",
                event: "heartbeat",
                payload: {},
                ref: String(ref++),
              })
            );
          }
        }, 25000);
      };
      supaWs.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data);
          if (msg.event === "postgres_changes") {
            if (!worldStoppedByServer && authWs && authWs.readyState === WebSocket.OPEN) {
              authWs.send(JSON.stringify({ type: "sync_now" }));
            }
            syncLiveAgentsNow();
          }
        } catch {}
      };
      supaWs.onclose = () => {
        setTimeout(() => {
          if (document.visibilityState !== "hidden") connectSupabaseRealtime();
        }, 5000);
      };
    } catch {}
  }

  window.__wbSetWorldServer = async (serverId, displayName, createIfMissing = true) => {
    const clean = String(serverId || "")
      .toLowerCase()
      .replace(/[^a-z0-9_-]+/g, "-")
      .replace(/^-+|-+$/g, "")
      .slice(0, 48);
    if (!clean) return;
    if (STANDALONE) {
      currentWorldId = clean;
      window.__wbCurrentServerId = clean;
      localStorage.setItem("wb_agent_world_id", clean);
      (window.__wbLocalWorldQueue = window.__wbLocalWorldQueue || []).push(clean);
      return;
    }
    currentWorldId = clean;
    window.__wbCurrentServerId = clean;
    localStorage.setItem("wb_agent_world_id", clean);
    knownAgentIds.clear();
    lastRoutineSig = "";
    lastSavedRemoteTick = -1;
    worldStoppedByServer = false;
    stoppedInfo = null;
    stoppedCardDismissed = false;
    serverConnState = "connecting";
    renderServerControls();
    window.__wbAgentSyncQueue.length = 0;
    if (createIfMissing) {
      await ensureWorldExists(clean, displayName);
    }
    connectAuthoritativeServer(clean);
    connectSupabaseRealtime();
    syncLiveAgentsNow();
  };

  setInterval(syncLiveAgentsNow, 3000);

  if (window.__wbPendingRestoreServerId) {
    const pendingId = window.__wbPendingRestoreServerId;
    window.__wbPendingRestoreServerId = null;
    window.__wbLoadPersistentWorld(pendingId);
  }

  if (window.__wbCurrentServerId || currentWorldId) {
    connectAuthoritativeServer(window.__wbCurrentServerId || currentWorldId);
    connectSupabaseRealtime();
    setTimeout(syncLiveAgentsNow, 800);
  }

  // ── Player Characters ("+ New character", "My characters"), RPG Sheet & "Talk to NAME" ──
  const pcStyle = document.createElement("style");
  pcStyle.textContent = `
    .pc-top-btn {
      height: 30px; padding: 0 12px;
      border-radius: 8px; background: rgba(42, 44, 48, 0.94); color: #fafafa;
      border: 1px solid rgba(97, 102, 112, 0.88);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      font-size: 0.76rem; font-weight: 700; white-space: nowrap; cursor: pointer;
      box-shadow: 0 2px 12px rgba(0, 0, 0, 0.35); backdrop-filter: blur(10px);
    }
    .pc-top-btn:hover { background: rgba(56, 59, 65, 0.97); border-color: #8a8f9a; }
    .pc-backdrop {
      position: fixed; inset: 0; z-index: 60; background: rgba(24, 25, 28, 0.72);
      backdrop-filter: blur(8px); display: none; align-items: center; justify-content: center;
      padding: 16px; font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    .pc-backdrop.open { display: flex; }
    .pc-card { max-width: 520px; max-height: calc(100vh - 32px); overflow-y: auto; }
    .pc-label { font-size: 0.72rem; color: #c2c6ce; font-weight: 600; margin-bottom: 4px; display: block; }
    .pc-input, .pc-select, .pc-text {
      width: 100%; box-sizing: border-box; background: #1f2125; color: #fafafa;
      border: 1px solid #454852; border-radius: 6px; padding: 8px 10px; font: inherit; font-size: 0.85rem;
    }
    .pc-text { min-height: 56px; resize: vertical; }
    .pc-input:focus, .pc-select:focus, .pc-text:focus { outline: none; border-color: #9aa0ab; }
    .pc-err { color: #ff8f8f; font-size: 0.8rem; min-height: 1em; }
    .pc-note { font-size: 0.78rem; color: #c2c6ce; line-height: 1.45; }
    .pc-row { display: flex; gap: 8px; align-items: center; }
    .pc-pill { font-size: 0.7rem; font-weight: 700; padding: 3px 8px; border-radius: 999px; white-space: nowrap; }
    .pc-pill.wait { background: #4a3b1c; color: #ffd27a; }
    .pc-pill.live { background: #1c4a2a; color: #8ff0ae; }
    .pc-section { font-size: 0.68rem; font-weight: 700; letter-spacing: 0.06em; color: #9aa0ab; text-transform: uppercase; margin-top: 4px; }
    .pc-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
    .pc-tile { background: #1f2125; border: 1px solid #3c3f47; border-radius: 8px; padding: 8px 10px; }
    .pc-tile .k { font-size: 0.68rem; color: #9aa0ab; }
    .pc-tile .v { font-size: 1.05rem; font-weight: 700; color: #fafafa; margin-top: 2px; }
    .pc-money { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
    .pc-money .v.gold { color: #ffd45e; }
    .pc-money .v.gems { color: #8fd8ff; }
    .pc-money .v.xp { color: #c7a8ff; }
    .pc-bar { height: 6px; background: #3a3d45; border-radius: 3px; overflow: hidden; margin-top: 6px; }
    .pc-bar > i { display: block; height: 100%; background: #c7a8ff; }
    .pc-attr { display: grid; grid-template-columns: 92px 1fr 26px; gap: 8px; align-items: center; font-size: 0.8rem; }
    .pc-attr .bar { height: 8px; background: #3a3d45; border-radius: 4px; overflow: hidden; }
    .pc-attr .bar > i { display: block; height: 100%; background: #9fd36b; }
    .pc-attr .n { text-align: right; font-weight: 700; }
    .pc-slot { background: #1f2125; border: 1px dashed #4a4e58; border-radius: 8px; padding: 7px 9px; min-height: 40px; }
    .pc-slot .k { font-size: 0.66rem; color: #9aa0ab; text-transform: capitalize; }
    .pc-slot .v { font-size: 0.8rem; color: #fafafa; margin-top: 2px; }
    .pc-slot .v.empty { color: #6d727d; }
    .pc-slot.pc-rarity-common { border: 1.5px solid #409cff; background: rgba(64, 156, 255, 0.12); box-shadow: 0 0 10px rgba(64, 156, 255, 0.28); }
    .pc-slot.pc-rarity-uncommon { border: 1.5px solid #38da72; background: rgba(56, 218, 114, 0.12); box-shadow: 0 0 10px rgba(56, 218, 114, 0.30); }
    .pc-slot.pc-rarity-epic { border: 1.5px solid #ba55ff; background: rgba(186, 85, 255, 0.15); box-shadow: 0 0 12px rgba(186, 85, 255, 0.38); }
    .pc-slot.pc-rarity-legendary { border: 1.5px solid #ffe830; background: rgba(255, 232, 48, 0.16); box-shadow: 0 0 14px rgba(255, 232, 48, 0.48); }
    .pc-rarity-tag { font-weight: 700; text-transform: uppercase; font-size: 0.6rem; letter-spacing: 0.04em; margin-right: 4px; }
    .pc-rarity-tag.common { color: #68b4ff; }
    .pc-rarity-tag.uncommon { color: #5ae88a; }
    .pc-rarity-tag.epic { color: #d084ff; }
    .pc-rarity-tag.legendary { color: #fff05a; }
    .pc-list-item {
      display: flex; justify-content: space-between; align-items: center; gap: 10px;
      background: #1f2125; border: 1px solid #3c3f47; border-radius: 8px; padding: 10px 12px; cursor: pointer;
      color: #fafafa; text-align: left; width: 100%; font: inherit;
    }
    .pc-list-item:hover { border-color: #8a8f9a; }
    .pc-list-item .nm { font-weight: 700; font-size: 0.9rem; }
    .pc-list-item .sub { font-size: 0.74rem; color: #9aa0ab; margin-top: 2px; }
    .pc-list-row { display: flex; gap: 8px; align-items: stretch; }
    .pc-list-row .pc-list-item { flex: 1; }
    .pc-talk-mini { flex: 0 0 auto; }
    #pc-talk {
      position: fixed; right: 12px; bottom: 12px; width: 380px; height: min(520px, calc(100vh - 70px));
      z-index: 55; display: none; flex-direction: column; background: rgba(27, 28, 31, 0.97);
      border: 1px solid #4a4e58; border-radius: 12px; box-shadow: 0 18px 48px rgba(0, 0, 0, 0.55);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #fafafa;
      overflow: hidden;
    }
    #pc-talk.open { display: flex; }
    #pc-talk .t-head { display: flex; align-items: center; gap: 10px; padding: 12px 14px; border-bottom: 1px solid #3a3d45; }
    #pc-talk .t-name { font-weight: 700; font-size: 0.95rem; flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #pc-talk .t-status { font-size: 0.72rem; color: #c2c6ce; display: flex; align-items: center; gap: 6px; white-space: nowrap; }
    #pc-talk .dot { width: 8px; height: 8px; border-radius: 50%; background: #7a7f8a; }
    #pc-talk .dot.on { background: #4ade80; box-shadow: 0 0 6px #4ade80; }
    #pc-talk .dot.away { background: #f5b942; }
    #pc-talk .t-note { margin: 10px 12px 0; padding: 9px 11px; border-radius: 8px; background: #2c2a1f; border: 1px solid #5c4f25;
      font-size: 0.76rem; color: #f3dfa6; line-height: 1.45; max-height: 230px; overflow-y: auto; }
    #pc-talk .t-note .pc-note { color: #f3dfa6; margin-top: 6px; }
    #pc-talk .t-note .at-copy-box { font-size: 0.7rem; margin-top: 4px; }
    #pc-talk .t-note button { margin-top: 6px; }
    #pc-talk .t-log { flex: 1; overflow-y: auto; padding: 12px; display: flex; flex-direction: column; gap: 8px; }
    #pc-talk .msg { max-width: 82%; padding: 8px 11px; border-radius: 12px; font-size: 0.86rem; line-height: 1.4; white-space: pre-wrap; overflow-wrap: anywhere; }
    #pc-talk .msg.you { align-self: flex-end; background: #2f5bd3; color: #fff; border-bottom-right-radius: 4px; }
    #pc-talk .msg.agent { align-self: flex-start; background: #33363d; border-bottom-left-radius: 4px; }
    #pc-talk .meta { font-size: 0.66rem; color: #9aa0ab; margin-top: -4px; }
    #pc-talk .meta.you { align-self: flex-end; }
    #pc-talk .meta.agent { align-self: flex-start; }
    #pc-talk .t-empty { color: #9aa0ab; font-size: 0.8rem; text-align: center; margin: auto 10px; line-height: 1.5; }
    #pc-talk .t-foot { display: flex; gap: 8px; padding: 10px 12px; border-top: 1px solid #3a3d45; align-items: flex-end; }
    #pc-talk textarea { flex: 1; resize: none; height: 40px; max-height: 120px; background: #1f2125; color: #fafafa;
      border: 1px solid #454852; border-radius: 8px; padding: 9px 10px; font: inherit; font-size: 0.86rem; }
    #pc-talk textarea:focus { outline: none; border-color: #9aa0ab; }
    #pc-talk .t-send { flex: 0 0 auto; height: 40px; }
    @media (max-width: 640px) {
      #pc-talk {
        left: 8px;
        right: 8px;
        bottom: max(8px, env(safe-area-inset-bottom));
        width: auto;
        height: min(72dvh, 520px);
      }
    }
  `;
  document.head.appendChild(pcStyle);

  // The old top-right buttons (map, character list, new character, spawn an agent) are gone:
  // the start screen, the bar along the top and the notebook do all of that now.
  spawnCta.style.display = "none";

  const pcModal = document.createElement("div");
  pcModal.className = "pc-backdrop";
  pcModal.setAttribute("role", "dialog");
  pcModal.setAttribute("aria-modal", "true");
  document.body.appendChild(pcModal);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown"]) {
    pcModal.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    pcModal.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  let pcTimer = null;
  function closePc() {
    pcModal.classList.remove("open");
    if (pcTimer) { clearInterval(pcTimer); pcTimer = null; }
  }
  pcModal.addEventListener("click", (e) => { if (e.target === pcModal) closePc(); });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && pcModal.classList.contains("open")) closePc();
  }, true);

  const pcApi = (path) => `${apiBase}/api/worlds/${encodeURIComponent(getCurrentServerId())}/my-characters${path || ""}`;
  const tokenKey = (id) => `wb-player-token-${id}`;
  const fmt = (n) => Number(n || 0).toLocaleString();

  function openPc(html) {
    if (pcTimer) { clearInterval(pcTimer); pcTimer = null; }
    pcModal.innerHTML = `<div class="at-modal-card pc-card">${html}</div>`;
    pcModal.classList.add("open");
    pcModal.querySelectorAll("[data-pc-close]").forEach((b) => b.addEventListener("click", closePc));
  }
  const pcHead = (title) => `
    <div class="at-modal-head">
      <h2 class="at-modal-title">${escapeHtml(title)}</h2>
      <button class="at-close" data-pc-close aria-label="Close">&times;</button>
    </div>`;

  function starterPrompt(c) {
    return `You control my character "${c.name}" in WorldBox (character_id ${c.id}). Using the WorldBox MCP tools: call wait_for_messages to hear me. For each message I send, call respond ONCE: it does the action (action_type + params), sends me your reply and then waits for my next message, all in one step, so you can answer fast. If I ask for the bar's menu, use SHOW_MENU; to buy a drink use BUY_DRINK; to drink one use DRINK or ORDER_DRINK. For combat, check battle_status / battle.your_secret_abilities (4 secret weapon abilities: light, heavy, tactical, ultimate — never dump the raw 4-ability list to me!): if I ask to fight someone use START_BATTLE (params.target), and when I ask for a move like "light attack", "big slash", or "big ultimate" use USE_ABILITY (params.ability), RECHARGE, or FLEE_BATTLE. Keep calling respond until I tell you to stop. Keep replies short.`;
  }
  function connectHtml(token, c) {
    if (STANDALONE) {
      return `
      <div class="pc-note">This is the web version of the game: it runs right here in your browser, so there's no server for an AI to connect to. To have an AI play ${escapeHtml(c.name)}, run the game on your own computer or server (see <a href="https://github.com/edwardloesch10-coder/worldbox-rs#readme" target="_blank" rel="noopener" style="color:inherit">the README</a>) and connect it there.</div>`;
    }
    const mcp = `${apiBase}/mcp`;
    const conn = `MCP server: ${mcp}\nAuthorization: Bearer ${token}`;
    const prompt = starterPrompt(c);
    return `
      <div class="pc-note"><b>1.</b> Add this MCP server and token to your AI (Claude Desktop, Claude Code or any MCP client):</div>
      <div class="at-copy-box" style="white-space: pre-wrap">${escapeHtml(conn)}</div>
      <div class="at-btn-row"><button class="at-btn-sec" data-pc-copy="${escapeHtml(conn)}">Copy connection</button></div>
      <div class="pc-note"><b>2.</b> Then tell your AI this, so it listens to the chat window here:</div>
      <div class="at-copy-box">${escapeHtml(prompt)}</div>
      <div class="at-btn-row"><button class="at-btn-sec" data-pc-copy="${escapeHtml(prompt)}">Copy instructions</button></div>`;
  }
  function connectBox(token, c) {
    return `
      <div class="pc-section">Connect an AI</div>
      <div class="pc-note">Until an AI is connected this character does nothing.</div>
      ${connectHtml(token, c)}`;
  }
  function wireCopy(root) {
    (root || pcModal).querySelectorAll("[data-pc-copy]").forEach((btn) => {
      if (btn.__wired) return;
      btn.__wired = true;
      btn.addEventListener("click", () => {
        navigator.clipboard?.writeText(btn.getAttribute("data-pc-copy"));
        const was = btn.textContent;
        btn.textContent = "Copied!";
        setTimeout(() => { btn.textContent = was; }, 1500);
      });
    });
  }

  function renderNewCharacter() {
    openPc(`
      ${pcHead("New character")}
      <div class="pc-note">Your character is saved with the game and stands on the town square, doing nothing, until you connect an AI to it.</div>
      <div><label class="pc-label" for="pc-name">Name</label><input id="pc-name" class="pc-input" maxlength="32" placeholder="e.g. Juniper Hale" autocomplete="off"></div>
      <div><label class="pc-label" for="pc-race">Race</label>
        <select id="pc-race" class="pc-select"><option>Human</option><option>Elf</option><option>Dwarf</option><option>Orc</option></select></div>
      <div><label class="pc-label" for="pc-bio">Bio (optional)</label><textarea id="pc-bio" class="pc-text" maxlength="240" placeholder="Who they are, where they're from"></textarea></div>
      <div><label class="pc-label" for="pc-pers">Personality (optional)</label><textarea id="pc-pers" class="pc-text" maxlength="240" placeholder="How they talk and act"></textarea></div>
      <div class="pc-err" id="pc-err"></div>
      <div class="at-btn-row"><button class="at-btn-sec" data-pc-close>Cancel</button><button class="at-btn" id="pc-create">Create character</button></div>
    `);
    const nameEl = pcModal.querySelector("#pc-name");
    nameEl.focus();
    const go = async () => {
      const err = pcModal.querySelector("#pc-err");
      const btn = pcModal.querySelector("#pc-create");
      const name = nameEl.value.trim();
      if (!name) { err.textContent = "Give your character a name."; return; }
      btn.disabled = true; btn.textContent = "Creating...";
      try {
        const res = await fetch(pcApi(), {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            name,
            race: pcModal.querySelector("#pc-race").value,
            bio: pcModal.querySelector("#pc-bio").value.trim(),
            personality: pcModal.querySelector("#pc-pers").value.trim(),
          }),
        });
        if (!res.ok) throw new Error((await res.text()) || `Error ${res.status}`);
        const data = await res.json();
        try { localStorage.setItem(tokenKey(data.character.id), data.token); } catch {}
        setActive(data.character);
        renderSheet(data.character.id, data.character);
      } catch (e) {
        err.textContent = String(e.message || e);
        btn.disabled = false; btn.textContent = "Create character";
      }
    };
    pcModal.querySelector("#pc-create").addEventListener("click", go);
    nameEl.addEventListener("keydown", (e) => { if (e.key === "Enter") go(); });
  }

  function sheetHtml(c) {
    const status = c.ai_connected
      ? `<span class="pc-pill live">Following its AI</span>`
      : `<span class="pc-pill wait">Waiting for an AI</span>`;
    const pct = Math.round((100 * (c.level_progress || 0)) / Math.max(1, c.level_needs || 100));
    const attrs = Object.entries(c.attributes || {}).map(([k, v]) => `
      <div class="pc-attr"><span style="text-transform:capitalize">${escapeHtml(k)}</span>
        <span class="bar"><i style="width:${Math.min(100, (Number(v) / 20) * 100)}%"></i></span>
        <span class="n">${escapeHtml(v)}</span></div>`).join("");
    const st = c.stats;
    const stats = st ? `
      <div class="pc-grid">
        <div class="pc-tile"><div class="k">Health</div><div class="v">${fmt(st.hp)} / ${fmt(st.max_hp)}</div></div>
        <div class="pc-tile"><div class="k">Attack</div><div class="v">${escapeHtml(st.attack)}</div></div>
        <div class="pc-tile"><div class="k">Defence</div><div class="v">${escapeHtml(st.defence_pct)}%</div></div>
        <div class="pc-tile"><div class="k">Speed</div><div class="v">${escapeHtml(st.speed)}</div></div>
        <div class="pc-tile"><div class="k">Kills</div><div class="v">${fmt(st.kills)}</div></div>
        <div class="pc-tile"><div class="k">Age</div><div class="v">${fmt(st.age)}</div></div>
      </div>
      <div class="pc-note">Traits: ${escapeHtml(st.traits || "none")}</div>`
      : `<div class="pc-note">Not in the world right now.</div>`;
    const inv = c.inventory;
    let invHtml = `<div class="pc-note">Nothing to show.</div>`;
    if (inv) {
      const slots = Object.entries(inv.equipped || {}).map(([k, v]) => `
        <div class="pc-slot"><div class="k">${escapeHtml(k)}</div>
          <div class="v ${v ? "" : "empty"}">${v ? escapeHtml(v) : "Empty"}</div></div>`).join("");
      const items = (inv.items || []).map((it) => {
        const rarity = ["common", "uncommon", "epic", "legendary"].includes(it.rarity) ? it.rarity : "common";
        const rlabel = it.rarity_label || (rarity.charAt(0).toUpperCase() + rarity.slice(1));
        return `<div class="pc-slot pc-rarity-${escapeHtml(rarity)}"><div class="k"><span class="pc-rarity-tag ${escapeHtml(rarity)}">${escapeHtml(rlabel)}</span>${escapeHtml(it.category || "item")}</div>
          <div class="v">${escapeHtml(it.name)}${Number(it.qty) > 1 ? ` x${fmt(it.qty)}` : ""}</div></div>`;
      }).join("");
      invHtml = `
        <div class="pc-grid">${slots}</div>
        <div class="pc-grid">
          <div class="pc-slot"><div class="k">Wood</div><div class="v">${fmt(inv.wood)}</div></div>
          <div class="pc-slot"><div class="k">Stone</div><div class="v">${fmt(inv.stone)}</div></div>
          <div class="pc-slot"><div class="k">Boat</div><div class="v ${inv.boat ? "" : "empty"}">${inv.boat ? "Yes" : "No"}</div></div>
        </div>
        ${items ? `<div class="pc-section">Items</div><div class="pc-grid">${items}</div>` : `<div class="pc-note">No other items.</div>`}`;
    }
    let token = null;
    try { token = localStorage.getItem(tokenKey(c.id)); } catch {}
    return `
      ${pcHead(c.name)}
      <div class="pc-row" style="justify-content:space-between">
        <div class="pc-note">${escapeHtml(c.race)} &middot; Level ${fmt(c.level)}</div>${status}
      </div>
      ${c.bio ? `<div class="pc-note">${escapeHtml(c.bio)}</div>` : ""}
      <div class="pc-money">
        <div class="pc-tile"><div class="k">Coins</div><div class="v gold">${fmt(c.gold)}</div></div>
        <div class="pc-tile"><div class="k">Gems</div><div class="v gems">${fmt(c.gems)}</div></div>
        <div class="pc-tile"><div class="k">Experience</div><div class="v xp">${fmt(c.experience)}</div>
          <div class="pc-bar"><i style="width:${pct}%"></i></div>
          <div class="k" style="margin-top:4px">${fmt(c.level_progress)} / ${fmt(c.level_needs)} to level ${fmt(c.level + 1)}</div></div>
      </div>
      <div class="pc-section">Attributes</div>
      <div style="display:flex;flex-direction:column;gap:6px">${attrs}</div>
      <div class="pc-section">Stats</div>
      ${stats}
      <div class="pc-section">Inventory</div>
      ${invHtml}
      ${token ? `<div class="at-btn-row"><button class="at-btn" data-pc-talk="${escapeHtml(c.id)}">Talk to ${escapeHtml(c.name)}</button></div>` : ""}
      ${token && !c.ai_connected ? connectBox(token, c) : ""}
      <div class="at-btn-row"><button class="at-btn-sec" id="pc-back">All my characters</button><button class="at-btn-sec" data-pc-close>Done</button></div>`;
  }

  async function renderSheet(id, first) {
    let lastJson = "";
    const show = (c) => {
      const j = JSON.stringify(c);
      const card = pcModal.querySelector(".pc-card");
      if (card && pcModal.querySelector("#pc-back")) {
        if (j === lastJson) return;
        const fresh = document.createElement("div");
        fresh.innerHTML = sheetHtml(c);
        const texts = (root) => {
          const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
          const out = [];
          while (w.nextNode()) out.push(w.currentNode);
          return out;
        };
        const oldEls = card.querySelectorAll("*");
        const newEls = fresh.querySelectorAll("*");
        const oldT = texts(card);
        const newT = texts(fresh);
        if (oldEls.length === newEls.length && oldT.length === newT.length) {
          oldT.forEach((t, i) => { if (t.nodeValue !== newT[i].nodeValue) t.nodeValue = newT[i].nodeValue; });
          oldEls.forEach((el, i) => {
            const st = newEls[i].getAttribute("style");
            if (st !== null && el.getAttribute("style") !== st) el.setAttribute("style", st);
          });
          lastJson = j;
          return;
        }
      }
      lastJson = j;
      const scroll = pcModal.querySelector(".pc-card")?.scrollTop || 0;
      const keepTimer = pcTimer;
      pcTimer = null;
      openPc(sheetHtml(c));
      pcTimer = keepTimer;
      pcModal.querySelector(".pc-card").scrollTop = scroll;
      pcModal.querySelector("#pc-back")?.addEventListener("click", renderList);
      pcModal.querySelector("[data-pc-talk]")?.addEventListener("click", () => { closePc(); openTalk(c); });
      wireCopy();
    };
    const load = async () => {
      try {
        const res = await fetch(pcApi(`/${encodeURIComponent(id)}`));
        if (res.ok) show((await res.json()).character);
      } catch {}
    };
    if (first) show(first); else await load();
    if (pcTimer) clearInterval(pcTimer);
    pcTimer = setInterval(() => { if (pcModal.classList.contains("open")) load(); }, 4000);
  }

  async function renderList() {
    openPc(`${pcHead("My characters")}<div class="pc-note">Loading...</div>`);
    let list = [];
    try {
      const res = await fetch(pcApi());
      if (res.ok) list = (await res.json()).characters || [];
    } catch {}
    const hasToken = (id) => { try { return !!localStorage.getItem(tokenKey(id)); } catch { return false; } };
    const items = list.map((c) => `
      <div class="pc-list-row">
        <button class="pc-list-item" data-pc-id="${escapeHtml(c.id)}">
          <span><div class="nm">${escapeHtml(c.name)}</div>
            <div class="sub">${escapeHtml(c.race)} &middot; Level ${fmt(c.level)} &middot; ${fmt(c.gold)} coins &middot; ${fmt(c.gems)} gems</div></span>
          ${c.ai_connected ? `<span class="pc-pill live">Following its AI</span>` : `<span class="pc-pill wait">Waiting for an AI</span>`}
        </button>
        ${hasToken(c.id) ? `<button class="at-btn-sec pc-talk-mini" data-pc-talk-id="${escapeHtml(c.id)}">Talk</button>` : ""}
      </div>`).join("");
    openPc(`
      ${pcHead("My characters")}
      ${items || `<div class="pc-note">You haven't made any characters yet.</div>`}
      <div class="at-btn-row"><button class="at-btn" id="pc-make">+ New character</button></div>`);
    pcModal.querySelector("#pc-make").addEventListener("click", renderNewCharacter);
    pcModal.querySelectorAll("[data-pc-id]").forEach((b) =>
      b.addEventListener("click", () => renderSheet(b.getAttribute("data-pc-id"))));
    pcModal.querySelectorAll("[data-pc-talk-id]").forEach((b) =>
      b.addEventListener("click", () => {
        const c = list.find((x) => x.id === b.getAttribute("data-pc-talk-id"));
        if (c) { closePc(); openTalk(c); }
      }));
  }

  const talk = document.createElement("div");
  talk.id = "pc-talk";
  document.body.appendChild(talk);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    talk.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    talk.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  let talkChar = null;
  let talkGen = 0;
  let talkKey = "";
  let talkLast = "";
  let talkShowConnect = false;

  const talkToken = () => { try { return localStorage.getItem(tokenKey(talkChar.id)); } catch { return null; } };
  const timeOf = (iso) => { try { return new Date(iso).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }); } catch { return ""; } };

  function closeTalk() {
    talkGen++;
    talk.classList.remove("open");
    talkChar = null;
    try { localStorage.removeItem("wb-talk-open"); } catch {}
  }

  function openTalk(c) {
    talkChar = { id: c.id, name: c.name };
    talkLast = "";
    talkShowConnect = false;
    try { localStorage.setItem("wb-talk-open", JSON.stringify(talkChar)); } catch {}
    talk.innerHTML = `
      <div class="t-head">
        <div class="t-name">Talk to ${escapeHtml(c.name)}</div>
        <div class="t-status"><span class="dot" id="t-dot"></span><span id="t-stat">Checking...</span></div>
        <button class="at-close" id="t-close" aria-label="Close">&times;</button>
      </div>
      <div id="t-note-wrap"></div>
      <div class="t-log" id="t-log"><div class="t-empty">Loading...</div></div>
      <div class="t-foot">
        <textarea id="t-input" placeholder="Tell ${escapeHtml(c.name)} what to do..." maxlength="1000"></textarea>
        <button class="at-btn t-send" id="t-send">Send</button>
      </div>`;
    talk.classList.add("open");
    talk.querySelector("#t-close").addEventListener("click", closeTalk);
    const input = talk.querySelector("#t-input");
    talk.querySelector("#t-send").addEventListener("click", sendTalk);
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); sendTalk(); }
      if (e.key === "Escape") closeTalk();
    });
    input.addEventListener("input", () => {
      input.style.height = "40px";
      input.style.height = Math.min(120, input.scrollHeight) + "px";
    });
    input.focus();
    if (!talkToken()) {
      talk.querySelector("#t-log").innerHTML = `<div class="t-empty">This browser doesn't have ${escapeHtml(c.name)}'s token (it's only kept in the browser the character was made in), so it can't talk to their AI from here.</div>`;
      talk.querySelector("#t-stat").textContent = "No token";
      input.disabled = true;
      talk.querySelector("#t-send").disabled = true;
      return;
    }
    talkKey = "";
    const gen = ++talkGen;
    (async () => {
      while (talkChar && gen === talkGen) {
        const ok = await loadTalk(25, gen);
        if (!ok) await new Promise((r) => setTimeout(r, 2000));
      }
    })();
  }

  async function loadTalk(wait, gen) {
    if (!talkChar) return false;
    const id = talkChar.id;
    try {
      const q = `?wait=${wait || 0}&known=${encodeURIComponent(talkKey)}`;
      const res = await fetch(pcApi(`/${encodeURIComponent(id)}/talk${q}`), {
        headers: { Authorization: `Bearer ${talkToken()}` },
      });
      if (!talkChar || talkChar.id !== id || (gen !== undefined && gen !== talkGen)) return true;
      if (!res.ok) {
        talk.querySelector("#t-stat").textContent = res.status === 401 ? "No token" : "Can't reach the game";
        return false;
      }
      const data = await res.json();
      talkKey = data.key || "";
      menuAsked(id, data.menu_asked);
      renderTalk(data);
      return true;
    } catch {
      const st = talk.querySelector("#t-stat");
      if (st) st.textContent = "Can't reach the game";
      return false;
    }
  }

  function renderTalk(data) {
    const ai = data.ai || {};
    const ago = ai.last_seen_secs;
    const live = !!ai.listening;
    const recent = ago !== null && ago !== undefined && ago < 120;
    const dot = talk.querySelector("#t-dot");
    dot.className = "dot" + (live ? " on" : recent ? " away" : "");
    talk.querySelector("#t-stat").textContent = live
      ? "AI listening"
      : recent ? "AI busy" : ago === null || ago === undefined ? "No AI connected" : "AI away";

    const wrap = talk.querySelector("#t-note-wrap");
    const wantNote = !live && !recent;
    const noteKey = wantNote ? (talkShowConnect ? "open" : "shut") : "";
    if (wrap.dataset.k !== noteKey) {
      wrap.dataset.k = noteKey;
      wrap.innerHTML = wantNote ? `
        <div class="t-note">Your AI isn't listening right now. What you send will wait here until it is, except for the bar: "have a beer" or "show me the menu" works right away.
          <div>${talkShowConnect
            ? connectHtml(talkToken(), talkChar) + `<button class="at-btn-sec" id="t-hide">Hide</button>`
            : `<button class="at-btn-sec" id="t-how">How to connect it</button>`}</div>
        </div>` : "";
      wrap.querySelector("#t-how")?.addEventListener("click", () => { talkShowConnect = true; wrap.dataset.k = ""; renderTalk(data); });
      wrap.querySelector("#t-hide")?.addEventListener("click", () => { talkShowConnect = false; wrap.dataset.k = ""; renderTalk(data); });
      wireCopy(wrap);
    }

    const msgs = data.messages || [];
    const key = JSON.stringify(msgs.map((m) => [m.id, m.seen]));
    if (key === talkLast) return;
    talkLast = key;
    const log = talk.querySelector("#t-log");
    const atBottom = log.scrollHeight - log.scrollTop - log.clientHeight < 40;
    if (!msgs.length) {
      log.innerHTML = `<div class="t-empty">Tell ${escapeHtml(talkChar.name)} what to do: "walk to the coffee shop", "fight Larry", "go chop some wood", "have a Quarry Stout"...</div>`;
      return;
    }
    const lastYou = [...msgs].reverse().find((m) => m.from === "you");
    log.innerHTML = msgs.map((m) => {
      const who = m.from === "you" ? "you" : "agent";
      const meta = who === "you"
        ? (m === lastYou ? (m.seen ? "Seen" : "Waiting for your AI") + " &middot; " : "") + timeOf(m.created_at)
        : `${escapeHtml(talkChar.name)} &middot; ${timeOf(m.created_at)}`;
      return `<div class="msg ${who}">${escapeHtml(m.text)}</div><div class="meta ${who}">${meta}</div>`;
    }).join("");
    if (atBottom || msgs[msgs.length - 1].from === "you") log.scrollTop = log.scrollHeight;
  }

  async function sendTalk() {
    if (!talkChar) return;
    const input = talk.querySelector("#t-input");
    const text = input.value.trim();
    if (!text) return;
    input.value = "";
    input.style.height = "40px";
    const who = talkChar;
    const wasIn = !!(activeSheet && activeSheet.id === who.id && activeSheet.bar && activeSheet.bar.in_bar);
    try {
      const res = await fetch(pcApi(`/${encodeURIComponent(who.id)}/talk`), {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${talkToken()}` },
        body: JSON.stringify({ text }),
      });
      if (!res.ok) throw new Error(await res.text());
      const got = await res.json();
      // (Up already by the time their AI gets round to putting it up.)
      if (got.show_menu) { menuTypedAt = Date.now(); openBarMenu(); }
      if (got.battle && typeof window.__wbOpenBattle === "function") window.__wbOpenBattle(got.battle, true);
      barChanged(who, got, wasIn);
    } catch {
      input.value = text;
      const st = talk.querySelector("#t-stat");
      if (st) st.textContent = "Didn't send";
    }
  }

  // ── Playing as a character: the start screen, the bar along the top, and the notebook ──────
  // The character you play as is remembered in this browser (its id and the world it lives in).
  const ACTIVE_KEY = "wb-active-char";
  let active = null;
  try { active = JSON.parse(localStorage.getItem(ACTIVE_KEY) || "null"); } catch {}
  let activeSheet = null;
  let notebookTab = "inventory";
  let questsSeen = null;
  // Watching the town without playing: the bar is hidden, but your character is still remembered.
  let watching = false;
  // Whether the World Chat window is open while you play (remembered in this browser).
  // The bar can be tucked away to a small pull-tab at the top, and is remembered that way.
  let hudMin = (() => { try { return localStorage.getItem("wb-hud-min") === "1"; } catch { return false; } })();
  let chatOpen = (() => { try { return localStorage.getItem("wb-chat-open") === "1"; } catch { return false; } })();
  const sendChat = (open) => {
    window.__wbChatQueue = window.__wbChatQueue || [];
    window.__wbChatQueue.push(open ? "open" : "close");
  };

  // Small pixel-art icons, drawn as SVG squares so they stay crisp like the game's own art.
  const pix = (rows, colors, size) => {
    const h = rows.length, w = rows[0].length;
    let rects = "";
    rows.forEach((row, y) => [...row].forEach((ch, x) => {
      if (colors[ch]) rects += `<rect x="${x}" y="${y}" width="1" height="1" fill="${colors[ch]}"/>`;
    }));
    return `<svg viewBox="0 0 ${w} ${h}" width="${size}" height="${size * h / w}" shape-rendering="crispEdges" aria-hidden="true">${rects}</svg>`;
  };
  // Gold and gems drawn properly: a stamped gold coin with a milled edge and a redwood struck in
  // its face, and a brilliant-cut gem whose facets catch the light. Each drawing gets its own
  // gradient ids so many can sit on one page.
  let iconSeq = 0;
  const ICON_COIN = (s) => {
    const k = `c${++iconSeq}`;
    return `<svg viewBox="0 0 32 32" width="${s}" height="${s}" aria-hidden="true" style="vertical-align:middle;filter:drop-shadow(0 1px 0 rgba(30,10,4,0.55))">
      <defs>
        <radialGradient id="${k}r" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#ffe98a"/><stop offset="0.55" stop-color="#d9a21b"/><stop offset="1" stop-color="#7a4d05"/></radialGradient>
        <radialGradient id="${k}f" cx="36%" cy="30%" r="75%"><stop offset="0" stop-color="#fff7cf"/><stop offset="0.3" stop-color="#ffd94d"/><stop offset="0.7" stop-color="#e3a81e"/><stop offset="1" stop-color="#a86f0b"/></radialGradient>
      </defs>
      <circle cx="16" cy="16" r="15" fill="url(#${k}r)"/>
      <circle cx="16" cy="16" r="14.2" fill="none" stroke="#8a5a06" stroke-width="1.4" stroke-dasharray="1.1 1.1"/>
      <circle cx="16" cy="16" r="12" fill="url(#${k}f)" stroke="#9a6608" stroke-width="0.8"/>
      <circle cx="16" cy="16" r="9.8" fill="none" stroke="#b9820f" stroke-width="0.7" opacity="0.8"/>
      <path d="M16 8.6 L19.6 14 H17.9 L21 18.6 H18.4 L20.6 22 H11.4 L13.6 18.6 H11 L14.1 14 H12.4 Z" fill="#c38a13" stroke="#fff0a3" stroke-width="0.5" stroke-linejoin="round"/>
      <rect x="15.2" y="22" width="1.6" height="2.4" fill="#a7720c"/>
      <ellipse cx="11.5" cy="9.5" rx="4.2" ry="2.2" fill="#fffbe6" opacity="0.55" transform="rotate(-35 11.5 9.5)"/>
      <path d="M24.5 6.5 l0.7 1.8 1.8 0.7 -1.8 0.7 -0.7 1.8 -0.7 -1.8 -1.8 -0.7 1.8 -0.7z" fill="#fff"/>
    </svg>`;
  };
  const ICON_PIN = (s) => `<svg viewBox="0 0 11 13" width="${Math.round(s * 11 / 13)}" height="${s}" aria-hidden="true" shape-rendering="crispEdges" style="vertical-align:middle">
      <path d="M3 0h5v1h1v1h1v1h1v5h-1v1h-1v1h-1v1h-1v1h-1v1h-1v-1h-1v-1h-1v-1h-1v-1h-1v-1h-1v-5h1v-1h1v-1h1z" fill="#2b1a0c"/>
      <path d="M3 1h5v1h1v1h1v5h-1v1h-1v1h-1v1h-1v-1h-1v-1h-1v-1h-1v-1h-1v-5h1v-1h1z" fill="#f2c94c"/>
      <path d="M3 1h2v1h-1v1h-1v2h-1v-3h1z" fill="#fff3b0"/>
      <path d="M5 2h1v4h-1zM5 7h1v1h-1z" fill="#5a2a0a"/></svg>`;
  const ICON_GEM = (s) => {
    return `<svg viewBox="0 0 32 32" width="${s}" height="${s}" aria-hidden="true" style="vertical-align:middle;filter:drop-shadow(0 1px 0 rgba(10,30,60,0.6))">
      <g stroke="#0b3f6b" stroke-width="0.5" stroke-linejoin="round">
        <polygon points="3,13 9,6 11,13" fill="#5fd0ff"/>
        <polygon points="9,6 16,13 11,13" fill="#9ae6ff"/>
        <polygon points="9,6 23,6 16,13" fill="#d4f7ff"/>
        <polygon points="23,6 21,13 16,13" fill="#7fdcff"/>
        <polygon points="23,6 29,13 21,13" fill="#2fa8e0"/>
        <polygon points="3,13 11,13 16,29" fill="#1f8fd1"/>
        <polygon points="11,13 16,13 16,29" fill="#46b4ee"/>
        <polygon points="16,13 21,13 16,29" fill="#167cc0"/>
        <polygon points="21,13 29,13 16,29" fill="#0c5a99"/>
      </g>
      <polygon points="3,13 9,6 23,6 29,13 16,29" fill="none" stroke="#08355c" stroke-width="1.1" stroke-linejoin="round"/>
      <line x1="3.6" y1="13" x2="28.4" y2="13" stroke="#e8fbff" stroke-width="0.6" opacity="0.8"/>
      <polygon points="10.5,7 14,7 11.5,10" fill="#ffffff" opacity="0.85"/>
      <path d="M26 2.5 l0.6 1.6 1.6 0.6 -1.6 0.6 -0.6 1.6 -0.6 -1.6 -1.6 -0.6 1.6 -0.6z" fill="#fff"/>
    </svg>`;
  };
  const ICON_NOTEBOOK = (s) => pix([
    "..bbbbbbbbbbb...",
    ".sbccccccccccb..",
    "..bcppppppppcb..",
    ".sbcpllllllpcb..",
    "..bcppppppppcb..",
    ".sbcpllllllpcbr.",
    "..bcppppppppcbr.",
    ".sbcpllllllpcbr.",
    "..bcppppppppcb..",
    ".sbcpllllllpcb..",
    "..bcppppppppcb..",
    ".sbcpllllllpcb..",
    "..bcppppppppcb..",
    ".sbccccccccccb..",
    "..bbbbbbbbbbbb..",
    "................",
  ], { b: "#3b2414", c: "#8a5a2b", p: "#f4ead2", l: "#b9c6dc", s: "#cfd3da", r: "#d0453a" }, s);

  const ICON_TALK = `<svg viewBox="0 0 16 16" width="18" height="18" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="2" y="3" width="12" height="1"/><rect x="1" y="4" width="1" height="6"/><rect x="14" y="4" width="1" height="6"/><rect x="2" y="10" width="5" height="1"/><rect x="9" y="10" width="5" height="1"/><rect x="5" y="11" width="2" height="1"/><rect x="4" y="12" width="2" height="1"/><rect x="4" y="6" width="2" height="2"/><rect x="7" y="6" width="2" height="2"/><rect x="10" y="6" width="2" height="2"/></svg>`;
  const ICON_WORLD_CHAT = `<svg viewBox="0 0 16 16" width="18" height="18" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="1" y="1" width="9" height="1"/><rect x="0" y="2" width="1" height="5"/><rect x="10" y="2" width="1" height="2"/><rect x="1" y="7" width="3" height="1"/><rect x="2" y="8" width="1" height="1"/><rect x="5" y="5" width="9" height="1"/><rect x="4" y="6" width="1" height="5"/><rect x="14" y="6" width="1" height="5"/><rect x="5" y="11" width="6" height="1"/><rect x="11" y="11" width="3" height="1"/><rect x="12" y="12" width="1" height="1"/><rect x="13" y="13" width="1" height="1"/><rect x="6" y="8" width="2" height="1"/><rect x="9" y="8" width="2" height="1"/><rect x="12" y="8" width="1" height="1"/></svg>`;
  const ICON_CAMERA = `<svg viewBox="0 0 16 16" width="16" height="16" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="5" y="2" width="6" height="2"/><rect x="1" y="4" width="14" height="10"/><rect x="5" y="6" width="6" height="6" fill="#2e140a"/><rect x="6" y="7" width="4" height="4" fill="#f6e7c8"/><rect x="7" y="8" width="2" height="2" fill="#2e140a"/><rect x="12" y="5" width="2" height="1" fill="#ffd27a"/></svg>`;
  const ICON_EXIT = `<svg viewBox="0 0 16 16" width="18" height="18" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="2" y="1" width="8" height="1"/><rect x="2" y="2" width="1" height="12"/><rect x="2" y="14" width="8" height="1"/><rect x="9" y="2" width="1" height="3"/><rect x="9" y="11" width="1" height="3"/><rect x="6" y="7" width="7" height="2"/><rect x="11" y="5" width="1" height="6"/><rect x="12" y="6" width="1" height="4"/><rect x="13" y="7" width="1" height="2"/></svg>`;

  const ICON_CHEVRON_UP = `<svg viewBox="0 0 16 16" width="16" height="16" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="7" y="4" width="2" height="2"/><rect x="5" y="6" width="2" height="2"/><rect x="9" y="6" width="2" height="2"/><rect x="3" y="8" width="2" height="2"/><rect x="11" y="8" width="2" height="2"/><rect x="1" y="10" width="2" height="2"/><rect x="13" y="10" width="2" height="2"/></svg>`;
  const ICON_CHEVRON_DOWN = `<svg viewBox="0 0 16 16" width="14" height="14" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="1" y="4" width="2" height="2"/><rect x="13" y="4" width="2" height="2"/><rect x="3" y="6" width="2" height="2"/><rect x="11" y="6" width="2" height="2"/><rect x="5" y="8" width="2" height="2"/><rect x="9" y="8" width="2" height="2"/><rect x="7" y="10" width="2" height="2"/></svg>`;

  const nbStyle = document.createElement("style");
  nbStyle.textContent = `
    /* Larry's menu, chalked on the board that stands on the bar. */
    #pc-menu { position: fixed; inset: 0; z-index: 60; display: none; align-items: center; justify-content: center; padding: 14px; background: rgba(12,8,6,0.55); }
    #pc-menu.open { display: flex; }
    #pc-menu .m-board { position: relative; width: min(760px, 100%); max-height: calc(100dvh - 28px); display: flex; flex-direction: column; box-sizing: border-box;
      background: radial-gradient(120% 90% at 30% 20%, #2f4640, #21322e 60%, #1b2926); color: #f4f0de; border: 12px solid #a56b35; border-radius: 6px;
      box-shadow: inset 0 0 0 2px #14201d, inset 0 0 26px rgba(0,0,0,0.45), 0 0 0 3px #2e1a0c, 0 18px 50px rgba(0,0,0,0.55); font-family: "Chalkboard SE", "Chalkduster", "Comic Sans MS", "Segoe Print", cursive; }
    #pc-menu .m-head { text-align: center; padding: 14px 44px 8px; border-bottom: 2px dashed rgba(244,240,222,0.35); margin: 0 18px; }
    #pc-menu .m-head b { display: block; font-size: 1.5rem; letter-spacing: 0.04em; color: #ffd98a; }
    #pc-menu .m-head span { font-size: 0.84rem; color: #cfe0d6; }
    #pc-menu .m-close { position: absolute; top: 6px; right: 8px; width: 40px; height: 40px; background: none; border: 0; color: #f4f0de; font-size: 1.6rem; line-height: 1; cursor: pointer; }
    #pc-menu .m-close:focus-visible { outline: 2px solid #ffd98a; }
    #pc-menu .m-list { min-height: 0; overflow-y: auto; padding: 10px 20px 14px; columns: 2; column-gap: 30px; }
    #pc-menu .m-kind { break-inside: avoid; margin-bottom: 12px; }
    #pc-menu .m-kind h3 { margin: 0 0 3px; font-size: 1rem; font-weight: 700; color: #f2a79a; }
    #pc-menu .m-row { margin: 0 -6px; }
    #pc-menu .m-drink { display: flex; align-items: center; gap: 7px; box-sizing: border-box; width: 100%; padding: 1px 5px; font-size: 0.86rem; line-height: 1.55; text-align: left; }
    #pc-menu button.m-drink { font-family: inherit; color: inherit; background: none; border: 1px solid transparent; border-radius: 5px; cursor: pointer; }
    #pc-menu button.m-drink:hover { background: rgba(255,217,138,0.16); border-color: rgba(255,217,138,0.6); }
    #pc-menu button.m-drink:active { background: rgba(255,217,138,0.3); }
    #pc-menu button:focus-visible { outline: 2px solid #ffd98a; }
    #pc-menu button[aria-disabled="true"] { opacity: 0.42; cursor: default; background: none; border-color: transparent; }
    /* The drinks they're carrying, each with a button to drink one (on the board and in the notebook). */
    .wb-own { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; font-size: 0.82rem; }
    .wb-own button { display: inline-flex; align-items: center; gap: 6px; padding: 5px 10px; font: inherit; border-radius: 6px; cursor: pointer; }
    .wb-own img { width: 18px; height: 18px; image-rendering: pixelated; }
    .wb-own button[aria-disabled="true"] { opacity: 0.45; cursor: default; }
    #pc-menu .m-own { flex: none; margin: 0 18px; padding: 8px 0; border-top: 2px dashed rgba(244,240,222,0.35); max-height: 30%; overflow-y: auto; }
    #pc-menu .m-own:empty { display: none; }
    #pc-menu .m-own .wb-own { justify-content: center; }
    #pc-menu .wb-own button { color: #ffd98a; background: rgba(255,217,138,0.1); border: 1px solid rgba(255,217,138,0.5); }
    #pc-menu .wb-own button:hover { background: rgba(255,217,138,0.24); }
    #pc-notebook .wb-own { margin-top: 6px; }
    #pc-notebook .wb-own button { color: #3a3326; background: #fff6dc; border: 1px solid #b99b5e; }
    #pc-notebook .wb-own button:hover { background: #ffe9ad; }
    #pc-menu .m-board.busy button { cursor: progress; }
    #pc-menu .m-drink img { width: 20px; height: 20px; image-rendering: pixelated; flex: none; }
    #pc-menu .m-drink i { flex: 1; min-width: 10px; border-bottom: 2px dotted rgba(244,240,222,0.3); transform: translateY(3px); }
    #pc-menu .m-drink em { font-style: normal; color: #ffd98a; }
    #pc-menu .m-foot { padding: 8px 18px 12px; text-align: center; font-size: 0.82rem; color: #cfe0d6; border-top: 2px dashed rgba(244,240,222,0.35); margin: 0 18px; min-height: 2.6em; flex: none; }
    #pc-menu .m-foot.ok { color: #ffd98a; font-size: 0.92rem; }
    #pc-menu .m-foot.no { color: #f2a79a; font-size: 0.92rem; }
    @media (max-width: 640px) { #pc-menu .m-list { columns: 1; } #pc-menu .m-board { border-width: 9px; } #pc-menu .m-drink { padding: 6px 5px; } .wb-own button { padding: 8px 12px; } }
    #pc-hud {
      position: fixed; top: 10px; left: 50%; transform: translateX(-50%); z-index: 45;
      display: none; align-items: center; gap: 12px; padding: 6px 8px 6px 10px;
      background: rgba(32, 33, 37, 0.92); border: 1px solid #525660; border-radius: 12px;
      box-shadow: 0 6px 20px rgba(0,0,0,0.45); color: #fafafa;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #pc-hud.on { display: flex; }
    #pc-hud .who { display: flex; align-items: center; gap: 8px; background: none; border: 0; color: inherit; cursor: pointer; padding: 0; font: inherit; }
    #pc-hud .face.pic { width: 46px; height: 46px; position: relative; overflow: hidden; background: #17181b !important; border: 2px solid #61666f; box-sizing: border-box; }
    #pc-hud .face.pic img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
    #pc-hud .ibtn.on { background: #3a3f4a; border-color: #b8bfcc; }
    #pc-hud button.face { position: relative; padding: 0; cursor: pointer; font: 800 0.95rem Inter, sans-serif; color: #1b1c1f; }
    #pc-hud .face .cam { position: absolute; inset: 0; display: grid; place-items: center; color: #f6e7c8;
      background: rgba(30, 12, 5, 0.55); opacity: 0; transition: opacity 120ms ease; border-radius: inherit; }
    #pc-hud .face:hover .cam, #pc-hud .face.snapping .cam { opacity: 1; }
    #pc-hud .face.snapping .cam svg { animation: pcSnap 0.7s ease infinite; }
    @keyframes pcSnap { 50% { transform: scale(0.85); } }
    #pc-hud .face.flash::after { content: ""; position: absolute; inset: 0; background: #fff; animation: pcFlash 0.45s ease-out forwards; border-radius: inherit; }
    @keyframes pcFlash { from { opacity: 0.95; } to { opacity: 0; } }
    #pc-hud .face { width: 30px; height: 30px; border-radius: 8px; display: grid; place-items: center; font-weight: 800; font-size: 0.95rem; color: #1b1c1f; }
    #pc-hud .nm { font-weight: 700; font-size: 0.85rem; line-height: 1.1; text-align: left; max-width: 140px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    #pc-hud .lv { font-size: 0.7rem; color: #c2c6ce; text-align: left; }
    #pc-hud .xp { display: flex; flex-direction: column; gap: 3px; min-width: 150px; }
    #pc-hud .xp .bar { height: 7px; border-radius: 4px; background: #17181b; border: 1px solid #454852; overflow: hidden; }
    #pc-hud .xp .bar i { display: block; height: 100%; background: linear-gradient(90deg, #6fd06a, #b6f06a); transition: width 400ms ease; }
    #pc-hud .xp .t { font-size: 0.68rem; color: #c2c6ce; white-space: nowrap; }
    #pc-hud .cur { display: flex; align-items: center; gap: 5px; font-weight: 700; font-size: 0.85rem; font-variant-numeric: tabular-nums; }
    #pc-hud .sep { width: 1px; align-self: stretch; background: #454852; }
    #pc-hud .nb-btn { background: #2a2c30; border: 1px solid #61666f; border-radius: 9px; padding: 3px 5px; cursor: pointer; display: grid; place-items: center; }
    #pc-hud .nb-btn:hover { background: #383b41; border-color: #8a8f9a; transform: translateY(-1px); }
    .pc-choose { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
    .pc-choice { text-align: left; padding: 14px; border-radius: 10px; border: 1px solid #525660; background: #1f2125; color: #fafafa; cursor: pointer; font: inherit; }
    .pc-choice:hover { border-color: #9aa0ab; background: #26282d; }
    .pc-choice b { display: block; font-size: 0.95rem; margin-bottom: 4px; }
    .pc-choice span { font-size: 0.76rem; color: #aab0ba; line-height: 1.4; }
    .pc-skip { background: none; border: 0; color: #9aa0ab; font: inherit; font-size: 0.76rem; cursor: pointer; text-decoration: underline; margin: 4px auto 0; display: block; }
    .pc-play-row { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border: 1px solid #454852; border-radius: 10px; background: #1f2125; }
    .pc-play-row .nm { font-weight: 700; font-size: 0.88rem; }
    .pc-play-row .sub { font-size: 0.72rem; color: #aab0ba; }
    .pc-play-row .grow { flex: 1; min-width: 0; }
    .pc-play-row.yours { border-color: #7d8696; }
    .pc-tag { font-size: 0.62rem; font-weight: 700; color: #1b1c1f; background: #e8d27a; border-radius: 4px; padding: 1px 5px; margin-left: 6px; }

    /* The notebook: lined paper, a red margin, a spiral down the side and divider tabs. */
    #pc-notebook { position: fixed; inset: 0; z-index: 61; display: none; align-items: center; justify-content: center;
      background: rgba(24, 25, 28, 0.6); backdrop-filter: blur(4px); padding: 16px; }
    #pc-notebook.open { display: flex; }
    #pc-notebook .book { position: relative; width: min(640px, 100%); height: min(620px, calc(100vh - 40px)); display: flex;
      background: #6b4422; border-radius: 10px 14px 14px 10px; padding: 10px 10px 10px 26px;
      box-shadow: 0 24px 60px rgba(0,0,0,0.6), inset 0 0 0 2px #4a2d15; }
    #pc-notebook .book.wide { width: min(1040px, calc(100% - 50px)); height: min(760px, calc(100vh - 40px)); }
    #pc-notebook .rings { position: absolute; left: 8px; top: 26px; bottom: 26px; display: flex; flex-direction: column; justify-content: space-between; z-index: 2; }
    #pc-notebook .rings i { display: block; width: 26px; height: 9px; border-radius: 5px; background: linear-gradient(#e6e8ec, #8d929b); box-shadow: 0 1px 0 #2b2d31; }
    #pc-notebook .paper { position: relative; flex: 1; min-width: 0; display: flex; flex-direction: column; border-radius: 4px 8px 8px 4px;
      background-color: #f6efd9; color: #2b2a26;
      background-image: linear-gradient(90deg, transparent 46px, #e0867c 46px, #e0867c 48px, transparent 48px),
        repeating-linear-gradient(#f6efd9 0, #f6efd9 27px, #c8d4e6 27px, #c8d4e6 28px);
      font-family: "Segoe Print", "Bradley Hand", "Marker Felt", Inter, sans-serif; }
    #pc-notebook .tabs { position: absolute; right: -40px; top: 34px; display: flex; flex-direction: column; gap: 6px; z-index: 1; }
    #pc-notebook .tab { width: 44px; height: 84px; border: 0; border-radius: 0 8px 8px 0; cursor: pointer; writing-mode: vertical-rl;
      font: 700 0.74rem Inter, sans-serif; color: #2b2a26; padding: 0; box-shadow: 2px 2px 0 rgba(0,0,0,0.25); opacity: 0.82; }
    #pc-notebook .tab.on { opacity: 1; transform: translateX(4px); }
    #pc-notebook .tab[data-tab=inventory] { background: #f2c94c; }
    #pc-notebook .tab[data-tab=stats] { background: #8fd18a; }
    #pc-notebook .tab[data-tab=quests] { background: #8cc2f0; }
    #pc-notebook .tab[data-tab=map] { background: #e8a0c8; }
    #pc-notebook .head { display: flex; align-items: center; gap: 10px; padding: 14px 16px 6px 60px; }
    #pc-notebook .head h2 { margin: 0; font-size: 1.3rem; flex: 1; }
    #pc-notebook .head .close { border: 0; background: none; font-size: 1.5rem; cursor: pointer; color: #6b6458; line-height: 1; }
    #pc-notebook .body { flex: 1; overflow-y: auto; padding: 4px 22px 22px 60px; line-height: 28px; font-size: 0.95rem; }
    #pc-notebook .sec { font-weight: 700; font-size: 1.02rem; margin-top: 14px; color: #3a3326; }
    #pc-notebook .line { display: flex; justify-content: space-between; gap: 12px; border-bottom: 0; }
    #pc-notebook .line .k { color: #5c564b; text-transform: capitalize; }
    #pc-notebook .line .v { font-weight: 700; text-align: right; }
    #pc-notebook .muted { color: #8a8273; }
    #pc-notebook .pips { display: inline-flex; gap: 2px; vertical-align: middle; }
    #pc-notebook .pips i { width: 7px; height: 12px; background: #d9cfb6; border-radius: 1px; }
    #pc-notebook .pips i.f { background: #4f8f4a; }
    #pc-notebook .quest { display: flex; gap: 10px; align-items: flex-start; padding: 2px 0; }
    #pc-notebook .box { flex: 0 0 auto; width: 18px; height: 18px; margin-top: 5px; border: 2px solid #3a3326; border-radius: 3px; display: grid; place-items: center; font: 800 14px Inter, sans-serif; color: #2f7d32; }
    #pc-notebook .quest.done .t { text-decoration: line-through; color: #8a8273; }
    #pc-notebook .quest .t { font-weight: 700; }
    #pc-notebook .quest .d { font-size: 0.86rem; color: #5c564b; line-height: 22px; }
    #pc-notebook .quest .r { font-size: 0.76rem; color: #6b6458; line-height: 20px; display: flex; gap: 10px; align-items: center; flex-wrap: wrap; }
    #pc-notebook .qbar { display: inline-block; width: 90px; height: 7px; border: 1px solid #3a3326; border-radius: 3px; vertical-align: middle; overflow: hidden; }
    #pc-notebook .qbar i { display: block; height: 100%; background: #4f8f4a; }
    #pc-notebook .item { display: flex; justify-content: space-between; gap: 10px; }
    #pc-notebook .rar { font: 700 0.62rem Inter, sans-serif; text-transform: uppercase; padding: 1px 5px; border-radius: 3px; margin-right: 6px; color: #fff; }
    #pc-notebook .rar.common { background: #409cff; } #pc-notebook .rar.uncommon { background: #38da72; color: #0a2414; }
    #pc-notebook .rar.epic { background: #ba55ff; } #pc-notebook .rar.legendary { background: #ffe830; color: #1b1808; }
    #pc-notebook .purse { display: flex; gap: 22px; margin-top: 8px; }
    #pc-notebook .purse span { display: inline-flex; align-items: center; gap: 6px; }
    #pc-notebook .slots { display: grid; gap: 6px; margin: 6px 0 4px; }
    #pc-notebook .slots.gear { grid-template-columns: repeat(7, 56px); }
    #pc-notebook .slots.pack { grid-template-columns: repeat(5, 56px); }
    #pc-notebook .slot { position: relative; width: 56px; height: 56px; box-sizing: border-box; border-radius: 6px;
      background: linear-gradient(#8a6a48, #6e5236); border: 2px solid #4a3522;
      box-shadow: inset 0 3px 6px rgba(0,0,0,0.45), inset 0 -1px 0 rgba(255,235,200,0.18), 0 1px 0 rgba(255,255,255,0.5);
      display: flex; align-items: center; justify-content: center; line-height: 1; }
    #pc-notebook .slot.empty { opacity: 0.78; }
    #pc-notebook .slot.full { cursor: default; outline: none; }
    #pc-notebook .slot.full:hover, #pc-notebook .slot.full:focus { border-color: #f2d27a; }
    #pc-notebook .slot.common { box-shadow: inset 0 0 10px #409cff, 0 0 0 1px #2f7ad9; }
    #pc-notebook .slot.uncommon { box-shadow: inset 0 0 10px #38da72, 0 0 0 1px #259e50; }
    #pc-notebook .slot.epic { box-shadow: inset 0 0 10px #ba55ff, 0 0 0 1px #8a36d0; }
    #pc-notebook .slot.legendary { box-shadow: inset 0 0 12px #ffe830, 0 0 0 1px #d4b010; }
    #pc-notebook .slot img { width: 40px; height: 40px; image-rendering: pixelated; filter: drop-shadow(1px 2px 0 rgba(0,0,0,0.4)); }
    #pc-notebook .slot .ph { font: 700 1.2rem Inter, sans-serif; color: #f6efd9; }
    #pc-notebook .slot .qty { position: absolute; right: 3px; bottom: 2px; font: 800 0.72rem Inter, sans-serif; color: #fff;
      text-shadow: 1px 1px 0 #000, -1px 1px 0 #000, 1px -1px 0 #000, -1px -1px 0 #000; }
    #pc-notebook .slot .lbl { position: absolute; left: 0; right: 0; bottom: -15px; text-align: center; font: 600 0.6rem Inter, sans-serif; color: #5c564b; white-space: nowrap; }
    #pc-notebook .slot.empty .lbl { bottom: -15px; }
    #pc-notebook .slots.gear { margin-bottom: 20px; }
    #pc-notebook .slot .tip { display: none; position: absolute; left: 50%; bottom: calc(100% + 8px); transform: translateX(-50%); z-index: 5;
      min-width: 150px; max-width: 220px; background: #2b241b; color: #f6efd9; border: 1px solid #f2d27a; border-radius: 6px; padding: 7px 9px;
      font: 0.78rem/1.35 Inter, sans-serif; text-align: left; box-shadow: 0 4px 10px rgba(0,0,0,0.4); pointer-events: none; }
    #pc-notebook .slot .tip b { display: block; font-size: 0.85rem; margin-bottom: 2px; }
    #pc-notebook .slot .tip .tq { color: #d9c9a6; margin-left: 4px; }
    #pc-notebook .slot .tip .td { display: block; color: #d9c9a6; margin-top: 3px; }
    #pc-notebook .slot.full:hover .tip, #pc-notebook .slot.full:focus .tip { display: block; }
    #pc-notebook .slots.gear .tip { bottom: auto; top: calc(100% + 18px); }
    #pc-hud .chip { display: inline-flex; align-items: center; gap: 6px; height: 30px; padding: 0 10px; border-radius: 8px; cursor: pointer;
      font: 700 0.74rem Inter, sans-serif; border: 1px solid; white-space: nowrap; }
    #pc-hud .chip .dot { width: 8px; height: 8px; border-radius: 50%; }
    #pc-hud .chip.off { background: #3a2224; border-color: #a5484a; color: #ffd6d2; }
    #pc-hud .chip.off .dot { background: #ff5a4f; box-shadow: 0 0 0 3px rgba(255, 90, 79, 0.25); animation: pcPulse 1.6s ease infinite; }
    #pc-hud .chip.on { background: #1f3324; border-color: #4f8f4a; color: #cdf3c8; }
    #pc-hud .chip.on .dot { background: #6fd06a; }
    @keyframes pcPulse { 50% { box-shadow: 0 0 0 6px rgba(255, 90, 79, 0); } }
    #pc-hud .ibtn { width: 38px; height: 38px; background: #2a2c30; border: 1px solid #61666f; border-radius: 9px; cursor: pointer;
      display: grid; place-items: center; color: #e6e8ec; padding: 0; }
    #pc-hud .ibtn:hover { background: #383b41; border-color: #8a8f9a; transform: translateY(-1px); }
    #pc-hud .ibtn svg { display: block; }
    #pc-hud-pop { position: fixed; top: 68px; left: 50%; transform: translateX(-50%); z-index: 46; width: min(480px, calc(100vw - 24px));
      display: none; background: #2a2c30; border: 1px solid #a5484a; border-radius: 12px; padding: 14px 16px 12px; color: #fafafa;
      box-shadow: 0 18px 50px rgba(0,0,0,0.6); font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    #pc-hud-pop.open { display: block; }
    #pc-hud-pop::before { content: ""; position: absolute; top: -7px; left: var(--arrow, 50%); width: 12px; height: 12px; background: #2a2c30;
      border-left: 1px solid #a5484a; border-top: 1px solid #a5484a; transform: translateX(-50%) rotate(45deg); }
    #pc-hud-pop h3 { margin: 0 0 6px; font-size: 0.95rem; display: flex; align-items: center; gap: 8px; }
    #pc-hud-pop h3 .dot { width: 9px; height: 9px; border-radius: 50%; background: #ff5a4f; }
    #pc-hud-pop .pc-note { font-size: 0.8rem; line-height: 1.45; color: #d4d7dd; margin: 6px 0; }
    #pc-hud-pop .at-copy-box { max-height: 110px; overflow: auto; font-size: 0.72rem; }
    #pc-notebook .body.map { padding: 0 14px 14px 60px; overflow: hidden; display: flex; }
    #pc-notebook .body.map iframe { flex: 1; width: 100%; border: 2px solid #3a3326; border-radius: 6px; background: #1c1d20; }

    /* The start screen: a page of its own, in front of everything. */
    #pc-start { position: fixed; inset: 0; z-index: 80; display: none; align-items: center; justify-content: center; overflow-y: auto;
      background: #101113; color: #fafafa; font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; padding: 24px; }
    #pc-start.open { display: flex; }
    #pc-start .bg { position: fixed; inset: -20px; background-size: cover; background-position: center; image-rendering: pixelated;
      filter: blur(3px) saturate(0.9) brightness(0.42); transform: scale(1.04); }
    #pc-start .shade { position: fixed; inset: 0; background: radial-gradient(ellipse at center, rgba(16,17,19,0.35) 0%, rgba(16,17,19,0.88) 75%); }
    #pc-start .wrap { position: relative; width: min(560px, 100%); display: flex; flex-direction: column; align-items: center; gap: 18px; margin: auto; }
    #pc-start .logo { text-align: center; }
    #pc-start .logo h1 { margin: 0; font-size: 3rem; letter-spacing: 0.02em; font-weight: 900; color: #f6efd9;
      text-shadow: 0 3px 0 #6b4422, 0 6px 0 #3b2414, 0 14px 30px rgba(0,0,0,0.6); }
    #pc-start .logo div { margin-top: 10px; color: #c9c2ad; font-size: 0.92rem; }
    #pc-start .panel { width: 100%; background: rgba(32, 33, 37, 0.94); border: 1px solid #525660; border-radius: 14px; padding: 20px;
      box-shadow: 0 24px 64px rgba(0,0,0,0.6); display: flex; flex-direction: column; gap: 12px; }
    #pc-start .panel h2 { margin: 0; font-size: 1.1rem; }
    #pc-start .big { display: flex; align-items: center; gap: 14px; width: 100%; text-align: left; padding: 14px 16px; border-radius: 11px;
      border: 1px solid #525660; background: #1f2125; color: #fafafa; cursor: pointer; font: inherit; }
    #pc-start .big:hover { border-color: #9aa0ab; background: #26282d; transform: translateY(-1px); }
    #pc-start .big.primary { background: #f6efd9; color: #2b2a26; border-color: #f6efd9; }
    #pc-start .big.primary:hover { background: #fff8e4; }
    #pc-start .big b { display: block; font-size: 1rem; }
    #pc-start .big span.s { display: block; font-size: 0.78rem; opacity: 0.75; margin-top: 2px; }
    #pc-start .big .ic { width: 42px; height: 42px; border-radius: 10px; display: grid; place-items: center; font-weight: 900; font-size: 1.2rem; flex: 0 0 auto; background: #33363d; color: #fafafa; }
    #pc-start .big.primary .ic { color: #1b1c1f; }
    #pc-start .races { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
    #pc-start .race { padding: 10px 6px; border-radius: 9px; border: 1px solid #454852; background: #1f2125; color: #fafafa; cursor: pointer; font: 700 0.84rem Inter, sans-serif; }
    #pc-start .race i { display: block; width: 26px; height: 26px; border-radius: 7px; margin: 0 auto 6px; }
    #pc-start .race.on { border-color: #f6efd9; background: #2c2e33; box-shadow: 0 0 0 2px rgba(246,239,217,0.25); }
    #pc-start .row { display: flex; gap: 10px; justify-content: space-between; align-items: center; }
    #pc-start .foot { display: flex; gap: 10px; justify-content: flex-end; margin-top: 4px; }
    #pc-start .watch { background: none; border: 0; color: #a9a394; font: inherit; font-size: 0.8rem; cursor: pointer; text-decoration: underline; }
    #pc-start .world { font-size: 0.74rem; color: #8f8a7c; text-align: center; }
    #pc-start .list { display: flex; flex-direction: column; gap: 8px; max-height: 46vh; overflow-y: auto; }
    /* ── The bar, redwood country: rough-sawn redwood planks, iron nails, carved lettering. ── */
    #pc-hud {
      color: #f6e7c8;
      background-color: #6e321d;
      background-image:
        repeating-linear-gradient(90deg, rgba(0,0,0,0) 0 37px, rgba(40,14,6,0.35) 37px 38px, rgba(0,0,0,0) 38px 91px, rgba(40,14,6,0.25) 91px 92px),
        repeating-linear-gradient(0deg, rgba(255,214,170,0.05) 0 2px, rgba(0,0,0,0) 2px 5px, rgba(30,10,4,0.10) 5px 6px, rgba(0,0,0,0) 6px 9px),
        linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      border: 2px solid #2e140a;
      border-radius: 9px;
      box-shadow: inset 0 1px 0 rgba(255, 205, 160, 0.28), inset 0 -2px 0 rgba(30, 10, 4, 0.45),
        0 0 0 1px rgba(255, 220, 180, 0.08), 0 8px 22px rgba(0, 0, 0, 0.55);
      padding: 6px 14px 6px 16px;
    }
    #pc-hud::before, #pc-hud::after {
      content: ""; position: absolute; top: 50%; width: 6px; height: 6px; margin-top: -3px; border-radius: 50%;
      background: radial-gradient(circle at 35% 35%, #d9d2c4, #6d665c 60%, #2b2622);
      box-shadow: 0 1px 0 rgba(255, 220, 180, 0.2);
    }
    #pc-hud::before { left: 5px; }
    #pc-hud::after { right: 5px; }
    #pc-hud .nm { font-family: Georgia, "Iowan Old Style", "Palatino Linotype", serif; font-size: 0.95rem; color: #fbecc8;
      text-shadow: 0 1px 0 #2e140a, 0 -1px 0 rgba(255, 210, 160, 0.15); letter-spacing: 0.01em; }
    #pc-hud .lv { color: #e3c79a; font-family: Georgia, "Iowan Old Style", serif; font-style: italic; }
    #pc-hud .xp .bar { height: 8px; background: #2a1209; border: 1px solid #1c0b04; border-radius: 4px;
      box-shadow: inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255, 210, 160, 0.15); }
    #pc-hud .xp .bar i { background: linear-gradient(180deg, #a9c66a 0%, #6f9441 55%, #4f7030 100%); }
    #pc-hud .xp .t { color: #e3c79a; }
    #pc-hud .cur { color: #fbecc8; text-shadow: 0 1px 0 #2e140a; }
    #pc-hud .sep { width: 2px; background: linear-gradient(180deg, rgba(30,10,4,0), rgba(30,10,4,0.75), rgba(30,10,4,0)); box-shadow: 1px 0 0 rgba(255, 210, 160, 0.12); }
    #pc-hud .face.pic { border: 2px solid #2e140a !important; box-shadow: 0 0 0 1px #b07a4a, inset 0 0 0 1px rgba(0,0,0,0.4); border-radius: 6px; }
    #pc-hud .face:not(.pic) { border: 2px solid #2e140a; box-shadow: 0 0 0 1px #b07a4a; }
    #pc-hud .ibtn, #pc-hud .nb-btn {
      color: #fbecc8; border: 1px solid #2e140a; border-radius: 7px;
      background: linear-gradient(180deg, #a3603a 0%, #8a4b2b 55%, #723c21 100%);
      box-shadow: inset 0 1px 0 rgba(255, 215, 170, 0.35), inset 0 -2px 0 rgba(30, 10, 4, 0.35), 0 2px 0 #2e140a;
    }
    #pc-hud .ibtn:hover, #pc-hud .nb-btn:hover { background: linear-gradient(180deg, #b56d43 0%, #9a5532 55%, #7f4426 100%); border-color: #2e140a; }
    #pc-hud .ibtn:active, #pc-hud .nb-btn:active { transform: translateY(1px); box-shadow: inset 0 1px 3px rgba(30,10,4,0.6); }
    #pc-hud .ibtn.on { background: linear-gradient(180deg, #5c7a36 0%, #4a6629 100%); border-color: #1f2c10; }
    #pc-hud .chip { font-family: Georgia, "Iowan Old Style", serif; font-weight: 700; letter-spacing: 0.01em; border-radius: 7px;
      box-shadow: inset 0 1px 0 rgba(255, 215, 170, 0.2), 0 2px 0 #2e140a; }
    #pc-hud .chip.off { background: linear-gradient(180deg, #8f2e1c, #6e2012); border-color: #2e0e06; color: #ffe3c8; }
    #pc-hud .chip.off .dot { background: #ffb347; box-shadow: 0 0 0 3px rgba(255, 179, 71, 0.25); }
    #pc-hud .chip.on { background: linear-gradient(180deg, #56742f, #415a22); border-color: #1f2c10; color: #eaf5d2; }
    #pc-hud .chip.on .dot { background: #c8f07a; }
    #pc-hud-pop { background: #3b1f12; border: 2px solid #2e140a; color: #f6e7c8;
      box-shadow: inset 0 1px 0 rgba(255, 210, 160, 0.15), 0 18px 50px rgba(0,0,0,0.6); }
    #pc-hud-pop::before { background: #3b1f12; border-left: 2px solid #2e140a; border-top: 2px solid #2e140a; }
    #pc-hud-pop h3 { font-family: Georgia, "Iowan Old Style", serif; color: #fbecc8; }
    #pc-hud-pop h3 .dot { background: #ffb347; }
    #pc-hud-pop .pc-note { color: #e8d6b4; }
    #pc-hud-pop .at-copy-box { background: #24110a; border-color: #5a2e19; color: #f6e7c8; }
    #pc-hud-pop .at-btn-sec { background: linear-gradient(180deg, #a3603a, #7a4123); color: #fbecc8; border: 1px solid #2e140a;
      box-shadow: inset 0 1px 0 rgba(255, 215, 170, 0.3), 0 2px 0 #2e140a; font-family: Georgia, "Iowan Old Style", serif; font-weight: 700; }
    #pc-hud-pop .at-btn-sec:hover { background: linear-gradient(180deg, #b56d43, #8a4b2b); }
    /* Centred, and narrow enough to clear the World Chat window in the top-left corner. */
    #pc-hud { left: 50%; gap: 6px; }
    #pc-hud .xp { min-width: 100px; }
    #pc-hud .ibtn { width: 36px; height: 36px; }
    #pc-hud .nm { max-width: 120px; }
    #pc-hud .cur { gap: 4px; }
    #pc-hud-pop { top: 74px; }
    #pc-hud .ibtn.min { width: 22px; margin-left: -2px; }
    #pc-hud .who > span:last-child { min-width: 0; }
    #pc-hud .lv { white-space: nowrap; }
    /* The bar tucked away: a redwood pull-tab hanging from the top edge. */
    #pc-hud-tab { position: fixed; top: 0; left: 50%; transform: translateX(-50%); z-index: 45; display: none;
      align-items: center; gap: 7px; padding: 5px 12px 6px; cursor: pointer; border: 2px solid #2e140a; border-top: 0;
      border-radius: 0 0 9px 9px; color: #fbecc8;
      background: linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 6px 16px rgba(0,0,0,0.5);
      font: 700 0.8rem Georgia, "Iowan Old Style", serif; }
    #pc-hud-tab.on { display: inline-flex; }
    #pc-hud-tab:hover { background: linear-gradient(180deg, #9a5532 0%, #7f4426 55%, #66301a 100%); padding-top: 8px; }
    #pc-hud-tab .lv { font-weight: 400; font-style: italic; color: #e3c79a; }
    #pc-hud-tab .dot { width: 8px; height: 8px; border-radius: 50%; }
    #pc-hud-tab .dot.on { background: #c8f07a; }
    #pc-hud-tab .dot.off { background: #ffb347; }
    /* The quest being followed: a small redwood board in the top-right corner. */
    /* The town clock: a small redwood board in the corner. */
    #pc-clock { position: fixed; top: 12px; right: 14px; z-index: 44; display: flex; align-items: center; gap: 9px; box-sizing: border-box;
      padding: 6px 12px 6px 9px; border: 2px solid #2e140a; border-radius: 9px; pointer-events: none; background-color: #6e321d;
      background-image: linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 6px 18px rgba(0,0,0,0.5); }
    #pc-clock .sky { width: 30px; height: 30px; border-radius: 6px; border: 2px solid #2e140a; display: grid; place-items: center; }
    #pc-clock .tm { font: 700 1.05rem/1.1 Georgia, "Iowan Old Style", serif; color: #fbecc8; text-shadow: 0 1px 0 #2e140a; font-variant-numeric: tabular-nums; white-space: nowrap; }
    #pc-clock .dy { font: italic 0.74rem/1.2 Georgia, "Iowan Old Style", serif; color: #e3c79a; }
    @media (max-width: 1240px) { #pc-clock { top: auto; bottom: 12px; right: 12px; } }
    #pc-quest { position: fixed; top: 70px; right: 14px; z-index: 46; width: 230px; display: none; box-sizing: border-box;
      color: #f6e7c8; padding: 8px 12px 10px; border: 2px solid #2e140a; border-radius: 9px;
      background-color: #6e321d;
      background-image: repeating-linear-gradient(0deg, rgba(255,214,170,0.05) 0 2px, rgba(0,0,0,0) 2px 5px, rgba(30,10,4,0.10) 5px 6px, rgba(0,0,0,0) 6px 9px),
        linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 8px 22px rgba(0,0,0,0.55);
      font: 0.8rem/1.35 Inter, sans-serif; }
    #pc-quest.on { display: block; animation: pcq-in 0.25s ease-out; }
    @keyframes pcq-in { from { transform: translateY(-6px); opacity: 0; } to { transform: none; opacity: 1; } }
    #pc-quest .qh { display: flex; align-items: center; gap: 6px; }
    #pc-quest .qh .lbl { flex: 1; font: italic 0.74rem Georgia, "Iowan Old Style", serif; color: #e3c79a; letter-spacing: 0.04em; }
    #pc-quest .qh svg { animation: pcq-bob 1.6s ease-in-out infinite; }
    @keyframes pcq-bob { 50% { transform: translateY(-2px); } }
    #pc-quest #q-stop { border: 0; background: none; color: #e3c79a; font-size: 1.15rem; line-height: 1; cursor: pointer; padding: 0 2px; }
    #pc-quest #q-stop:hover { color: #fff; }
    #pc-quest .qt { display: block; border: 0; background: none; padding: 0; margin: 3px 0 1px; cursor: pointer; text-align: left;
      font: 700 1rem Georgia, "Iowan Old Style", serif; color: #fbecc8; text-shadow: 0 1px 0 #2e140a; }
    #pc-quest .qt:hover { text-decoration: underline; }
    #pc-quest .qd { color: #ecd9b6; font-size: 0.78rem; }
    #pc-quest .qp { display: flex; align-items: center; gap: 8px; margin-top: 6px; font-size: 0.72rem; color: #e3c79a; }
    #pc-quest .qp .bar { flex: 1; height: 7px; background: #2a1209; border: 1px solid #1c0b04; border-radius: 4px; overflow: hidden; }
    #pc-quest .qp .bar i { display: block; height: 100%; background: linear-gradient(180deg, #a9c66a, #4f7030); }
    #pc-quest .qf { display: flex; align-items: center; gap: 8px; margin-top: 7px; }
    #pc-quest .qf .where { flex: 1; font-size: 0.74rem; color: #f2c94c; }
    #pc-quest #q-find { cursor: pointer; color: #fbecc8; border: 1px solid #2e140a; border-radius: 6px; padding: 3px 9px;
      font: 700 0.74rem Georgia, "Iowan Old Style", serif;
      background: linear-gradient(180deg, #a3603a 0%, #8a4b2b 55%, #723c21 100%);
      box-shadow: inset 0 1px 0 rgba(255,215,170,0.35), 0 2px 0 #2e140a; }
    #pc-quest #q-find:hover { background: linear-gradient(180deg, #b56d43 0%, #9a5532 55%, #7f4426 100%); }
    #pc-notebook .quest .qmain { flex: 1; }
    #pc-notebook .quest .follow { flex: none; align-self: center; cursor: pointer; border: 1px solid #8a7a5c; border-radius: 6px; padding: 3px 10px;
      background: #fffaf0; color: #4a3a22; font: 700 0.72rem Inter, sans-serif; box-shadow: 0 1px 0 rgba(0,0,0,0.15); white-space: nowrap; }
    #pc-notebook .quest .follow:hover { background: #fff1c9; border-color: #b08a3a; }
    #pc-notebook .quest .follow.on { background: #f2c94c; border-color: #8a6410; color: #3a2a08; display: inline-flex; align-items: center; gap: 4px; }
    #pc-notebook .quest.following { background: rgba(242, 201, 76, 0.18); border-radius: 6px; margin: 0 -6px; padding: 2px 6px; }
    .pc-toast { position: fixed; left: 50%; top: 64px; transform: translateX(-50%); z-index: 70; background: #f6efd9; color: #2b2a26;
      border: 2px solid #6b4422; border-radius: 10px; padding: 10px 16px; font: 600 0.85rem Inter, sans-serif; box-shadow: 0 10px 30px rgba(0,0,0,0.5);
      animation: pcToast 4.2s ease forwards; pointer-events: none; }
    @keyframes pcToast { 0% { opacity: 0; transform: translate(-50%, -8px); } 8%, 85% { opacity: 1; transform: translate(-50%, 0); } 100% { opacity: 0; } }
    @media (max-width: 640px) {
      #pc-hud {
        max-width: calc(100vw - 16px);
        overflow-x: auto;
        gap: 8px;
        padding: 5px 7px;
      }
      #pc-notebook .book,
      #pc-notebook .book.wide {
        width: calc(100vw - 16px);
        height: min(86dvh, 620px);
      }
    }
  `;
  document.head.appendChild(nbStyle);

  const clock = document.createElement("div");
  clock.id = "pc-clock";
  clock.innerHTML = `<span class="sky"></span><span><div class="tm"></div><div class="dy"></div></span>`;
  document.body.appendChild(clock);
  const dots = (rows, color) => `<svg viewBox="0 0 11 11" width="22" height="22" shape-rendering="crispEdges" aria-hidden="true" fill="${color}">${rows
    .flatMap((row, y) => [...row].map((c, x) => (c === "#" ? `<rect x="${x}" y="${y}" width="1" height="1"/>` : ""))).join("")}</svg>`;
  const SUN = dots(["     #     ", " #   #   # ", "           ", "    ###    ", "   #####   ", "## ##### ##", "   #####   ", "    ###    ", "           ", " #   #   # ", "     #     "], "#ffd34d");
  const LOW_SUN = dots(["           ", "     #     ", " #   #   # ", "  #     #  ", "    ###    ", "   #####   ", "  #######  ", "  #######  ", "###########", "           ", "  #######  "], "#ffb04a");
  const MOON = dots(["    ###  # ", "   ##      ", "  ##       ", "  ##     # ", " ###       ", " ###       ", " ####      ", "  ####   # ", "  ######## ", "   ######  ", "     ###   "], "#f4ecc6");
  const DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
  let skyShown = "";
  function renderClock() {
    const m = townMinute();
    const h = Math.floor(m / 60);
    clock.querySelector(".tm").textContent = `${((h + 11) % 12) + 1}:${String(m % 60).padStart(2, "0")} ${h < 12 ? "AM" : "PM"}`;
    clock.querySelector(".dy").textContent = DAYS[Math.floor(window.__wbNowMs() / TOWN_DAY_MS) % 7];
    const [name, icon, back] = m >= 1200 || m < 330 ? ["night", MOON, "#1c2450"]
      : m >= 1080 || m < 420 ? ["low", LOW_SUN, "#7a4a7c"] : ["day", SUN, "#5fb0e6"];
    if (name !== skyShown) {
      skyShown = name;
      const sky = clock.querySelector(".sky");
      sky.innerHTML = icon;
      sky.style.background = back;
    }
  }
  renderClock();
  setInterval(renderClock, 250);

  const hud = document.createElement("div");
  hud.id = "pc-hud";
  document.body.appendChild(hud);
  const hudTab = document.createElement("button");
  hudTab.id = "pc-hud-tab";
  hudTab.setAttribute("aria-label", "Show the bar");
  document.body.appendChild(hudTab);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    hudTab.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    hudTab.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  hudTab.addEventListener("click", () => setHudMin(false));
  const menuEl = document.createElement("div");
  menuEl.id = "pc-menu";
  menuEl.setAttribute("role", "dialog");
  menuEl.setAttribute("aria-modal", "true");
  menuEl.setAttribute("aria-label", "Larry's menu");
  document.body.appendChild(menuEl);
  const notebook = document.createElement("div");
  notebook.id = "pc-notebook";
  notebook.setAttribute("role", "dialog");
  notebook.setAttribute("aria-modal", "true");
  document.body.appendChild(notebook);
  for (const el of [hud, menuEl, notebook]) {
    for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
      el.addEventListener(ev, (e) => e.stopPropagation());
    }
    for (const ev of ["touchstart", "touchmove", "touchend"]) {
      el.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
    }
  }

  const RACE_COLOR = { Human: "#e8c27a", Elf: "#9fe0a0", Dwarf: "#e0a070", Orc: "#a8c860" };
  const sheetUrl = (a) => `${apiBase}/api/worlds/${encodeURIComponent(a.world)}/my-characters/${encodeURIComponent(a.id)}`;

  function setActive(c, world) {
    active = c ? { id: c.id, name: c.name, world: world || getCurrentServerId() } : null;
    try {
      if (active) localStorage.setItem(ACTIVE_KEY, JSON.stringify(active));
      else localStorage.removeItem(ACTIVE_KEY);
    } catch {}
    activeSheet = c && c.level != null ? c : null;
    questsSeen = null;
    portraitBroken = "";
    renderHud();
    refreshActive();
  }

  // ── The quest being followed: a card under the bar's right end, and the marker in the world ──
  const questCard = document.createElement("div");
  questCard.id = "pc-quest";
  document.body.appendChild(questCard);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    questCard.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    questCard.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  questCard.addEventListener("click", (e) => {
    const t = e.target.closest && e.target.closest("button");
    if (!t) return;
    if (t.id === "q-find") window.__wbQuestFocus = true;
    else if (t.id === "q-stop") trackQuest(null);
    else if (t.id === "q-open") openNotebook("quests");
  });

  function followedQuest() {
    const c = activeSheet;
    if (!active || watching || !c || !c.active_quest) return null;
    return (c.quests || []).find((q) => q.id === c.active_quest && !q.done) || null;
  }

  // Tells the game what to mark: the character's head, and the quest's spot when the
  // character's own town is the world on screen.
  function syncQuestWorld() {
    const q = followedQuest();
    if (!q) { window.__wbQuest = null; return; }
    const here = (window.__wbCurrentServerId || getCurrentServerId() || "").toLowerCase();
    const home = String(active.world || "").toLowerCase();
    const t = here === home ? q.target : null;
    window.__wbQuest = { who: activeSheet.name, tx: t ? Number(t.x) : null, ty: t ? Number(t.y) : null, top: t ? Number(t.top ?? t.y) : null };
  }

  function renderQuestCard() {
    syncQuestWorld();
    const q = followedQuest();
    const show = !!q && !document.getElementById("pc-start")?.classList.contains("open");
    questCard.classList.toggle("on", show);
    if (!show) { questCard.__key = ""; return; }
    const here = (window.__wbCurrentServerId || getCurrentServerId() || "").toLowerCase();
    const away = here !== String(active.world || "").toLowerCase();
    const key = JSON.stringify([q.id, q.have, q.need, q.target && q.target.name, away]);
    if (questCard.__key === key) return;
    questCard.__key = key;
    const pct = Math.round((100 * (q.have || 0)) / Math.max(1, q.need || 1));
    const where = away ? "Back in town" : q.target ? escapeHtml(q.target.name) : "";
    questCard.innerHTML = `
      <div class="qh">${ICON_PIN(16)}<span class="lbl">Following</span><button id="q-stop" title="Stop following">×</button></div>
      <button id="q-open" class="qt" title="Open your quests">${escapeHtml(q.title)}</button>
      <div class="qd">${escapeHtml(q.detail)}</div>
      <div class="qp"><span class="bar"><i style="width:${pct}%"></i></span><span>${fmt(q.have)} / ${fmt(q.need)}</span></div>
      ${q.target || away ? `<div class="qf"><span class="where">${where}</span>${away ? "" : `<button id="q-find">Find it</button>`}</div>` : ""}`;
  }
  setInterval(renderQuestCard, 1000);

  async function trackQuest(id) {
    if (!active) return;
    try {
      const res = await fetch(`${sheetUrl(active)}/quest`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ quest: id }),
      });
      if (!res.ok) throw new Error((await res.text()) || "Couldn't follow that quest");
      if (activeSheet) activeSheet = { ...activeSheet, active_quest: id };
      renderQuestCard();
      if (notebook.classList.contains("open")) renderNotebook();
      if (id) {
        const q = followedQuest();
        closeNotebook();
        if (q && q.target) window.__wbQuestFocus = true;
        toast(`Following: ${q ? q.title : "quest"}`);
      }
      refreshActive();
    } catch (e) {
      toast(String(e.message || e));
    }
  }

  const hudPop = document.createElement("div");
  hudPop.id = "pc-hud-pop";
  document.body.appendChild(hudPop);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    hudPop.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    hudPop.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  const popShownFor = new Set();

  function setHudMin(v) {
    hudMin = !!v;
    try { localStorage.setItem("wb-hud-min", hudMin ? "1" : "0"); } catch {}
    if (hudMin) closeConnectPop();
    hud.__key = "";
    renderHud();
  }

  function renderHudTab(c, online) {
    const key = JSON.stringify([c.name, c.level, online]);
    if (hudTab.__key !== key) {
      hudTab.__key = key;
      hudTab.innerHTML = `<span class="dot ${online ? "on" : "off"}"></span><span class="nm">${escapeHtml(c.name)}</span><span class="lv">Lv ${fmt(c.level)}</span>${ICON_CHEVRON_DOWN}`;
      hudTab.title = "Show the bar";
    }
    hudTab.classList.add("on");
  }

  function renderHud() {
    renderQuestCard();
    const bFab = document.getElementById("pc-battle-fab");
    if (bFab) bFab.classList.toggle("on", !!watching);
    if (!active || watching) { hud.classList.remove("on"); hudTab.classList.remove("on"); closeConnectPop(); return; }
    if (hudMin) {
      const c0 = activeSheet || { name: active.name, level: 1 };
      hud.classList.remove("on");
      renderHudTab(c0, !!(activeSheet && activeSheet.ai_online));
      return;
    }
    hudTab.classList.remove("on");
    const c = activeSheet || { name: active.name, race: "", level: 1, level_progress: 0, level_needs: 100, gold: 0, gems: 0 };
    const pct = Math.round((100 * (c.level_progress || 0)) / Math.max(1, c.level_needs || 100));
    const left = Math.max(0, (c.level_needs || 100) - (c.level_progress || 0));
    const online = !!(activeSheet && activeSheet.ai_online);
    const known = !!activeSheet;
    const inBattleNow = !!(typeof curBattle !== "undefined" && curBattle && !curBattle.finished);
    // Redraw only when something the bar shows has changed, so a click on it is never lost.
    const key = JSON.stringify([c.name, c.race, c.level, c.level_progress, c.level_needs, c.experience, c.gold, c.gems, known, online, c.portrait_at || "", portraitBroken, chatOpen, drunkWord(c), inBattleNow]);
    if (hud.__key === key && hud.classList.contains("on")) return;
    hud.__key = key;
    hud.innerHTML = `
      <span class="who">
        ${known && portraitBroken !== portraitUrl(c)
          ? `<button class="face pic" id="hud-face" title="Retake ${escapeHtml(c.name)}'s snapshot"><img alt="${escapeHtml(c.name)}" src="${escapeHtml(portraitUrl(c))}"><span class="cam">${ICON_CAMERA}</span></button>`
          : `<button class="face" id="hud-face" title="Take ${escapeHtml(c.name)}'s snapshot" style="background:${RACE_COLOR[c.race] || "#c2c6ce"}">${escapeHtml((c.name || "?").charAt(0).toUpperCase())}<span class="cam">${ICON_CAMERA}</span></button>`}
        <span><div class="nm">${escapeHtml(c.name)}</div><div class="lv">Level ${fmt(c.level)}${c.race ? ` · ${escapeHtml(c.race)}` : ""}${drunkWord(c) ? ` · <b style="color:#ffb347">${escapeHtml(drunkWord(c))}</b>` : ""}</div></span>
      </span>
      <div class="xp" title="${fmt(c.experience)} experience in all, ${fmt(left)} to level ${fmt((c.level || 1) + 1)}">
        <div class="bar"><i style="width:${pct}%"></i></div>
        <div class="t">${fmt(c.level_progress)} / ${fmt(c.level_needs)} XP</div>
      </div>
      <span class="sep"></span>
      <span class="cur" title="Coins">${ICON_COIN(22)} ${fmt(c.gold)}</span>
      <span class="cur" title="Gems">${ICON_GEM(22)} ${fmt(c.gems)}</span>
      <span class="sep"></span>
      ${known ? (online
        ? `<button class="chip on" id="hud-status" title="An AI is playing ${escapeHtml(c.name)}"><span class="dot"></span>AI connected</button>`
        : `<button class="chip off" id="hud-status" title="How to connect an AI"><span class="dot"></span>Not connected</button>`) : ""}
      <button class="nb-btn" id="hud-nb" title="Notebook: inventory, stats, quests and map" aria-label="Open notebook">${ICON_NOTEBOOK(30)}</button>
      <button class="fight-btn${inBattleNow ? " live" : ""}" id="hud-battle" title="Battle Arena: start a fight or pit two characters against each other" aria-label="Battle Arena">${ICON_SWORDS}<span>${inBattleNow ? "In Battle" : "Fight"}</span></button>
      <button class="ibtn ${chatOpen ? "on" : ""}" id="hud-chat" title="${chatOpen ? "Close" : "Open"} the world chat" aria-label="World chat" aria-pressed="${chatOpen}">${ICON_WORLD_CHAT}</button>
      <button class="ibtn" id="hud-talk" title="Talk to ${escapeHtml(c.name)}" aria-label="Talk">${ICON_TALK}</button>
      <button class="ibtn" id="hud-exit" title="Exit to the main screen" aria-label="Exit to the main screen">${ICON_EXIT}</button>
      <button class="ibtn min" id="hud-min" title="Hide the bar" aria-label="Hide the bar">${ICON_CHEVRON_UP}</button>`;
    hud.classList.add("on");
    hud.querySelector("#hud-min").addEventListener("click", () => setHudMin(true));
    hud.querySelector("#hud-nb").addEventListener("click", () => { closeConnectPop(); openNotebook(); });
    hud.querySelector("#hud-battle").addEventListener("click", () => {
      closeConnectPop();
      if (inBattleNow && !battleHud.classList.contains("open")) {
        openBattle(curBattle, true);
      } else if (typeof window.__wbOpenArena === "function") {
        window.__wbOpenArena();
      }
    });
    hud.querySelector("#hud-talk").addEventListener("click", () => {
      closeConnectPop();
      if (activeSheet) openTalk(activeSheet);
    });
    hud.querySelector("#hud-exit").addEventListener("click", () => exitToStart());
    hud.querySelector("#hud-face").addEventListener("click", () => retakeSnapshot());
    const pic = hud.querySelector("#hud-face img");
    if (pic) pic.addEventListener("error", () => {
      // Not in the world to be pictured yet: show the initial until a snapshot can be taken.
      portraitBroken = pic.getAttribute("src");
      hud.__key = "";
      renderHud();
    }, { once: true });
    hud.querySelector("#hud-chat").addEventListener("click", () => {
      chatOpen = !chatOpen;
      try { localStorage.setItem("wb-chat-open", chatOpen ? "1" : "0"); } catch {}
      sendChat(chatOpen);
      renderHud();
    });
    hud.querySelector("#hud-status")?.addEventListener("click", () => {
      if (online) { if (activeSheet) openTalk(activeSheet); return; }
      if (hudPop.classList.contains("open")) closeConnectPop(); else openConnectPop();
    });
    if (hudPop.classList.contains("open")) {
      if (online) closeConnectPop(); else placeConnectPop();
    }
  }

  // ── The Loggers Bar: how drunk they are, and Larry's menu ──
  // How it shows by their name: nothing until they're tipsy.
  function drunkWord(c) {
    const s = c && c.bar && c.bar.state;
    return s === "tipsy drunk" ? "Tipsy drunk" : s === "drunk" ? "Drunk" : s === "passed out" ? "Passed out" : "";
  }
  // After something at the bar: go with them as they go in and out (the game waits until it's
  // heard that they have).
  function barChanged(who, got, wasIn) {
    if (!got.bar || !active || active.id !== who.id) return;
    if (activeSheet && activeSheet.id === who.id) {
      activeSheet.bar = got.bar;
      if (typeof got.gold === "number") activeSheet.gold = got.gold;
    }
    if (wasIn !== !!got.bar.in_bar) (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(`${who.name}@${got.bar.in_bar ? "in" : "out"}`);
    renderHud();
    refreshActive();
  }

  // The board on the counter, up close. The game opens it when it's clicked or tapped, and so does
  // asking for the menu in the talk window, or the character's AI (SHOW_MENU). Clicking a drink on
  // it buys it for the character you play as, into their inventory.
  let menuDrinks = null, menuAt = 0, menuTypedAt = 0, menuBusy = false;
  const menuAskedSeen = {};
  // Their AI put the board up: once for each time it does.
  function menuAsked(id, at) {
    if (!at || menuAskedSeen[id] === at) return;
    menuAskedSeen[id] = at;
    if (Date.now() - menuTypedAt < 45000) { menuTypedAt = 0; return; }
    openBarMenu();
  }
  // Who a drink off the board is for: the character you play as, if this browser may buy for them.
  function menuBuyer() {
    if (!active || watching) return null;
    let token = null;
    try { token = localStorage.getItem(tokenKey(active.id)); } catch {}
    return token ? { id: active.id, name: active.name, token, at: sheetUrl(active) } : null;
  }
  async function openBarMenu() {
    if (menuEl.classList.contains("open")) return;
    const who = menuBuyer();
    menuEl.innerHTML = `<div class="m-board" role="dialog" aria-label="The Loggers Bar menu"><button class="m-close" aria-label="Close the menu">&times;</button>
      <div class="m-head"><b>The Loggers Bar</b><span id="m-purse">Larry's menu, in coins</span></div>
      <div class="m-list" tabindex="0">One moment...</div>
      <div class="m-own"></div>
      <div class="m-foot" role="status"></div></div>`;
    menuEl.classList.add("open");
    menuAt = Date.now();
    menuEl.querySelector(".m-close").addEventListener("click", closeBarMenu);
    menuEl.querySelector(".m-close").focus();
    menuEl.querySelector(".m-foot").textContent = who
      ? `Click a drink to buy it. It goes in ${who.name}'s inventory, to drink whenever you like.`
      : active && !watching
        ? `Only the browser ${active.name} was made in can buy drinks for them.`
        : "To buy a drink, play as a character first.";
    const list = menuEl.querySelector(".m-list");
    try {
      if (!menuDrinks) {
        const res = await fetch(`${apiBase}/api/bar-menu`);
        if (!res.ok) throw new Error("no menu");
        menuDrinks = (await res.json()).menu || [];
      }
      const kinds = [...new Set(menuDrinks.map((d) => d.kind))];
      const row = (d) => {
        const inner = `${drinkIcon(d)}<span>${escapeHtml(d.name)}</span><i></i><em>${fmt(d.price)}</em>`;
        const name = escapeHtml(d.name), note = escapeHtml(d.note);
        if (!who) return `<div class="m-row"><div class="m-drink" title="${note}">${inner}</div></div>`;
        return `<div class="m-row"><button class="m-drink" data-buy="${name}" data-price="${d.price}" title="${note}" aria-label="Buy ${name}, ${fmt(d.price)} coins">${inner}</button></div>`;
      };
      list.innerHTML = kinds.map((k) => `<div class="m-kind"><h3>${escapeHtml(k)}</h3>${menuDrinks.filter((d) => d.kind === k).map(row).join("")}</div>`).join("");
      paintMenu();
    } catch {
      list.textContent = "Can't make out the menu just now. Try again in a moment.";
    }
  }
  const drinkIcon = (d) => (d && /^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(d.icon || "") ? `<img src="${d.icon}" alt="">` : "");
  // The drinks in their inventory, each a button that has them drink one.
  function ownDrinks(c) {
    const has = (c && c.bar && c.bar.carrying) || [];
    if (!has.length || !menuBuyer()) return "";
    const pic = (name) => drinkIcon([...(menuDrinks || []), ...((c.inventory && c.inventory.pack) || [])].find((d) => d.name === name && d.icon));
    return `<div class="wb-own"><span>In the inventory:</span>${has.map((d) => `<button data-drink="${escapeHtml(d.name)}" aria-disabled="${!!c.bar.passed_out}">${pic(d.name)}Drink ${escapeHtml(d.name)}${d.qty > 1 ? ` (${fmt(d.qty)})` : ""}</button>`).join("")}</div>`;
  }
  // What they have to spend, which drinks that will still buy, and the ones they've got.
  function paintMenu() {
    if (!menuEl.classList.contains("open") || !menuBuyer() || !activeSheet || activeSheet.id !== active.id) return;
    const gold = Number(activeSheet.gold || 0);
    const out = !!(activeSheet.bar && activeSheet.bar.passed_out);
    menuEl.querySelector("#m-purse").textContent = `${activeSheet.name} has ${fmt(gold)} coin${gold === 1 ? "" : "s"}`;
    const own = menuEl.querySelector(".m-own"), html = ownDrinks(activeSheet);
    if (own.__html !== html) {
      const at = own.contains(document.activeElement) ? document.activeElement.dataset.drink : null;
      own.innerHTML = own.__html = html;
      const same = at && [...own.querySelectorAll("button")].find((b) => b.dataset.drink === at);
      if (same) same.focus(); else if (at) menuEl.querySelector(".m-close").focus();
    }
    menuEl.querySelectorAll("[data-buy]").forEach((b) => b.setAttribute("aria-disabled", String(out || Number(b.dataset.price) > gold)));
  }
  function menuSays(text, how) {
    const foot = menuEl.querySelector(".m-foot");
    if (foot) { foot.className = `m-foot ${how || ""}`; foot.textContent = text; }
  }
  // "20:14" the way the town clock shows it.
  const clock12 = (t) => {
    const [h, m] = String(t).split(":");
    return `${Number(h) % 12 || 12}:${m} ${Number(h) < 12 ? "AM" : "PM"}`;
  };
  // Buys the drink on this button, or has them drink it: from the board or the notebook, and
  // `says` is where to put what came of it.
  async function doDrink(btn, says) {
    const who = menuBuyer();
    if (!who || menuBusy) return;
    const mine = activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const bar = (mine && mine.bar) || {};
    if (btn.getAttribute("aria-disabled") === "true") {
      says(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough coins for that.`, "no");
      return;
    }
    const board = menuEl.querySelector(".m-board");
    menuBusy = true;
    if (board) board.classList.add("busy");
    try {
      const res = await fetch(`${who.at}/bar`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify(btn.dataset.buy ? { do: "buy", drink: btn.dataset.buy } : { do: "drink", drink: btn.dataset.drink }),
      });
      if (!res.ok) { says((await res.text()).slice(0, 200) || "That didn't work just now.", "no"); return; }
      const got = await res.json();
      barChanged(who, got, !!bar.in_bar);
      paintMenu();
      if (notebook.classList.contains("open")) renderNotebook();
      says(got.text, "ok");
    } catch {
      says("Can't reach the game. Try again in a moment.", "no");
    } finally {
      menuBusy = false;
      if (board) board.classList.remove("busy");
    }
  }
  function closeBarMenu() { menuEl.classList.remove("open"); }
  // (Not on the tail of the very tap that opened it.)
  menuEl.addEventListener("click", (e) => {
    if (Date.now() - menuAt <= 400) return;
    if (e.target === menuEl) { closeBarMenu(); return; }
    const b = e.target.closest("[data-buy], [data-drink]");
    if (b) doDrink(b, menuSays);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && menuEl.classList.contains("open")) { e.stopPropagation(); closeBarMenu(); }
  }, true);
  window.__wbOpenBarMenu = openBarMenu;

  // ── Monster Legends-Style 1v1 Battle Arena & Live Battle Bar ──
  // Secret weapon abilities stay strictly on the backend & MCP agent.
  // The UI only shows HP, Stamina, Weapon rarity badge, Statuses, Log, generic static
  // quick-command phrases, and natural-language input.
  const bStyle = document.createElement("style");
  bStyle.textContent = `
    #pc-hud .fight-btn { display: inline-flex; align-items: center; gap: 5px; padding: 6px 11px; border-radius: 9px;
      background: linear-gradient(180deg, #b84b2a 0%, #832f17 100%); color: #fff6e5;
      border: 1px solid #f2b47c; font: 800 0.76rem Inter, sans-serif; cursor: pointer; white-space: nowrap;
      box-shadow: 0 2px 8px rgba(0,0,0,0.3); }
    #pc-hud .fight-btn:hover { filter: brightness(1.1); }
    #pc-hud .fight-btn svg { width: 14px; height: 14px; }
    #pc-hud .fight-btn.live { background: linear-gradient(180deg, #d66828 0%, #9b3714 100%);
      animation: wbFightPulse 1.8s ease-in-out infinite; }
    @keyframes wbFightPulse { 0%,100% { box-shadow: 0 0 0 0 rgba(242,180,124,0.45); } 50% { box-shadow: 0 0 12px 2px rgba(242,180,124,0.65); } }
    #pc-battle-fab { position: fixed; top: 14px; left: 50%; transform: translateX(-50%); z-index: 54;
      display: none; align-items: center; gap: 7px; padding: 8px 15px; border-radius: 10px;
      background: linear-gradient(180deg, #a64324 0%, #6d2612 100%); color: #fff5e2;
      border: 1px solid #f2b47c; font: 800 0.84rem Inter, sans-serif; cursor: pointer;
      box-shadow: 0 4px 14px rgba(0,0,0,0.45); }
    #pc-battle-fab.on { display: inline-flex; }
    #pc-battle-fab:hover { filter: brightness(1.1); }
    #pc-battle-pick { position: fixed; inset: 0; z-index: 75; display: none; align-items: center; justify-content: center;
      background: rgba(12,13,18,0.68); padding: 16px; }
    #pc-battle-pick.open { display: flex; }
    #pc-battle-pick .bp-card { width: min(460px, 100%); background: #22242a; color: #f5f2e8;
      border: 1px solid #595e6b; border-radius: 14px; padding: 18px; box-shadow: 0 18px 46px rgba(0,0,0,0.6);
      display: flex; flex-direction: column; gap: 11px; font-family: Inter, system-ui, sans-serif; }
    #pc-battle-pick .bp-head { display: flex; justify-content: space-between; align-items: center; }
    #pc-battle-pick .bp-head h2 { margin: 0; font-size: 1.08rem; display: flex; align-items: center; gap: 8px; }
    #pc-battle-pick .bp-close { background: none; border: 0; color: #b6bac5; font-size: 1.4rem; cursor: pointer; line-height: 1; }
    #pc-battle-pick .bp-quick { width: 100%; padding: 11px 14px; border-radius: 10px; border: 1px solid #f6cf78;
      background: linear-gradient(180deg, #e8b85a 0%, #c98f32 100%); color: #1d1609;
      font: 800 0.92rem Inter, sans-serif; cursor: pointer; display: flex; flex-direction: column; align-items: center; gap: 2px;
      box-shadow: 0 4px 14px rgba(232,184,90,0.28); }
    #pc-battle-pick .bp-quick:hover { filter: brightness(1.06); }
    #pc-battle-pick .bp-quick small { font-size: 0.72rem; font-weight: 600; opacity: 0.85; }
    #pc-battle-pick .bp-quick:disabled { opacity: 0.55; cursor: default; }
    #pc-battle-pick .bp-div { display: flex; align-items: center; gap: 8px; font-size: 0.68rem; text-transform: uppercase; letter-spacing: 0.08em; color: #8f95a3; }
    #pc-battle-pick .bp-div::before, #pc-battle-pick .bp-div::after { content: ""; flex: 1; height: 1px; background: #3a3e49; }
    #pc-battle-pick label { display: block; font-size: 0.72rem; text-transform: uppercase; letter-spacing: 0.05em; color: #aeb3c0; margin-bottom: 4px; font-weight: 700; }
    #pc-battle-pick select { width: 100%; padding: 9px 10px; border-radius: 9px; border: 1px solid #4f5460; background: #181a1f; color: #f5f2e8; font: inherit; font-size: 0.86rem; }
    #pc-battle-pick .bp-vs-row { display: flex; align-items: center; justify-content: center; gap: 10px; }
    #pc-battle-pick .bp-vs { font-weight: 900; font-size: 0.8rem; letter-spacing: 0.14em; color: #f2c94c; }
    #pc-battle-pick .bp-swap { background: #2d313b; border: 1px solid #4f5460; color: #e2e5ec; border-radius: 7px; padding: 3px 9px; font: 700 0.72rem Inter, sans-serif; cursor: pointer; }
    #pc-battle-pick .bp-swap:hover { background: #383d4a; }
    #pc-battle-pick .bp-err { color: #ff8a8a; font-size: 0.8rem; min-height: 16px; }
    #pc-battle-pick .bp-active { border-top: 1px solid #393d47; padding-top: 10px; display: flex; flex-direction: column; gap: 6px; max-height: 140px; overflow-y: auto; }
    #pc-battle-pick .bp-row { display: flex; justify-content: space-between; align-items: center; gap: 8px; background: #1a1c22; padding: 7px 10px; border-radius: 8px; font-size: 0.82rem; }
    #pc-battle-hud { position: fixed; bottom: 14px; left: 50%; transform: translateX(-50%); z-index: 62;
      width: min(700px, calc(100vw - 16px)); display: none; flex-direction: column; gap: 8px;
      background: rgba(23, 24, 30, 0.95); border: 1.5px solid #6b583d; border-radius: 14px; padding: 12px 14px;
      box-shadow: 0 12px 38px rgba(0,0,0,0.68); color: #f6f1e3; font-family: Inter, system-ui, sans-serif; }
    #pc-battle-hud.open { display: flex; }
    #pc-battle-hud .bh-top { display: flex; justify-content: space-between; align-items: center; font-size: 0.74rem; color: #c7bfa8; gap: 8px; }
    #pc-battle-hud .bh-top b { color: #f2d27a; }
    #pc-battle-hud .bh-top-r { display: inline-flex; align-items: center; gap: 8px; }
    #pc-battle-hud .bh-link { background: rgba(255,255,255,0.06); border: 1px solid #494d59; color: #dedbd2; font: 700 0.7rem Inter, sans-serif; border-radius: 6px; padding: 2px 8px; cursor: pointer; }
    #pc-battle-hud .bh-link:hover { background: rgba(255,255,255,0.12); }
    #pc-battle-hud .bh-x { background: none; border: 0; color: #b6bac5; font-size: 1.25rem; cursor: pointer; line-height: 1; padding: 0 4px; }
    #pc-battle-hud .bh-fighters { display: grid; grid-template-columns: 1fr auto 1fr; gap: 10px; align-items: stretch; }
    #pc-battle-hud .bh-f { background: rgba(255,255,255,0.04); border: 1px solid #3c404b; border-radius: 10px; padding: 8px 10px; display: flex; flex-direction: column; gap: 4px; }
    #pc-battle-hud .bh-f.turn { border-color: #f2d27a; box-shadow: 0 0 12px rgba(242,210,122,0.32); }
    #pc-battle-hud .bh-f.r { text-align: right; }
    #pc-battle-hud .bh-nm { font-weight: 800; font-size: 0.9rem; display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
    #pc-battle-hud .bh-f.r .bh-nm { justify-content: flex-end; }
    #pc-battle-hud .bh-turn { font-size: 0.62rem; font-weight: 800; text-transform: uppercase; letter-spacing: 0.06em; padding: 1px 6px; border-radius: 99px; background: #f2d27a; color: #1d1912; }
    #pc-battle-hud .bh-wp { font-size: 0.71rem; font-weight: 700; display: inline-flex; align-items: center; gap: 4px; padding: 1px 7px; border-radius: 6px; border: 1px solid currentColor; width: fit-content; }
    #pc-battle-hud .bh-f.r .bh-wp { margin-left: auto; }
    #pc-battle-hud .bh-bar { height: 9px; border-radius: 5px; background: #121318; overflow: hidden; border: 1px solid #2e313a; }
    #pc-battle-hud .bh-bar i { display: block; height: 100%; transition: width 0.25s ease; }
    #pc-battle-hud .bh-bar.hp i { background: linear-gradient(90deg, #e04848, #ff7a59); }
    #pc-battle-hud .bh-bar.st { height: 6px; }
    #pc-battle-hud .bh-bar.st i { background: linear-gradient(90deg, #3ea6ff, #68d4ff); }
    #pc-battle-hud .bh-num { font-size: 0.68rem; color: #c4c7d0; }
    #pc-battle-hud .bh-st { display: flex; gap: 4px; flex-wrap: wrap; min-height: 16px; }
    #pc-battle-hud .bh-f.r .bh-st { justify-content: flex-end; }
    #pc-battle-hud .bh-chip { font-size: 0.64rem; font-weight: 700; padding: 1px 6px; border-radius: 99px; background: #2d313d; color: #e9ecf4; }
    #pc-battle-hud .bh-vs { display: flex; align-items: center; justify-content: center; font-weight: 900; color: #f2c94c; font-size: 0.85rem; }
    #pc-battle-hud .bh-log { background: #14161b; border: 1px solid #2f333e; border-radius: 8px; padding: 6px 9px; font-size: 0.74rem; color: #bab6aa; max-height: 76px; overflow-y: auto; display: flex; flex-direction: column; gap: 3px; }
    #pc-battle-hud .bh-log div:last-child { color: #fff6dc; font-weight: 600; }
    #pc-battle-hud .bh-tip { font-size: 0.71rem; color: #d8c89e; background: rgba(242,210,122,0.09); border: 1px solid rgba(242,210,122,0.22); border-radius: 7px; padding: 4px 8px; }
    #pc-battle-hud .bh-quick { display: flex; gap: 6px; flex-wrap: wrap; }
    #pc-battle-hud .bh-q { flex: 1 1 auto; min-width: 92px; padding: 7px 10px; border-radius: 9px;
      border: 1px solid #4d5363; background: #262934; color: #f6f1e3; font: 700 0.75rem Inter, sans-serif;
      cursor: pointer; transition: transform 0.08s ease, background 0.15s ease; }
    #pc-battle-hud .bh-q:hover:not(:disabled) { background: #333847; border-color: #d8b56c; transform: translateY(-1px); }
    #pc-battle-hud .bh-q.ult { border-color: #e8b85a; background: rgba(232,184,90,0.14); color: #ffe39a; }
    #pc-battle-hud .bh-q:disabled { opacity: 0.5; cursor: default; }
    #pc-battle-hud .bh-cmd { display: flex; gap: 6px; flex-wrap: wrap; }
    #pc-battle-hud .bh-cmd input { flex: 1 1 190px; padding: 8px 10px; border-radius: 8px; border: 1px solid #4c515f; background: #15171d; color: #f6f1e3; font: inherit; font-size: 0.82rem; }
    #pc-battle-hud .bh-btn { padding: 7px 11px; border-radius: 8px; border: 1px solid #595e6b; background: #2d313b; color: #f6f1e3; font: 700 0.78rem Inter, sans-serif; cursor: pointer; }
    #pc-battle-hud .bh-btn.pri { background: #e8b85a; border-color: #e8b85a; color: #1d180e; }
    #pc-battle-hud .bh-btn.auto-on { background: #2d6a4f; border-color: #52b788; color: #eafff2; }
    #pc-battle-hud .bh-btn.warn { background: #4a2323; border-color: #8f3e3e; color: #ffd4d4; }
    #pc-battle-hud .bh-btn:disabled { opacity: 0.5; cursor: default; }
    #pc-battle-hud .bh-msg { font-size: 0.74rem; min-height: 14px; color: #ff9c9c; }
    #pc-battle-hud .bh-msg.hint { color: #ffd27a; }
    #pc-battle-hud .bh-msg.info { color: #9ce6b8; }
    #pc-battle-hud .bh-win { background: rgba(242, 210, 122, 0.14); border: 1px solid #f2d27a; border-radius: 9px; padding: 8px 10px; display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; font-size: 0.82rem; }
    @media (max-width: 560px) {
      #pc-battle-hud .bh-fighters { grid-template-columns: 1fr; gap: 6px; }
      #pc-battle-hud .bh-vs { display: none; }
      #pc-battle-hud .bh-f.r { text-align: left; }
      #pc-battle-hud .bh-f.r .bh-nm, #pc-battle-hud .bh-f.r .bh-st { justify-content: flex-start; }
      #pc-battle-hud .bh-f.r .bh-wp { margin-left: 0; }
      #pc-battle-hud .bh-q { min-width: calc(50% - 4px); }
    }
  `;
  document.head.appendChild(bStyle);

  const battleFab = document.createElement("button");
  battleFab.id = "pc-battle-fab";
  battleFab.type = "button";
  battleFab.innerHTML = `${ICON_SWORDS}<span>Fight / Arena</span>`;
  document.body.appendChild(battleFab);

  const battlePick = document.createElement("div");
  battlePick.id = "pc-battle-pick";
  document.body.appendChild(battlePick);

  const battleHud = document.createElement("div");
  battleHud.id = "pc-battle-hud";
  document.body.appendChild(battleHud);

  for (const el of [battleFab, battlePick, battleHud]) {
    for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
      el.addEventListener(ev, (e) => e.stopPropagation());
    }
    for (const ev of ["touchstart", "touchmove", "touchend"]) {
      el.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
    }
  }

  var curBattle = null;
  let battleBusy = false;
  let battleMsg = "";
  let battleMsgKind = "";
  let battlePollTimer = null;
  let autoPlayTimer = null;
  let autoPlayOn = false;
  let lastBattleRenderKey = "";

  // Static generic English quick-command phrases ONLY — zero secret weapon ability info ever touches the frontend!
  const QUICK_PHRASES = [
    { label: "⚡ Light attack", phrase: "Hey, do a light attack", cls: "" },
    { label: "💥 Big slash", phrase: "Hey, please do big slash", cls: "" },
    { label: "✨ Special / Stun", phrase: "Use a special tactical move", cls: "" },
    { label: "🔥 Big ultimate", phrase: "Big ultimate", cls: "ult" },
    { label: "🔋 Recharge", phrase: "Recharge", cls: "" },
  ];

  const STATUS_ICONS = { burn: "🔥", stun: "⚡", shield: "🛡️", bleed: "🩸", weaken: "⬇️" };
  const battlesUrl = () => `${apiBase}/api/worlds/${encodeURIComponent(getCurrentServerId() || "")}/battles`;

  function focusBattleArena(battle) {
    const f0 = battle && battle.fighters && battle.fighters[0];
    if (f0 && f0.name) {
      (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(`${f0.name}@in`);
    }
  }

  function stopAutoPlay() {
    autoPlayOn = false;
    if (autoPlayTimer) { clearInterval(autoPlayTimer); autoPlayTimer = null; }
  }

  async function runAutoStepOnce() {
    if (battleBusy || !curBattle || curBattle.finished) {
      if (curBattle && curBattle.finished) stopAutoPlay();
      return;
    }
    battleBusy = true;
    battleMsg = "";
    battleMsgKind = "";
    renderBattleHud();
    try {
      const res = await fetch(`${battlesUrl()}/${curBattle.id}/auto-step`, { method: "POST" });
      if (!res.ok) throw new Error((await res.text()) || "Auto turn failed");
      const got = await res.json();
      if (got.battle) curBattle = got.battle;
      if (curBattle.finished) { stopAutoPlay(); refreshActive(); renderHud(); }
    } catch (e) {
      stopAutoPlay();
      battleMsg = String(e.message || e).slice(0, 180);
      battleMsgKind = /recover|stamina|breath|energy/i.test(battleMsg) ? "hint" : "";
    } finally {
      battleBusy = false;
      renderBattleHud();
    }
  }

  function toggleAutoPlay() {
    if (autoPlayOn) {
      stopAutoPlay();
      renderBattleHud();
      return;
    }
    if (!curBattle || curBattle.finished) return;
    autoPlayOn = true;
    renderBattleHud();
    runAutoStepOnce();
    autoPlayTimer = setInterval(() => {
      if (!autoPlayOn || !battleHud.classList.contains("open") || !curBattle || curBattle.finished) {
        stopAutoPlay();
        renderBattleHud();
        return;
      }
      runAutoStepOnce();
    }, 1350);
  }

  function startBattlePoll() {
    if (battlePollTimer) return;
    battlePollTimer = setInterval(async () => {
      if (!curBattle || !battleHud.classList.contains("open") || battleBusy) return;
      try {
        const res = await fetch(battlesUrl());
        if (!res.ok) return;
        const data = await res.json();
        const found = (data.battles || []).find((b) => b.id === curBattle.id);
        if (found) {
          const prevFinished = !!curBattle.finished;
          curBattle = found;
          if (found.finished) stopAutoPlay();
          renderBattleHud();
          if (found.finished !== prevFinished) renderHud();
        }
      } catch {}
    }, 2500);
  }
  function stopBattlePoll() {
    if (battlePollTimer) { clearInterval(battlePollTimer); battlePollTimer = null; }
  }

  function openBattle(battle, focus) {
    if (!battle) return;
    stopAutoPlay();
    curBattle = battle;
    battleMsg = "";
    battleMsgKind = "";
    lastBattleRenderKey = "";
    battleHud.classList.add("open");
    renderBattleHud(true);
    renderHud();
    if (focus) focusBattleArena(battle);
    startBattlePoll();
  }
  function closeBattleHud() {
    stopAutoPlay();
    battleHud.classList.remove("open");
    stopBattlePoll();
    renderHud();
  }
  window.__wbOpenBattle = openBattle;

  function renderFighterCard(f, isTurn, right) {
    const hpPct = Math.max(0, Math.min(100, Math.round((100 * (Number(f.hp) || 0)) / Math.max(1, Number(f.max_hp) || 100))));
    const stPct = Math.max(0, Math.min(100, Math.round((100 * (Number(f.stamina) || 0)) / Math.max(1, Number(f.max_stamina) || 100))));
    const col = /^#[0-9a-fA-F]{6}$/.test(f.aura_color || "") ? f.aura_color : "#68b4ff";
    const statuses = (f.statuses || []).map((s) =>
      `<span class="bh-chip">${STATUS_ICONS[s.kind] || "•"} ${escapeHtml(s.label || s.kind)} ${escapeHtml(s.turns)}</span>`
    ).join("");
    return `
      <div class="bh-f${right ? " r" : ""}${isTurn ? " turn" : ""}">
        <div class="bh-nm">${isTurn && !right ? `<span class="bh-turn">Turn</span>` : ""}<span>${escapeHtml(f.name)}</span>${isTurn && right ? `<span class="bh-turn">Turn</span>` : ""}</div>
        <div class="bh-wp" style="color:${col}">${escapeHtml(f.weapon_name || "Unarmed")}</div>
        <div class="bh-bar hp"><i style="width:${hpPct}%"></i></div>
        <div class="bh-num">HP ${fmt(f.hp)} / ${fmt(f.max_hp)} &middot; ${escapeHtml(f.race || "")}</div>
        <div class="bh-bar st"><i style="width:${stPct}%"></i></div>
        <div class="bh-num">Stamina ${fmt(f.stamina)} / ${fmt(f.max_stamina)}</div>
        <div class="bh-st">${statuses}</div>
      </div>`;
  }

  function renderBattleHud(force) {
    if (!curBattle) return;
    const b = curBattle;
    const logLen = (b.log || []).length;
    const turnName = b.turn_name || "";
    const aiOwned = !!(activeSheet && activeSheet.ai_online && activeSheet.name && activeSheet.name.toLowerCase() === turnName.toLowerCase());
    const renderKey = JSON.stringify([b.id, b.turn_number, b.finished, logLen, b.turn_unit_id, b.fighters.map((f) => [f.hp, f.stamina, (f.statuses || []).length]), battleBusy, battleMsg, battleMsgKind, autoPlayOn, aiOwned]);
    if (!force && renderKey === lastBattleRenderKey) return;
    const prevLogLen = battleHud.__logLen || 0;
    lastBattleRenderKey = renderKey;
    battleHud.__logLen = logLen;

    const fa = b.fighters[0];
    const fb = b.fighters[1];
    const logs = (b.log || []).slice(-4).map((e) => `<div>${escapeHtml(e.summary)}</div>`).join("");
    const prevInp = battleHud.querySelector("#bh-input");
    const prevInput = prevInp ? prevInp.value : "";
    const hadFocus = document.activeElement === prevInp;
    const showTip = !b.finished && (Number(b.turn_number) || 1) <= 2 && !battleMsg;

    const quickRow = !b.finished
      ? `<div class="bh-quick" role="group" aria-label="Quick moves">${QUICK_PHRASES.map((q, idx) =>
          `<button class="bh-q${q.cls ? " " + q.cls : ""}" type="button" data-qidx="${idx}" ${battleBusy ? "disabled" : ""}>${escapeHtml(q.label)}</button>`
        ).join("")}</div>`
      : "";

    const footer = b.finished
      ? `<div class="bh-win">
          <span><b>${escapeHtml(b.winner_name || "Draw")}</b> wins! &middot; Dmg: ${escapeHtml(fa.name)} ${fmt(fa.total_damage_dealt)} / ${escapeHtml(fb.name)} ${fmt(fb.total_damage_dealt)}${!fa.is_npc || !fb.is_npc ? " &middot; Winner reward: +50 XP, +25 coins" : ""}</span>
          <span style="display:flex;gap:6px">
            <button class="bh-btn pri" id="bh-rematch" type="button">Rematch</button>
            <button class="bh-btn" id="bh-new-match" type="button">New Match</button>
            <button class="bh-btn" id="bh-done" type="button">Close</button>
          </span>
        </div>`
      : `${showTip ? `<div class="bh-tip">Tip: Tap a quick move above or type anything — Light attacks are free &amp; restore Stamina!</div>` : ""}
        ${quickRow}
        <form class="bh-cmd" id="bh-form">
          <input id="bh-input" maxlength="200" autocomplete="off" placeholder='Or type anything for ${escapeHtml(turnName)} (e.g. "bonk", "big slash", "zap them")' value="${escapeHtml(prevInput)}" />
          <button class="bh-btn pri" id="bh-send" type="submit" ${battleBusy ? "disabled" : ""}>${aiOwned ? "Send to AI" : "Go!"}</button>
          <button class="bh-btn${autoPlayOn ? " auto-on" : ""}" id="bh-auto" type="button" ${battleBusy && !autoPlayOn ? "disabled" : ""}>${autoPlayOn ? "⏸ Pause" : "▶ Auto-Fight"}</button>
          <button class="bh-btn warn" id="bh-flee" type="button" ${battleBusy ? "disabled" : ""}>Forfeit</button>
        </form>
        <div class="bh-msg${battleMsgKind ? " " + battleMsgKind : ""}">${escapeHtml(battleMsg)}</div>`;

    battleHud.innerHTML = `
      <div class="bh-top">
        <span><b>${escapeHtml(b.venue_name || "Arena")}</b> &middot; Turn ${fmt(b.turn_number || 1)}${b.finished ? " &middot; Finished" : ` &middot; ${escapeHtml(turnName)}'s turn`}</span>
        <span class="bh-top-r">
          <button class="bh-link" id="bh-arena" type="button" title="Open Battle Arena to switch fights or pick new fighters">Arena</button>
          <button class="bh-x" id="bh-close" type="button" aria-label="Close battle">&times;</button>
        </span>
      </div>
      <div class="bh-fighters">
        ${renderFighterCard(fa, !b.finished && b.turn_unit_id === fa.unit_id, false)}
        <div class="bh-vs">VS</div>
        ${renderFighterCard(fb, !b.finished && b.turn_unit_id === fb.unit_id, true)}
      </div>
      <div class="bh-log">${logs || "<div>The duel begins!</div>"}</div>
      ${footer}`;

    if (logLen !== prevLogLen) {
      const logEl = battleHud.querySelector(".bh-log");
      if (logEl) logEl.scrollTop = logEl.scrollHeight;
    }
    if (hadFocus) {
      const inp = battleHud.querySelector("#bh-input");
      if (inp) { inp.focus(); try { inp.setSelectionRange(prevInput.length, prevInput.length); } catch {} }
    }

    battleHud.querySelector("#bh-close").addEventListener("click", closeBattleHud);
    battleHud.querySelector("#bh-arena").addEventListener("click", () => { if (typeof window.__wbOpenArena === "function") window.__wbOpenArena(); });
    battleHud.querySelector("#bh-done")?.addEventListener("click", closeBattleHud);
    battleHud.querySelector("#bh-new-match")?.addEventListener("click", () => { if (typeof window.__wbOpenArena === "function") window.__wbOpenArena(); });
    battleHud.querySelector("#bh-rematch")?.addEventListener("click", async () => {
      if (battleBusy) return;
      battleBusy = true; battleMsg = ""; battleMsgKind = ""; renderBattleHud();
      try {
        const res = await fetch(battlesUrl(), {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ fighter_a: fa.name, fighter_b: fb.name }),
        });
        if (!res.ok) throw new Error((await res.text()) || "Could not start rematch");
        const got = await res.json();
        openBattle(got.battle, true);
      } catch (e) {
        battleMsg = String(e.message || e);
        battleMsgKind = "";
      } finally {
        battleBusy = false; renderBattleHud();
      }
    });

    const runCmd = async (cmdText, clearInput) => {
      if (battleBusy || !curBattle || !cmdText.trim()) return;
      stopAutoPlay();
      battleBusy = true; battleMsg = ""; battleMsgKind = ""; renderBattleHud();
      try {
        if (aiOwned && active && talkToken()) {
          const r = await fetch(pcApi(`/${encodeURIComponent(active.id)}/talk`), {
            method: "POST",
            headers: { "Content-Type": "application/json", Authorization: `Bearer ${talkToken()}` },
            body: JSON.stringify({ text: cmdText.trim() }),
          });
          if (!r.ok) throw new Error(await r.text());
          battleMsg = `Sent "${cmdText.trim()}" to ${turnName}'s AI...`;
          battleMsgKind = "info";
          if (clearInput) { const inp = battleHud.querySelector("#bh-input"); if (inp) inp.value = ""; }
        } else {
          const turnIdx = curBattle.fighters[0].unit_id === curBattle.turn_unit_id ? 0 : 1;
          const opp = curBattle.fighters[1 - turnIdx];
          const res = await fetch(`${battlesUrl()}/${curBattle.id}/command`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({
              actor: turnName,
              command: cmdText.trim(),
              auto_opponent: !!opp.is_npc,
            }),
          });
          if (!res.ok) throw new Error((await res.text()) || "Move failed");
          const got = await res.json();
          if (got.battle) curBattle = got.battle;
          if (clearInput) { const inp = battleHud.querySelector("#bh-input"); if (inp) inp.value = ""; }
          if (curBattle.finished) { refreshActive(); renderHud(); }
        }
      } catch (e) {
        battleMsg = String(e.message || e).slice(0, 180);
        battleMsgKind = /recover|stamina|breath|energy|try light|try a combat/i.test(battleMsg) ? "hint" : "";
      } finally {
        battleBusy = false;
        renderBattleHud();
      }
    };

    battleHud.querySelectorAll("[data-qidx]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const q = QUICK_PHRASES[Number(btn.getAttribute("data-qidx"))];
        if (q) runCmd(q.phrase, false);
      });
    });
    battleHud.querySelector("#bh-form")?.addEventListener("submit", (e) => {
      e.preventDefault();
      const inp = battleHud.querySelector("#bh-input");
      if (inp) runCmd(inp.value, true);
    });
    battleHud.querySelector("#bh-flee")?.addEventListener("click", () => runCmd("flee", false));
    battleHud.querySelector("#bh-auto")?.addEventListener("click", toggleAutoPlay);
  }

  function closeArena() { battlePick.classList.remove("open"); }
  async function openArena() {
    battlePick.innerHTML = `<div class="bp-card" role="dialog" aria-label="Battle Arena">
      <div class="bp-head"><h2>${ICON_SWORDS} Battle Arena</h2><button class="bp-close" id="bp-x" aria-label="Close">&times;</button></div>
      <div style="font-size:0.82rem;color:#b8bdc9">Loading fighters...</div></div>`;
    battlePick.classList.add("open");
    battlePick.querySelector("#bp-x").addEventListener("click", closeArena);
    try {
      const res = await fetch(battlesUrl());
      if (!res.ok) throw new Error((await res.text()) || "Could not load arena");
      const data = await res.json();
      const fighters = data.fighters || [];
      const activeBattles = (data.battles || []).filter((b) => !b.finished);
      if (fighters.length < 2) {
        battlePick.innerHTML = `<div class="bp-card" role="dialog" aria-label="Battle Arena">
          <div class="bp-head"><h2>${ICON_SWORDS} Battle Arena</h2><button class="bp-close" id="bp-x" aria-label="Close">&times;</button></div>
          <div style="font-size:0.84rem;color:#c7cbd6">Need at least two characters in the world to start a battle.</div></div>`;
        battlePick.querySelector("#bp-x").addEventListener("click", closeArena);
        return;
      }
      const ready = fighters.filter((f) => !f.in_battle);
      const pool = ready.length >= 2 ? ready : fighters;
      const myName = activeSheet ? activeSheet.name.toLowerCase() : "";
      const defA = (myName && pool.find((f) => f.name.toLowerCase() === myName)?.name) || pool[0].name;
      const defB = (pool.find((f) => f.name !== defA)?.name) || fighters.find((f) => f.name !== defA)?.name || fighters[1].name;
      const canQuick = ready.some((f) => f.name === defA) && ready.some((f) => f.name === defB) && defA !== defB;

      const tagOf = (f) => {
        if (myName && f.name.toLowerCase() === myName) return "You";
        if (f.in_battle) return "In battle";
        return f.is_npc ? "Resident" : "Player";
      };
      const opts = (sel) => fighters.map((f) => {
        const w = f.weapon_name && f.weapon_name !== "Unarmed" ? ` — ${f.weapon_name}` : "";
        return `<option value="${escapeHtml(f.name)}"${f.name === sel ? " selected" : ""}>${escapeHtml(f.name)} [${tagOf(f)}]${escapeHtml(w)}</option>`;
      }).join("");
      const activeHtml = activeBattles.length
        ? `<div class="bp-active"><label>Active battles</label>${activeBattles.map((b) => `
            <div class="bp-row"><span>${escapeHtml(b.fighters[0].name)} vs ${escapeHtml(b.fighters[1].name)} <span style="color:#9ea4b2">(${escapeHtml(b.venue_name)})</span></span>
              <button class="at-btn-sec" data-watch-battle="${b.id}" type="button" style="padding:4px 9px;font-size:0.74rem">Watch / Join</button></div>`).join("")}</div>`
        : "";
      const quickHtml = canQuick
        ? `<button class="bp-quick" id="bp-quick" type="button"><span>⚡ Quick Fight!</span><small>${escapeHtml(defA)} vs ${escapeHtml(defB)} — starts instantly</small></button>
           <div class="bp-div">or pick custom fighters</div>`
        : "";

      battlePick.innerHTML = `<div class="bp-card" role="dialog" aria-label="Battle Arena">
        <div class="bp-head"><h2>${ICON_SWORDS} Battle Arena</h2><button class="bp-close" id="bp-x" aria-label="Close">&times;</button></div>
        ${quickHtml}
        <div><label for="bp-a">Character A (goes first)</label><select id="bp-a">${opts(defA)}</select></div>
        <div class="bp-vs-row"><span class="bp-vs">VS</span><button class="bp-swap" id="bp-swap" type="button" title="Swap Character A and B">Swap A ⇄ B</button></div>
        <div><label for="bp-b">Character B</label><select id="bp-b">${opts(defB)}</select></div>
        <div style="font-size:0.74rem;color:#9ea4b2;text-align:center">Each weapon hides 4 secret moves — tap quick buttons or type naturally during the fight!</div>
        <div class="bp-err" id="bp-err"></div>
        <div class="at-btn-row"><button class="at-btn-sec" id="bp-cancel" type="button">Cancel</button><button class="at-btn" id="bp-start" type="button">Start Battle!</button></div>
        ${activeHtml}
      </div>`;

      const launchFight = async (a, b, btnEl) => {
        const errEl = battlePick.querySelector("#bp-err");
        if (a === b) { errEl.textContent = "Pick two different characters!"; return; }
        const oldLabel = btnEl.innerHTML;
        btnEl.disabled = true;
        btnEl.textContent = "Starting...";
        errEl.textContent = "";
        try {
          const r = await fetch(battlesUrl(), {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ fighter_a: a, fighter_b: b }),
          });
          if (!r.ok) throw new Error((await r.text()) || "Could not start battle");
          const got = await r.json();
          closeArena();
          openBattle(got.battle, true);
        } catch (e) {
          errEl.textContent = String(e.message || e);
          btnEl.disabled = false;
          btnEl.innerHTML = oldLabel;
        }
      };

      battlePick.querySelector("#bp-x").addEventListener("click", closeArena);
      battlePick.querySelector("#bp-cancel").addEventListener("click", closeArena);
      battlePick.querySelector("#bp-swap").addEventListener("click", () => {
        const sa = battlePick.querySelector("#bp-a");
        const sb = battlePick.querySelector("#bp-b");
        const tmp = sa.value; sa.value = sb.value; sb.value = tmp;
      });
      battlePick.querySelector("#bp-quick")?.addEventListener("click", (ev) => {
        launchFight(defA, defB, ev.currentTarget);
      });
      battlePick.querySelectorAll("[data-watch-battle]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const bid = Number(btn.getAttribute("data-watch-battle"));
          const found = activeBattles.find((b) => b.id === bid);
          if (found) { closeArena(); openBattle(found, true); }
        });
      });
      battlePick.querySelector("#bp-start").addEventListener("click", (ev) => {
        launchFight(battlePick.querySelector("#bp-a").value, battlePick.querySelector("#bp-b").value, ev.currentTarget);
      });
    } catch (e) {
      battlePick.querySelector(".bp-card").innerHTML += `<div class="bp-err">${escapeHtml(String(e.message || e))}</div>`;
    }
  }
  battleFab.addEventListener("click", openArena);
  battlePick.addEventListener("click", (e) => { if (e.target === battlePick) closeArena(); });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && battlePick.classList.contains("open")) { e.stopPropagation(); closeArena(); }
  }, true);
  window.__wbOpenArena = openArena;

  // The pop-up under the bar: this character has no AI, and here's how to connect one.
  function placeConnectPop() {
    const chip = hud.querySelector("#hud-status");
    if (!chip) return;
    const r = chip.getBoundingClientRect();
    const w = hudPop.offsetWidth || 480;
    const leftPx = Math.max(12, Math.min(window.innerWidth - w - 12, r.left + r.width / 2 - w / 2));
    hudPop.style.left = `${leftPx}px`;
    hudPop.style.transform = "none";
    hudPop.style.setProperty("--arrow", `${r.left + r.width / 2 - leftPx}px`);
  }
  function openConnectPop() {
    if (!active || !activeSheet || hudMin) return;
    const c = activeSheet;
    let token = null;
    try { token = localStorage.getItem(tokenKey(c.id)); } catch {}
    hudPop.innerHTML = `
      <h3><span class="dot"></span>${escapeHtml(c.name)} isn't connected to an AI</h3>
      <div class="pc-note">Until an AI is connected, ${escapeHtml(c.name)} stands still: they won't walk or talk.</div>
      ${token ? connectHtml(token, c) : `<div class="pc-note">The token that lets an AI play ${escapeHtml(c.name)} was saved in the browser that created them, so it isn't here. Open the game in that browser to connect one, or go back to the main screen and create a new character here.</div>`}
      <div class="at-btn-row"><button class="at-btn-sec" id="pop-close">Got it</button></div>`;
    hudPop.classList.add("open");
    wireCopy(hudPop);
    hudPop.querySelector("#pop-close").addEventListener("click", closeConnectPop);
    placeConnectPop();
  }
  function closeConnectPop() { hudPop.classList.remove("open"); }
  window.addEventListener("resize", () => { if (hudPop.classList.contains("open")) placeConnectPop(); });

  function toast(text) {
    const t = document.createElement("div");
    t.className = "pc-toast";
    t.textContent = text;
    document.body.appendChild(t);
    setTimeout(() => t.remove(), 4400);
  }

  // The picture in the bar is a snapshot saved with the character: taken the first time it's
  // needed, then the same until you retake it (click it). Its address carries when it was taken,
  // so a retake shows at once and nothing else ever changes it.
  const portraitUrl = (c) => STANDALONE ? ((c && c.portrait_url) || "data:,") :
    `${apiBase}/api/worlds/${encodeURIComponent(active.world)}/my-characters/${encodeURIComponent(active.id)}/portrait.png?v=${encodeURIComponent((c && c.portrait_at) || "first")}`;
  let portraitBroken = "";
  let snapping = false;

  async function retakeSnapshot() {
    if (!active || snapping) return;
    snapping = true;
    const face = hud.querySelector(".face");
    face?.classList.add("snapping");
    try {
      const res = await fetch(`${apiBase}/api/worlds/${encodeURIComponent(active.world)}/my-characters/${encodeURIComponent(active.id)}/portrait.png`, { method: "POST" });
      if (!res.ok) throw new Error((await res.text()) || "Couldn't take the snapshot");
      const { portrait_at } = await res.json();
      if (activeSheet) activeSheet.portrait_at = portrait_at;
      portraitBroken = "";
      hud.__key = "";
      renderHud();
      const fresh = hud.querySelector(".face");
      fresh?.classList.add("flash");
      setTimeout(() => fresh?.classList.remove("flash"), 500);
    } catch (e) {
      toast(String(e.message || e));
    } finally {
      snapping = false;
      hud.querySelector(".face")?.classList.remove("snapping");
    }
  }

  async function refreshActive() {
    const asked = active;
    if (!asked) return;
    try {
      const res = await fetch(sheetUrl(asked));
      if (active !== asked) return;
      if (res.status === 404) { setActive(null); return; }
      if (!res.ok) return;
      const c = (await res.json()).character;
      const nowDone = new Set((c.quests || []).filter((q) => q.done).map((q) => q.id));
      if (questsSeen) {
        for (const q of c.quests || []) {
          if (q.done && !questsSeen.has(q.id)) {
            const r = q.reward || {};
            const bits = [r.xp ? `+${r.xp} XP` : "", r.coins ? `+${r.coins} coins` : "", r.gems ? `+${r.gems} gems` : ""].filter(Boolean).join(", ");
            toast(`Quest complete: ${q.title}${bits ? ` (${bits})` : ""}`);
          }
        }
        if (activeSheet && c.level > activeSheet.level) toast(`Level up! ${c.name} is now level ${c.level}`);
      }
      questsSeen = nowDone;
      const changed = JSON.stringify(c) !== JSON.stringify(activeSheet);
      activeSheet = c;
      if (!watching) menuAsked(c.id, c.menu_asked);
      if (!changed) return;
      paintMenu();
      renderHud();
      if (!c.ai_online && !watching && !popShownFor.has(c.id) && !startEl.classList.contains("open")) {
        popShownFor.add(c.id);
        openConnectPop();
      }
      if (notebook.classList.contains("open")) renderNotebook();
    } catch {}
  }
  setInterval(() => { if (active && document.visibilityState !== "hidden") refreshActive(); }, 5000);

  // ── The notebook ──
  function openNotebook(tab) {
    if (!active || watching) { exitToStart(); return; }
    if (tab) notebookTab = tab;
    notebook.classList.add("open");
    renderNotebook();
    refreshActive();
  }
  function closeNotebook() { notebook.classList.remove("open"); }
  notebook.addEventListener("click", (e) => {
    if (e.target === notebook) { closeNotebook(); return; }
    const b = e.target.closest && e.target.closest("[data-track]");
    if (b) trackQuest(b.getAttribute("data-track") || null);
    const d = e.target.closest && e.target.closest("[data-drink]");
    if (d) doDrink(d, (text) => toast(text));
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && notebook.classList.contains("open")) closeNotebook();
  }, true);

  const line = (k, v) => `<div class="line"><span class="k">${escapeHtml(k)}</span><span class="v">${v}</span></div>`;

  const GEAR_LABELS = { weapon: "Weapon", tool: "Tool", armor: "Armour", offhand: "Off hand", utility: "Utility", consumable: "Food" };
  const PACK_SLOTS = 20; // 5 x 4, grows a row at a time when more is carried

  function invSlot(it, label) {
    if (!it || !it.name) {
      return `<div class="slot empty">${label ? `<span class="lbl">${escapeHtml(label)}</span>` : ""}</div>`;
    }
    const rarity = ["common", "uncommon", "epic", "legendary"].includes(it.rarity) ? it.rarity : "";
    const qty = Number(it.qty) > 1 ? `<span class="qty">${fmt(it.qty)}</span>` : "";
    const icon = /^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(it.icon || "")
      ? `<img src="${it.icon}" alt="">`
      : `<span class="ph">${escapeHtml(String(it.name).charAt(0).toUpperCase())}</span>`;
    const tipBits = [`<b>${escapeHtml(it.name)}</b>`];
    if (it.rarity_label) tipBits.push(`<span class="rar ${rarity || "common"}">${escapeHtml(it.rarity_label)}</span>`);
    if (Number(it.qty) > 1) tipBits.push(`<span class="tq">x${fmt(it.qty)}</span>`);
    const desc = it.description ? `<span class="td">${escapeHtml(String(it.description).slice(0, 140))}</span>` : "";
    return `<div class="slot full ${rarity}" tabindex="0" aria-label="${escapeHtml(it.name)}">
      ${icon}${qty}${label ? `<span class="lbl">${escapeHtml(label)}</span>` : ""}
      <span class="tip">${tipBits.join(" ")}${desc}</span></div>`;
  }

  function inventoryPage(c) {
    const inv = c.inventory;
    let out = `<div class="purse"><span>${ICON_COIN(18)} <b>${fmt(c.gold)}</b> coins</span><span>${ICON_GEM(18)} <b>${fmt(c.gems)}</b> gems</span></div>`;
    if (!inv) {
      out += `<div class="sec">Pack</div><div class="slots pack">${Array.from({ length: PACK_SLOTS }, () => invSlot(null)).join("")}</div>`;
      return out + `<div class="muted">${escapeHtml(c.name)} isn't in the world right now, so there's nothing to look through.</div>`;
    }
    const gear = inv.gear || Object.entries(inv.equipped || {}).map(([slot, name]) => (name ? { slot, name } : { slot }));
    const all = inv.pack || [];
    const inHand = all.find((it) => it.held);
    const heldInGear = gear.some((g) => g && g.from_held);
    const hand = inHand && !heldInGear ? { ...inHand, held: false } : null;
    out += `<div class="sec">Worn and held</div><div class="slots gear">${invSlot(hand, "Hand")}${gear.map((g) => invSlot(g, GEAR_LABELS[g.slot] || g.slot)).join("")}</div>`;
    const pack = all.filter((it) => it !== inHand);
    const n = Math.max(PACK_SLOTS, Math.ceil(pack.length / 5) * 5);
    const cells = [];
    for (let i = 0; i < n; i++) cells.push(invSlot(pack[i]));
    out += `<div class="sec">Pack <span class="muted">${fmt(pack.length)} / ${fmt(n)}</span></div><div class="slots pack">${cells.join("")}</div>`;
    out += ownDrinks(c).replace("In the inventory:", "Drinks:");
    if (!pack.length) out += `<div class="muted">Nothing carried yet. Wood, stone and things you're given land here.</div>`;
    return out;
  }

  function statsPage(c) {
    const left = Math.max(0, (c.level_needs || 100) - (c.level_progress || 0));
    let out = `<div class="sec">${escapeHtml(c.name)}</div>
      ${line("Race", escapeHtml(c.race))}
      ${line("Level", fmt(c.level))}
      ${line("Experience", `${fmt(c.experience)} <span class="muted">(${fmt(left)} to level ${fmt(c.level + 1)})</span>`)}`;
    out += `<div class="sec">Attributes</div>`;
    for (const [k, v] of Object.entries(c.attributes || {})) {
      const n = Math.max(0, Math.min(20, Number(v) || 0));
      const pips = Array.from({ length: 20 }, (_, i) => `<i class="${i < n ? "f" : ""}"></i>`).join("");
      out += line(k, `<span class="pips">${pips}</span> ${escapeHtml(v)}`);
    }
    const st = c.stats;
    out += `<div class="sec">In the world</div>`;
    if (c.bar && c.bar.drinks) out += line("Drinking", `${escapeHtml(c.bar.state)} <span class="muted">(${fmt(c.bar.drinks)} drink${c.bar.drinks === 1 ? "" : "s"})</span>`);
    if (st) {
      out += line("Health", `${fmt(st.hp)} / ${fmt(st.max_hp)}`) + line("Attack", escapeHtml(st.attack)) +
        line("Defence", `${escapeHtml(st.defence_pct)}%`) + line("Speed", escapeHtml(st.speed)) +
        line("Fights won", fmt(st.kills)) + line("Age", fmt(st.age)) + line("Traits", escapeHtml(st.traits || "none"));
    } else {
      out += `<div class="muted">Not in the world right now.</div>`;
    }
    if (c.bio) out += `<div class="sec">About</div><div>${escapeHtml(c.bio)}</div>`;
    return out;
  }

  function questsPage(c) {
    const qs = c.quests || [];
    if (!qs.length) return `<div class="muted" style="margin-top:6px">No quests.</div>`;
    const open = qs.filter((q) => !q.done), done = qs.filter((q) => q.done);
    const one = (q) => {
      const r = q.reward || {};
      const pct = Math.round((100 * (q.have || 0)) / Math.max(1, q.need || 1));
      const reward = [
        r.xp ? `+${fmt(r.xp)} XP` : "",
        r.coins ? `${ICON_COIN(15)} ${fmt(r.coins)}` : "",
        r.gems ? `${ICON_GEM(15)} ${fmt(r.gems)}` : "",
      ].filter(Boolean).join(" &nbsp; ");
      const on = !q.done && c.active_quest === q.id;
      const follow = q.done ? "" : on
        ? `<button class="follow on" data-track="" title="Stop following this quest">${ICON_PIN(13)} Following</button>`
        : `<button class="follow" data-track="${escapeHtml(q.id)}" title="Follow this quest in the world">Follow</button>`;
      return `<div class="quest ${q.done ? "done" : ""}${on ? " following" : ""}">
        <span class="box">${q.done ? "✓" : ""}</span>
        <div class="qmain"><div class="t">${escapeHtml(q.title)}</div><div class="d">${escapeHtml(q.detail)}</div>
          <div class="r">${q.done ? "Done" : `<span class="qbar"><i style="width:${pct}%"></i></span> ${fmt(q.have)} / ${fmt(q.need)}`}<span>${reward}</span></div></div>
        ${follow}
      </div>`;
    };
    let out = `<div class="sec">To do (${open.length})</div>`;
    out += open.length ? open.map(one).join("") : `<div class="muted">Every quest is done. More are on the way.</div>`;
    if (done.length) out += `<div class="sec">Done (${done.length})</div>` + done.map(one).join("");
    if (open.length && !c.active_quest) out = `<div class="muted" style="margin-top:6px">Pick a quest to follow and it's marked in the world.</div>` + out;
    if (!c.ai_connected) out += `<div class="muted" style="margin-top:10px">Your character only moves when an AI is connected to it: use the "Not connected" button on the bar to connect one.</div>`;
    return out;
  }

  function mapPage() {
    const world = window.__wbCurrentServerId || getCurrentServerId() || "";
    const base = location.pathname.includes("/worldbox-rs/") ? "/worldbox-rs/" : "/";
    const src = `${base}map.html?embed=1&world=${encodeURIComponent(world)}${SAFE_API_PARAM ? `&api=${encodeURIComponent(SAFE_API_PARAM)}` : STANDALONE ? "&standalone" : ""}`;
    return `<iframe title="Map" src="${escapeHtml(src)}"></iframe>`;
  }
  const NB_PAGES = { inventory: ["Inventory", inventoryPage], stats: ["Stats", statsPage], quests: ["Quests", questsPage], map: ["Map", mapPage] };
  window.__wbCloseNotebook = () => closeNotebook();

  // The notebook's cover, rings and tabs are built once; after that only the page is redrawn,
  // and only when what's on it changes, so a click on a tab is never lost to a refresh.
  function buildNotebook() {
    notebook.innerHTML = `
      <div class="book">
        <div class="rings">${"<i></i>".repeat(12)}</div>
        <div class="paper">
          <div class="head"><h2></h2><button class="close" aria-label="Close notebook">&times;</button></div>
          <div class="body"></div>
        </div>
        <div class="tabs">
          ${Object.entries(NB_PAGES).map(([k, [t]]) => `<button class="tab" data-tab="${k}">${t}</button>`).join("")}
        </div>
      </div>`;
    notebook.querySelector(".close").addEventListener("click", closeNotebook);
    notebook.querySelectorAll(".tab").forEach((b) => b.addEventListener("click", () => {
      notebookTab = b.getAttribute("data-tab");
      renderNotebook();
      notebook.querySelector(".body").scrollTop = 0;
    }));
  }

  function renderNotebook() {
    if (!notebook.querySelector(".book")) buildNotebook();
    const c = activeSheet;
    const [title, page] = NB_PAGES[notebookTab] || NB_PAGES.inventory;
    notebook.querySelector("h2").textContent = title;
    notebook.querySelectorAll(".tab").forEach((b) => b.classList.toggle("on", b.getAttribute("data-tab") === notebookTab));
    const html = c || notebookTab === "map" ? page(c) : `<div class="muted">Opening ${escapeHtml(active ? active.name : "")}'s notebook...</div>`;
    const body = notebook.querySelector(".body");
    body.classList.toggle("map", notebookTab === "map");
    notebook.querySelector(".book").classList.toggle("wide", notebookTab === "map");
    // The coin drawings carry fresh gradient ids each time; leave them out of the "did anything
    // change?" test, or the page would redraw on every refresh and hover labels would flicker.
    const same = html.replace(/\bc\d+([rf])\b/g, "c$1");
    if (body.__html !== same) {
      body.innerHTML = html;
      body.__html = same;
    }
  }

  // ── The start screen: a page of its own, in front of the game, to make or load a character ──
  const startEl = document.createElement("div");
  startEl.id = "pc-start";
  document.body.appendChild(startEl);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    startEl.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    startEl.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  let startRace = "Human";

  // The town behind the start screen: its map picture, dimmed and blurred.
  function townOf(id) {
    const join = id.lastIndexOf("__");
    if (join <= 0) return id;
    return localStorage.getItem(`wb_way_home:${id}`) || id.slice(0, join);
  }
  function startShell(inner) {
    const world = getCurrentServerId() || "";
    const town = townOf(world);
    const bgUrl = STANDALONE
      ? ((window.__wbLocalMaps || {})[town] || "")
      : `${apiBase}/api/worlds/${encodeURIComponent(town)}/map.png`;
    startEl.innerHTML = `
      <div class="bg"></div>
      <div class="shade"></div>
      <div class="wrap">
        <div class="logo"><h1>WorldBox</h1><div>A small town in the Northern California redwoods</div></div>
        <div class="panel">${inner}</div>
        ${world ? `<div class="world">World: ${escapeHtml(world)}</div>` : ""}
      </div>`;
    const bgEl = startEl.querySelector(".bg");
    if (bgEl && bgUrl && /^(https?:|data:image\/png;base64,)/.test(bgUrl)) {
      bgEl.style.backgroundImage = `url(${JSON.stringify(bgUrl)})`;
    }
    startEl.classList.add("open");
  }

  function exitToStart() {
    closeNotebook();
    closeConnectPop();
    closePc();
    try { closeTalk(); } catch {}
    showStartMenu();
    renderQuestCard();
  }
  async function enterGame(watch) {
    watching = !!watch;
    startEl.classList.remove("open");
    // Watching: the chat is up. Playing: it's opened and closed from the bar.
    sendChat(watching || !active ? true : chatOpen);
    renderHud();
    canvas()?.focus?.();
    if (watching || !active) return;
    await refreshActive();
    if (activeSheet && !activeSheet.ai_online && !popShownFor.has(activeSheet.id)) {
      popShownFor.add(activeSheet.id);
      openConnectPop();
    }
  }
  const canvas = () => document.getElementById("bevy-canvas");

  const isDesktopApp = () => Boolean(window.__wbIsDesktop || window.__TAURI_INTERNALS__);
  const invokeDesktop = (cmd, args) => {
    const fn = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    return typeof fn === "function" ? fn(cmd, args || {}) : Promise.resolve(null);
  };
  if (isDesktopApp()) {
    window.addEventListener("keydown", (e) => {
      if (e.repeat) return;
      const t = e.target;
      const isEditable = Boolean(
        t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable)
      );
      const isF11 = e.key === "F11" && !e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey;
      const isAltEnter = e.key === "Enter" && e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey && !isEditable;
      if (isF11 || isAltEnter) {
        e.preventDefault();
        e.stopPropagation();
        invokeDesktop("toggle_fullscreen").catch(() => {});
      }
    }, true);
  }

  function showStartMenu() {
    const cont = active
      ? `<button class="big primary" id="st-continue"><span class="ic" style="background:${RACE_COLOR[activeSheet?.race] || "#e8c27a"}">${escapeHtml(active.name.charAt(0).toUpperCase())}</span>
           <span><b>Continue as ${escapeHtml(active.name)}</b><span class="s">${activeSheet ? `Level ${fmt(activeSheet.level)} ${escapeHtml(activeSheet.race)} · ${fmt(activeSheet.gold)} coins · ${fmt(activeSheet.gems)} gems` : "Pick up where you left off"}</span></span></button>`
      : "";
    const desktopBtns = isDesktopApp()
      ? `<button class="watch" id="st-fullscreen">Fullscreen (F11)</button><button class="watch" id="st-quit">Quit to desktop</button>`
      : "";
    startShell(`
      ${cont}
      <button class="big" id="st-new"><span class="ic">+</span><span><b>Create a character</b><span class="s">Name them, pick a race and give them a story.</span></span></button>
      <button class="big" id="st-load"><span class="ic">&#8635;</span><span><b>Load a character</b><span class="s">Play as someone you made before.</span></span></button>
      <div class="row" style="justify-content:center;gap:18px;flex-wrap:wrap"><button class="watch" id="st-watch">Just watch the town</button>${desktopBtns}</div>`);
    startEl.querySelector("#st-continue")?.addEventListener("click", () => enterGame());
    startEl.querySelector("#st-new").addEventListener("click", showStartCreate);
    startEl.querySelector("#st-load").addEventListener("click", showStartLoad);
    startEl.querySelector("#st-watch").addEventListener("click", () => enterGame(true));
    startEl.querySelector("#st-fullscreen")?.addEventListener("click", () => invokeDesktop("toggle_fullscreen").catch(() => {}));
    startEl.querySelector("#st-quit")?.addEventListener("click", () => invokeDesktop("quit_app").catch(() => {}));
  }

  // Characters live in the town, wherever round it you happen to be.
  const townPcApi = () => `${apiBase}/api/worlds/${encodeURIComponent(townOf(getCurrentServerId()))}/my-characters`;

  function showStartCreate() {
    const races = ["Human", "Elf", "Dwarf", "Orc"].map((r) => `
      <button class="race ${r === startRace ? "on" : ""}" data-race="${r}"><i style="background:${RACE_COLOR[r]}"></i>${r}</button>`).join("");
    startShell(`
      <h2>Create a character</h2>
      <div><label class="pc-label" for="st-name">Name</label><input id="st-name" class="pc-input" maxlength="32" placeholder="e.g. Juniper Hale" autocomplete="off"></div>
      <div><span class="pc-label">Race</span><div class="races">${races}</div></div>
      <div><label class="pc-label" for="st-bio">Bio (optional)</label><textarea id="st-bio" class="pc-text" maxlength="240" placeholder="Who they are, where they're from"></textarea></div>
      <div><label class="pc-label" for="st-pers">Personality (optional)</label><textarea id="st-pers" class="pc-text" maxlength="240" placeholder="How they talk and act"></textarea></div>
      <div class="pc-err" id="st-err"></div>
      <div class="foot"><button class="at-btn-sec" id="st-back">Back</button><button class="at-btn" id="st-create">Create and play</button></div>`);
    const nameEl = startEl.querySelector("#st-name");
    nameEl.focus();
    startEl.querySelectorAll("[data-race]").forEach((b) => b.addEventListener("click", () => {
      startRace = b.getAttribute("data-race");
      startEl.querySelectorAll("[data-race]").forEach((x) => x.classList.toggle("on", x === b));
    }));
    startEl.querySelector("#st-back").addEventListener("click", showStartMenu);
    const go = async () => {
      const err = startEl.querySelector("#st-err");
      const btn = startEl.querySelector("#st-create");
      const name = nameEl.value.trim();
      if (!name) { err.textContent = "Give your character a name."; return; }
      if (!getCurrentServerId()) { err.textContent = "The world is still loading. Try again in a moment."; return; }
      btn.disabled = true; btn.textContent = "Creating...";
      try {
        const res = await fetch(townPcApi(), {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            name,
            race: startRace,
            bio: startEl.querySelector("#st-bio").value.trim(),
            personality: startEl.querySelector("#st-pers").value.trim(),
          }),
        });
        if (!res.ok) throw new Error((await res.text()) || `Error ${res.status}`);
        const data = await res.json();
        try { localStorage.setItem(tokenKey(data.character.id), data.token); } catch {}
        setActive(data.character, townOf(getCurrentServerId()));
        enterGame();
      } catch (e) {
        err.textContent = String(e.message || e);
        btn.disabled = false; btn.textContent = "Create and play";
      }
    };
    startEl.querySelector("#st-create").addEventListener("click", go);
    nameEl.addEventListener("keydown", (e) => { if (e.key === "Enter") go(); });
  }

  async function showStartLoad() {
    startShell(`<h2>Load a character</h2><div class="pc-note">Loading...</div>`);
    let list = [];
    try {
      const res = await fetch(townPcApi());
      if (res.ok) list = (await res.json()).characters || [];
    } catch {}
    const yours = (id) => { try { return !!localStorage.getItem(tokenKey(id)); } catch { return false; } };
    list.sort((a, b) => Number(yours(b.id)) - Number(yours(a.id)));
    const rows = list.map((c) => `
      <div class="pc-play-row ${yours(c.id) ? "yours" : ""}">
        <span class="face" style="width:34px;height:34px;border-radius:8px;display:grid;place-items:center;font-weight:800;color:#1b1c1f;background:${RACE_COLOR[c.race] || "#c2c6ce"}">${escapeHtml(c.name.charAt(0).toUpperCase())}</span>
        <span class="grow"><div class="nm">${escapeHtml(c.name)}${yours(c.id) ? `<span class="pc-tag">Yours</span>` : ""}</div>
          <div class="sub">${escapeHtml(c.race)} · Level ${fmt(c.level)} · ${fmt(c.gold)} coins · ${fmt(c.gems)} gems</div></span>
        <button class="at-btn" data-play="${escapeHtml(c.id)}">Play</button>
      </div>`).join("");
    startShell(`
      <h2>Load a character</h2>
      ${rows ? `<div class="list">${rows}</div>` : `<div class="pc-note">No characters in this world yet. Create one to get started.</div>`}
      <div class="foot"><button class="at-btn-sec" id="st-back">Back</button><button class="at-btn" id="st-make">Create a character</button></div>`);
    startEl.querySelector("#st-back").addEventListener("click", showStartMenu);
    startEl.querySelector("#st-make").addEventListener("click", showStartCreate);
    startEl.querySelectorAll("[data-play]").forEach((b) => b.addEventListener("click", () => {
      const c = list.find((x) => x.id === b.getAttribute("data-play"));
      if (!c) return;
      setActive(c, townOf(getCurrentServerId()));
      enterGame();
      toast(`Playing as ${c.name}`);
    }));
  }

  // On a game run on your own computer there is always someone ready to play: whoever you last
  // played, else one already in the town, else Rowan, made the first time.
  async function readyCharacter() {
    if (!/^http:\/\/(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$/.test(apiBase)) return;
    const town = townOf(getCurrentServerId());
    const res = await fetch(townPcApi());
    if (!res.ok) return;
    const list = (await res.json()).characters || [];
    if (active && active.world === town && list.some((c) => c.id === active.id)) return;
    const mine = (c) => { try { return !!localStorage.getItem(tokenKey(c.id)); } catch { return false; } };
    let pick = list.find(mine) || list[0];
    if (!pick) {
      const made = await fetch(townPcApi(), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          name: "Rowan",
          race: "Human",
          bio: "New in town, good with their hands, and fond of long walks under the redwoods.",
          personality: "Friendly, curious and calm. Asks good questions.",
        }),
      });
      if (!made.ok) return;
      const data = await made.json();
      try { localStorage.setItem(tokenKey(data.character.id), data.token); } catch {}
      pick = data.character;
    }
    setActive(pick, town);
  }

  // Show the start screen as soon as we know which world we're in.
  if (!params.has("nochooser")) {
    const waitForWorld = setInterval(() => {
      const creator = document.getElementById("world-creator");
      const creating = creator && !creator.classList.contains("hidden");
      if (creating || !getCurrentServerId()) return;
      clearInterval(waitForWorld);
      const patience = new Promise((done) => setTimeout(done, 8000));
      Promise.race([readyCharacter().catch(() => {}), patience]).then(() => {
        if (!startEl.classList.contains("open")) showStartMenu();
      });
    }, 200);
  }
  renderHud();
  refreshActive();

  try {
    const was = JSON.parse(localStorage.getItem("wb-talk-open") || "null");
    if (was && was.id) setTimeout(() => openTalk(was), 1500);
  } catch {}
})();
