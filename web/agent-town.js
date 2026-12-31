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
    /* The chat: one window that drops down in the top-left corner, with a tab for the World Chat
       and one for the talk with one's own character. */
    /* Redwood, like the bar and the clock, round a dark board that the talk's put up on. */
    #pc-talk {
      position: fixed; left: 12px; top: 12px; width: 400px; height: 420px; box-sizing: border-box; padding: 0 7px 7px;
      z-index: 55; display: none; flex-direction: column; color: #f6e7c8;
      border: 2px solid #2e140a; border-radius: 10px; background-color: #6e321d;
      background-image: repeating-linear-gradient(0deg, rgba(255,214,170,0.05) 0 2px, rgba(0,0,0,0) 2px 5px, rgba(30,10,4,0.10) 5px 6px, rgba(0,0,0,0) 6px 9px),
        linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 8px 24px rgba(0,0,0,0.55);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; overflow: hidden;
    }
    #pc-talk.on { display: flex; }
    #pc-talk.big { width: 640px; height: 78vh; }
    #pc-talk.shut { width: auto; height: auto !important; padding-bottom: 0; }
    /* The tabs stand up from the board, and the one that's up is the same dark wood. */
    #pc-talk .t-head { flex: none; display: flex; align-items: flex-end; gap: 4px; padding: 7px 0 0; }
    #pc-talk.shut .t-head { padding-bottom: 7px; align-items: center; }
    #pc-talk .t-tab { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 7px 13px; border: 2px solid #2e140a; border-bottom: 0; border-radius: 8px 8px 0 0;
      background: linear-gradient(180deg, #a3603a, #7a4123); box-shadow: inset 0 1px 0 rgba(255,215,170,0.3); color: #f0d9ae;
      font: 700 0.9rem Georgia, "Iowan Old Style", serif; text-shadow: 0 1px 0 #2e140a; cursor: pointer; white-space: nowrap; }
    #pc-talk .t-tab:hover { background: linear-gradient(180deg, #b56d43, #8a4b2b); color: #fff3d6; }
    #pc-talk:not(.shut) .t-tab.on { background: #2c150c; box-shadow: none; color: #ffd98a; }
    #pc-talk.shut .t-tab { border-bottom: 2px solid #2e140a; border-radius: 8px; }
    #pc-talk .t-tab .nm { overflow: hidden; text-overflow: ellipsis; max-width: 130px; }
    #pc-talk .t-tab .new { display: none; width: 9px; height: 9px; border-radius: 50%; background: #ffd94d; box-shadow: 0 0 0 1px #2e140a, 0 0 6px #ffd94d; }
    #pc-talk .t-tab.news .new { display: block; }
    #pc-talk .t-gap { flex: 1; }
    #pc-talk .t-btn { align-self: center; flex: none; display: grid; place-items: center; width: 28px; height: 28px; margin-bottom: 5px; border: 1px solid #2e140a; border-radius: 7px;
      background: linear-gradient(180deg, #a3603a, #7a4123); box-shadow: inset 0 1px 0 rgba(255,215,170,0.3), 0 2px 0 #2e140a; color: #fbecc8; cursor: pointer; }
    #pc-talk.shut .t-btn { margin-bottom: 0; }
    #pc-talk .t-btn:hover { background: linear-gradient(180deg, #b56d43, #8a4b2b); }
    #pc-talk :is(.t-tab, .t-btn, .at-btn, .at-btn-sec):focus-visible { outline: 2px solid #ffd98a; outline-offset: 1px; }
    #pc-talk.shut #c-size { display: none; }
    #pc-talk .t-pane { display: none; flex: 1; min-height: 0; flex-direction: column; border: 2px solid #2e140a; border-radius: 0 7px 7px 7px; background: #2c150c; box-shadow: inset 0 3px 10px rgba(0,0,0,0.45); overflow: hidden; }
    #pc-talk:not(.shut) .t-pane.on { display: flex; }
    #pc-talk :is(.c-list, .t-log, .t-note) { scrollbar-color: #8a4b2b #1f0e07; scrollbar-width: thin; }
    #pc-talk .c-list { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: 9px; display: flex; flex-direction: column; gap: 6px; }
    #pc-talk .c-card { flex: none; padding: 6px 9px 7px; border-left: 3px solid #a56b35; border-radius: 5px; background: #40210f; box-shadow: inset 0 1px 0 rgba(255,205,160,0.10); }
    #pc-talk .c-top { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; font: 700 0.84rem Georgia, "Iowan Old Style", serif; color: #cdae82; }
    #pc-talk .c-top i { font-weight: 400; }
    #pc-talk .c-top time { flex: none; font: italic 0.72rem Georgia, "Iowan Old Style", serif; }
    #pc-talk .c-text { margin-top: 2px; font-size: 0.86rem; line-height: 1.38; overflow-wrap: anywhere; color: #f6e7c8; }
    #pc-talk .t-status { flex: none; font: italic 0.78rem Georgia, "Iowan Old Style", serif; color: #e3c79a; display: flex; align-items: center; gap: 6px; white-space: nowrap; padding: 8px 12px 0; }
    #pc-talk .dot { width: 8px; height: 8px; border-radius: 50%; background: #97785a; }
    #pc-talk .dot.on { background: #c8f07a; box-shadow: 0 0 6px #c8f07a; }
    #pc-talk .dot.away { background: #ffb347; }
    #pc-talk .t-note { margin: 8px 10px 0; padding: 8px 11px 10px; border-radius: 7px; background: #4a2812; border: 1px solid #8a5a2b;
      font-size: 0.76rem; color: #f2d9a4; line-height: 1.45; max-height: 230px; overflow-y: auto; }
    #pc-talk .t-note .pc-note { color: #f2d9a4; margin-top: 6px; }
    #pc-talk .t-note .at-copy-box { font-size: 0.7rem; margin-top: 4px; background: #1f0e07; border-color: #5a2e19; color: #f6e7c8; }
    #pc-talk .t-note button { margin-top: 6px; }
    #pc-talk :is(.at-btn, .at-btn-sec) { border: 1px solid #2e140a; background: linear-gradient(180deg, #a3603a, #7a4123); box-shadow: inset 0 1px 0 rgba(255,215,170,0.3), 0 2px 0 #1c0b04;
      color: #fbecc8; font-family: Georgia, "Iowan Old Style", serif; font-weight: 700; }
    #pc-talk :is(.at-btn, .at-btn-sec):hover { background: linear-gradient(180deg, #b56d43, #8a4b2b); }
    #pc-talk .t-log { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: 12px; display: flex; flex-direction: column; gap: 8px; }
    /* What they say is on paper, like the notebook's; what you say is on forest green. */
    #pc-talk .msg { max-width: 82%; padding: 7px 11px; border: 1px solid #1c0b04; border-radius: 9px; font-size: 0.86rem; line-height: 1.4; white-space: pre-wrap; overflow-wrap: anywhere; }
    #pc-talk .msg.you { align-self: flex-end; background: #41602b; color: #f7f4dc; border-bottom-right-radius: 2px; }
    #pc-talk .msg.agent { align-self: flex-start; background: #f4ead2; color: #33241a; border-bottom-left-radius: 2px; }
    #pc-talk .meta { font: italic 0.7rem Georgia, "Iowan Old Style", serif; color: #cdae82; margin-top: -4px; }
    #pc-talk .meta.you { align-self: flex-end; }
    #pc-talk .meta.agent { align-self: flex-start; }
    #pc-talk .t-empty { color: #d9bd92; font-size: 0.8rem; text-align: center; margin: auto 10px; line-height: 1.5; }
    #pc-talk .t-foot { flex: none; display: flex; gap: 8px; padding: 9px 10px 11px; border-top: 2px solid #1c0b04; background: #3b1f12; align-items: flex-end; }
    #pc-talk textarea { flex: 1; min-width: 0; box-sizing: border-box; resize: none; height: 40px; max-height: 120px; background: #f4ead2; color: #33241a;
      border: 2px solid #2e140a; border-radius: 7px; padding: 8px 10px; font: inherit; font-size: 0.86rem; box-shadow: inset 0 1px 3px rgba(60,30,10,0.35); }
    #pc-talk textarea::placeholder { color: #7a5f45; opacity: 1; }
    #pc-talk textarea:focus { outline: none; border-color: #f2c94c; }
    #pc-talk textarea:disabled { background: #a8926f; }
    #pc-talk .t-send { flex: 0 0 auto; height: 40px; box-sizing: border-box; }
    #pc-talk .t-send:disabled { opacity: 0.55; cursor: default; }
    @media (max-width: 640px) {
      #pc-talk:not(.shut) { left: 8px; right: 8px; width: auto; height: 54dvh; }
      #pc-talk.big { height: 76dvh; }
      #pc-talk textarea { font-size: 16px; }
      #pc-talk .t-btn { width: 36px; height: 36px; }
    }
    /* The inspector: who's been clicked on, on a redwood board like the chat's, on the right. */
    #pc-look {
      position: fixed; right: 14px; top: 72px; width: 316px; box-sizing: border-box; padding: 0 7px 7px; z-index: 54; display: none; flex-direction: column; color: #f6e7c8;
      border: 2px solid #2e140a; border-radius: 10px; background-color: #6e321d;
      background-image: repeating-linear-gradient(0deg, rgba(255,214,170,0.05) 0 2px, rgba(0,0,0,0) 2px 5px, rgba(30,10,4,0.10) 5px 6px, rgba(0,0,0,0) 6px 9px),
        linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 8px 24px rgba(0,0,0,0.55);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #pc-look.on { display: flex; }
    #pc-look .l-head { flex: none; display: flex; align-items: center; gap: 8px; padding: 7px 2px 7px 5px; }
    #pc-look h2 { flex: 1; min-width: 0; margin: 0; font: 700 1.12rem/1.2 Georgia, "Iowan Old Style", serif; color: #fbecc8; text-shadow: 0 1px 0 #2e140a; overflow-wrap: anywhere; }
    #pc-look .l-x { flex: none; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border: 1px solid #2e140a; border-radius: 7px; cursor: pointer;
      background: linear-gradient(180deg, #a3603a, #7a4123); box-shadow: inset 0 1px 0 rgba(255,215,170,0.3), 0 2px 0 #2e140a; color: #fbecc8; }
    #pc-look .l-x:hover, #pc-look .l-btn:hover { background: linear-gradient(180deg, #b56d43, #8a4b2b); }
    #pc-look .l-body { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; scrollbar-color: #8a4b2b #1f0e07; scrollbar-width: thin; display: flex; flex-direction: column; gap: 10px;
      padding: 10px; border: 2px solid #2e140a; border-radius: 7px; background: #2c150c; box-shadow: inset 0 3px 10px rgba(0,0,0,0.45); }
    #pc-look .l-body > * { flex: none; }
    #pc-look .l-top { display: flex; gap: 11px; align-items: flex-start; }
    #pc-look .l-face { flex: none; width: 84px; height: 84px; box-sizing: border-box; border: 3px solid #a56b35; border-radius: 6px; background: #1f0e07; box-shadow: 0 0 0 2px #1c0b04; image-rendering: pixelated; object-fit: cover; }
    #pc-look .l-side { flex: 1; min-width: 0; }
    #pc-look .l-kind { font: italic 0.8rem Georgia, "Iowan Old Style", serif; color: #cdae82; }
    #pc-look .l-at { margin-top: 3px; font: 700 0.92rem/1.25 Georgia, "Iowan Old Style", serif; color: #ffd98a; overflow-wrap: anywhere; }
    #pc-look .l-do { font-size: 0.82rem; line-height: 1.35; color: #f6e7c8; }
    #pc-look .l-hp { display: flex; align-items: center; gap: 7px; font: 700 0.74rem Georgia, "Iowan Old Style", serif; color: #e3c79a; }
    #pc-look .l-hp .bar { flex: 1; height: 9px; background: #1f0e07; border: 1px solid #1c0b04; border-radius: 5px; overflow: hidden; }
    #pc-look .l-hp i { display: block; height: 100%; background: linear-gradient(180deg, #a9c66a, #4f7030); }
    #pc-look .l-hp i.low { background: linear-gradient(180deg, #e0805a, #9a3320); }
    #pc-look .l-about { font-size: 0.8rem; line-height: 1.42; color: #dcc6a0; }
    #pc-look .l-said { padding: 7px 10px 8px; border: 1px solid #1c0b04; border-radius: 9px; background: #f4ead2; color: #33241a; font-size: 0.83rem; line-height: 1.4; overflow-wrap: anywhere; }
    #pc-look .l-said b { display: block; font: italic 0.73rem Georgia, "Iowan Old Style", serif; color: #7a5f45; }
    #pc-look h3 { margin: 0 0 6px; padding-bottom: 4px; border-bottom: 1px solid #5a2e19; font: 700 0.86rem Georgia, "Iowan Old Style", serif; color: #e3c79a; }
    #pc-look .l-slots { display: grid; grid-template-columns: repeat(auto-fill, 46px); gap: 6px; }
    #pc-look .l-slot { position: relative; width: 46px; height: 46px; box-sizing: border-box; padding: 0; display: grid; place-items: center; cursor: pointer;
      border: 2px solid var(--edge, #8a5a2b); border-radius: 6px; background: #40210f; box-shadow: inset 0 2px 5px rgba(0,0,0,0.4); }
    #pc-look .l-slot:hover { background: #55301a; }
    #pc-look .l-slot.on { box-shadow: 0 0 0 2px #ffd98a; }
    #pc-look .l-slot img { width: 32px; height: 32px; image-rendering: pixelated; }
    #pc-look .l-slot .n { position: absolute; right: 2px; bottom: 0; font: 700 0.7rem Inter, sans-serif; color: #fff3d6; text-shadow: 0 0 3px #000, 0 1px 0 #000; }
    #pc-look .l-slot .in { position: absolute; left: -2px; top: -7px; padding: 1px 4px; border-radius: 4px; background: #f2c94c; color: #3a2a08; font: 700 0.6rem/1.2 Inter, sans-serif; }
    #pc-look .l-pick { margin-top: 8px; padding: 7px 9px 8px; border-left: 3px solid var(--edge, #a56b35); border-radius: 5px; background: #40210f; font-size: 0.8rem; line-height: 1.4; color: #ecd9b6; }
    #pc-look .l-pick b { display: block; font: 700 0.88rem Georgia, "Iowan Old Style", serif; color: #fbecc8; }
    #pc-look .l-btn { margin-top: 7px; padding: 5px 11px; border: 1px solid #2e140a; border-radius: 6px; cursor: pointer; color: #fbecc8; font: 700 0.8rem Georgia, "Iowan Old Style", serif;
      background: linear-gradient(180deg, #a3603a, #7a4123); box-shadow: inset 0 1px 0 rgba(255,215,170,0.3), 0 2px 0 #1c0b04; }
    #pc-look .l-out { align-self: flex-start; margin: 0 0 2px; }
    #pc-look .l-who { display: block; width: 100%; box-sizing: border-box; margin-bottom: 5px; padding: 6px 9px 7px; text-align: left; border: 0; border-left: 3px solid #a56b35; border-radius: 5px; background: #40210f; color: #ecd9b6; font: 0.78rem/1.35 Inter, sans-serif; cursor: pointer; }
    #pc-look .l-who:hover { background: #55301a; }
    #pc-look .l-who b { display: block; font: 700 0.86rem Georgia, "Iowan Old Style", serif; color: #fbecc8; }
    #pc-look .l-row { display: flex; justify-content: space-between; gap: 12px; padding: 3px 0; font-size: 0.8rem; line-height: 1.35; }
    #pc-look .l-row span:first-child { flex: none; color: #cdae82; }
    #pc-look .l-row span:last-child { text-align: right; }
    #pc-look button:focus-visible { outline: 2px solid #ffd98a; outline-offset: 1px; }
    @media (max-width: 640px) {
      #pc-look { left: 8px; right: 8px; width: auto; }
      #pc-look .l-x { width: 36px; height: 36px; }
      #pc-look .l-btn { padding: 8px 14px; }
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
    return `You control my character "${c.name}" in WorldBox (character_id ${c.id}). Using the WorldBox MCP tools: call wait_for_messages to hear me. For each message I send, call respond ONCE: it does the action (action_type + params), sends me your reply and then waits for my next message, all in one step, so you can answer fast. For combat, check battle_status / battle.your_secret_abilities (4 secret weapon abilities: light, heavy, tactical, ultimate — never dump the raw 4-ability list to me!): if I ask to fight someone use START_BATTLE (params.target), and when I ask for a move like "light attack", "big slash", or "big ultimate" use USE_ABILITY (params.ability), RECHARGE, or FLEE_BATTLE. If I ask for the bar's menu, use SHOW_MENU, which puts it up on my screen; if I ask you to go somewhere, use TRAVEL_TO (anywhere on the map; the travel tool lists it all), and SHOW_MAP if I ask to see the map; when I want you to speak to somebody, use TALK_TO (params.target_poi) and put what you say in params.message, or SAY to say it to the whole room, because your reply only comes to me and nobody in the game hears it; SIT sits you on any seat there is (params.seat, like sofa or bench) and STAND_UP gets you up; if I ask you to buy a drink, use BUY_DRINK (it goes in your inventory); if I ask you to drink one, use DRINK, or ORDER_DRINK if you aren't carrying any. The Gun Shop works the same way: SHOW_GUN_SHOP puts Harry's price board on my screen, BUY_GEAR buys a weapon or armour, EQUIP holds or wears it, UNEQUIP puts it away and SELL_GEAR sells it back to Harry. And the Car Dealership: SHOW_CARS puts Dave's price board on my screen, BUY_CAR buys one (it's kept there), DRIVE takes one of yours anywhere on the map (params.target_poi), PARK_CAR takes it back (or into the garage of your house, with params.house) and SELL_CAR sells it. At the General Store, SHOW_GROCERIES puts Gwen's price list on my screen, BUY_GROCERIES buys food (it goes in your inventory) and EAT eats some; it has cigarettes too, and SMOKE lights one you have (only if I ask). At The Muddy Paw, SHOW_PETS puts Kit's price board on my screen, BUY_PET buys a pet with gems (params.pet, and params.name if I say what to call it) and it follows you about; BRING_PET, SEND_PET_HOME, NAME_PET and PET_THE_PET are for the ones you have. You don't know anybody in town until you have met them: people_you_know says who you know, and everybody else is a stranger, so call them by what they look like. TALK_TO has a word with somebody (params.target_poi: a name, or what they do, or left out for whoever is nearest), and what you find out goes in your journal, which SHOW_JOURNAL opens on my screen; if I ask you to greet everybody in town, TALK_TO with params.target_poi "everybody" goes to the next one you haven't met. Other players' characters can be friends: ADD_FRIEND, ACCEPT_FRIEND, DECLINE_FRIEND and REMOVE_FRIEND (params.name), only when I say so, and SHOW_FRIENDS opens the friends page on my screen. SEE_NURSE goes to the nurse at Mercy Hospital, only when I ask (params.what: chat, check for a check-up, treat to be patched up or sobered up for a few coins, or rest); tell me exactly what the nurse says, sass and all. If I ask you to change your skin, look, outfit, hair or clothes, use CHANGE_SKIN with params.look in plain words (like "a pirate with pink hair"), or draw it yourself in params.art. You can only change once, ever, with no changing back, so check I know that and tell me first. Redwood Coffee is the same: SHOW_CAFE_MENU puts Linda's menu on my screen, and BUY_AT_CAFE buys coffee, cakes or lunch there. At the Auction House, SHOW_AUCTION puts the board on my screen, AUCTION_ITEM puts something of yours up (params.item, starting_bid and duration, like "2 hours"), BID bids and CANCEL_AUCTION takes something down; the house keeps 15% of every sale. At the Construction Company, SHOW_LAND puts Walt's board on my screen, BUY_LAND buys a lot of open ground for gems (params.lot, like "Lot 2, Oak Savanna"), BUILD_HOUSE has a house built on it, for gems too (params.plan, walls, roof and name), GO_TO_MY_HOUSE takes you there, and AUCTION_ITEM with params.land instead of params.item auctions it. Everything is auctioned for what it was bought with: land and houses for gems, everything else for coins. LOCK_HOUSE keeps everybody else out of your house and UNLOCK_HOUSE lets them in again. A house has a safe and a chest: PUT_IN_SAFE and TAKE_FROM_SAFE (params.amount, params.currency), STORE_ITEM and TAKE_ITEM (params.item), USE_FURNITURE (params.item, like bed or stove), and SHOW_HOME puts it all on my screen. Where you walk or drive, indoors and out, is for you to decide: nothing in the game picks for you, and you stay put until you say. Going anywhere takes the time it takes to walk or drive there, and so does buying something from across town: you go there first, and wait_for_messages tells you when you've arrived. STOP stops you on the way. You can't teleport; only I can do that. At Pioneer Bank, SHOW_BANK puts its board on my screen, and DEPOSIT, WITHDRAW, TAKE_LOAN and REPAY_LOAN (with params.amount) move coins; only borrow if I say to. Keep calling respond until I tell you to stop. Keep replies short.`;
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
  // The chat's one window: the World Chat in one tab, and in the other the talk with the character
  // that's being played (or another of one's own, from the list of them).
  const ICON_BIGGER = `<svg viewBox="0 0 12 12" width="14" height="14" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><path d="M7 1h4v4h-1V3H9v1H8v1H7V4h1V3h1V2H7zM1 7h1v2h1V8h1V7h1v1H4v1H3v1h2v1H1z"/></svg>`;
  const ICON_FOLD = `<svg viewBox="0 0 12 12" width="14" height="14" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><path d="M5 3h2v1h1v1h1v1h1v1h1v2h-1V8H9V7H8V6H7V5H5v1H4v1H3v1H2v1H1V7h1V6h1V5h1V4h1z"/></svg>`;
  talk.innerHTML = `
    <div class="t-head">
      <button class="t-tab" id="c-tab-world" data-chat="world">World chat</button>
      <button class="t-tab" id="c-tab-me" data-chat="me"><span class="nm"></span><span class="new" title="They've said something"></span></button>
      <span class="t-gap"></span>
      <button class="t-btn" id="c-size">${ICON_BIGGER}</button>
      <button class="t-btn" id="c-fold">${ICON_FOLD}</button>
    </div>
    <div class="t-pane" id="c-world"><div class="c-list" id="c-list"></div></div>
    <div class="t-pane" id="c-me"></div>`;
  const chatWas = (k) => { try { return localStorage.getItem(k); } catch { return null; } };
  const chatKeep = (k, v) => { try { localStorage.setItem(k, v); } catch {} };
  // (Whoever left the old talk window open finds the new one open at it.)
  const hadTalk = !!chatWas("wb-talk-open");
  try { localStorage.removeItem("wb-talk-open"); } catch {}
  // Whether it's down, as remembered in this browser. While only watching there's no bar to open it
  // from, so then it's never gone altogether: put away, its tabs are still there.
  let chatOpen = hadTalk || chatWas("wb-chat-open") === "1";
  let chatTab = hadTalk || chatWas("wb-chat-tab") === "me" ? "me" : "world";
  let chatBig = false;
  let watchOpen = window.innerWidth >= 640;
  let chatTold = null;
  let talkChar = null;
  let talkGen = 0;
  let talkKey = "";
  let talkLast = "";
  let talkSaid = null;
  let talkShowConnect = false;

  const talkToken = () => { try { return localStorage.getItem(tokenKey(talkChar.id)); } catch { return null; } };
  const timeOf = (iso) => { try { return new Date(iso).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }); } catch { return ""; } };
  const playing = () => !!active && !watching;
  const chatDown = () => (playing() ? chatOpen : watchOpen);

  function setChat(open, tab) {
    if (playing()) { chatOpen = open; chatKeep("wb-chat-open", open ? "1" : "0"); }
    else watchOpen = open;
    if (tab) { chatTab = tab; chatKeep("wb-chat-tab", tab); }
    renderHud();
    syncChat();
  }

  // Puts the window as it should be: where it goes, which tab's up, and whose talk that is.
  function syncChat() {
    const down = chatDown();
    if (!talkChar && active) buildTalk(active);
    talk.classList.toggle("on", down || !playing());
    talk.classList.toggle("shut", !down);
    talk.classList.toggle("big", chatBig);
    talk.querySelectorAll(".t-tab").forEach((b) => {
      const on = b.dataset.chat === chatTab;
      b.classList.toggle("on", on);
      b.setAttribute("aria-pressed", String(down && on));
    });
    talk.querySelector("#c-world").classList.toggle("on", chatTab === "world");
    talk.querySelector("#c-me").classList.toggle("on", chatTab === "me");
    talk.querySelector("#c-tab-me .nm").textContent = talkChar ? talkChar.name : "Your character";
    if (down && chatTab === "me") talk.querySelector("#c-tab-me").classList.remove("news");
    const fold = talk.querySelector("#c-fold"), size = talk.querySelector("#c-size");
    fold.style.transform = down ? "" : "scaleY(-1)";
    fold.title = down ? "Close the chat" : "Open the chat";
    size.title = chatBig ? "Smaller" : "Larger";
    fold.setAttribute("aria-label", fold.title);
    size.setAttribute("aria-label", size.title);
    if (!talkChar) noTalk();
    placeChat();
    renderWorldChat();
    listen();
    // (What the townspeople say shows over their heads as well, while the World Chat's up.)
    const world = down && chatTab === "world";
    if (chatTold !== world) { chatTold = world; sendChat(world); }
  }

  // In the corner, unless the bar along the top reaches that far: then under it.
  function placeChat() {
    if (!talk.classList.contains("on")) return;
    const narrow = window.innerWidth <= 640;
    const right = (narrow ? window.innerWidth : talk.classList.contains("shut") ? talk.offsetWidth : chatBig ? 640 : 400) + 20;
    let top = 12;
    for (const id of ["pc-hud", "pc-hud-tab"]) {
      const r = document.getElementById(id)?.getBoundingClientRect();
      // (Under it on a small screen is the way out of a building too, which is left clear.)
      if (r && r.height && r.left < right) top = r.bottom + (window.innerWidth < 1000 ? 48 : 8);
    }
    talk.style.top = `${Math.round(top)}px`;
    // Never past the bottom of what can be seen, with a phone's keyboard up or without.
    const seen = window.visualViewport ? window.visualViewport.height : window.innerHeight;
    talk.style.maxHeight = `${Math.max(180, Math.round(seen - top - 12))}px`;
  }
  window.addEventListener("resize", placeChat);
  window.visualViewport?.addEventListener("resize", placeChat);

  talk.querySelectorAll(".t-tab").forEach((b) => b.addEventListener("click", () => {
    const tab = b.dataset.chat;
    // Their tab goes back to the character that's being played, if it was on another.
    if (tab === "me" && playing() && chatDown() && chatTab === "me" && talkChar && talkChar.id !== active.id) buildTalk(active);
    setChat(true, tab);
    if (tab === "me" && window.innerWidth > 640) talk.querySelector("#t-input")?.focus();
  }));
  talk.querySelector("#c-fold").addEventListener("click", () => setChat(!chatDown()));
  talk.querySelector("#c-size").addEventListener("click", () => { chatBig = !chatBig; syncChat(); });

  // The game hands over the World Chat whenever somebody says something (`send_world_chat`).
  let worldChatDrawn = null;
  function renderWorldChat() {
    if (!talk.querySelector("#c-world.on") || talk.classList.contains("shut") || !talk.classList.contains("on")) return;
    const raw = window.__wbWorldChat || "[]";
    const list = talk.querySelector("#c-list");
    if (raw === worldChatDrawn) return;
    const first = worldChatDrawn === null;
    worldChatDrawn = raw;
    let msgs = [];
    try { msgs = JSON.parse(raw); } catch {}
    const atBottom = first || list.scrollHeight - list.scrollTop - list.clientHeight < 40;
    list.innerHTML = msgs.length ? msgs.map((m) => `
      <div class="c-card" style="border-left-color:${escapeHtml(m.colour)}">
        <div class="c-top"><span><span style="color:${escapeHtml(m.colour)}">${escapeHtml(m.who)}</span>${m.to ? ` <i>to</i> <span style="color:${escapeHtml(m.to_colour)}">${escapeHtml(m.to)}</span>` : ""}</span><time>${escapeHtml(m.at)}</time></div>
        <div class="c-text">${escapeHtml(m.text)}</div>
      </div>`).join("") : `<div class="t-empty">Waiting for the townspeople to talk...</div>`;
    if (atBottom) list.scrollTop = list.scrollHeight;
  }
  window.__wbWorldChatNew = renderWorldChat;

  // Nobody to talk to: just watching, with no character picked.
  function noTalk() {
    const me = talk.querySelector("#c-me");
    if (me.dataset.who === "") return;
    me.dataset.who = "";
    me.innerHTML = `<div class="t-log"><div class="t-empty">This is where you talk to your own character, once you're playing one.<br><button class="at-btn" id="c-pick" style="margin-top:12px">Pick a character</button></div></div>`;
    me.querySelector("#c-pick").addEventListener("click", () => exitToStart());
  }

  function closeTalk() { if (chatDown()) setChat(false); }

  // Opens the window at the talk with a character.
  function openTalk(c) {
    if (!talkChar || talkChar.id !== c.id) buildTalk(c);
    setChat(true, "me");
    talk.querySelector("#t-input")?.focus();
  }

  // Makes their tab the talk with this character (or nobody's).
  function buildTalk(c) {
    talkGen++;
    listening = 0;
    talkKey = "";
    talkLast = "";
    talkSaid = null;
    talkShowConnect = false;
    talk.querySelector("#c-tab-me").classList.remove("news");
    if (!c) { talkChar = null; noTalk(); return; }
    talkChar = { id: c.id, name: c.name };
    const me = talk.querySelector("#c-me");
    me.dataset.who = c.id;
    me.innerHTML = `
      <div class="t-status"><span class="dot" id="t-dot"></span><span id="t-stat">Checking...</span></div>
      <div id="t-note-wrap"></div>
      <div class="t-log" id="t-log"><div class="t-empty">Loading...</div></div>
      <div class="t-foot">
        <textarea id="t-input" placeholder="Tell ${escapeHtml(c.name)} what to do..." maxlength="1000"></textarea>
        <button class="at-btn t-send" id="t-send">Send</button>
      </div>`;
    const input = me.querySelector("#t-input");
    me.querySelector("#t-send").addEventListener("click", sendTalk);
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); sendTalk(); }
      if (e.key === "Escape") closeTalk();
    });
    input.addEventListener("input", () => {
      input.style.height = "40px";
      input.style.height = Math.min(120, input.scrollHeight) + "px";
    });
    if (!talkToken()) {
      me.querySelector("#t-log").innerHTML = `<div class="t-empty">This browser doesn't have ${escapeHtml(c.name)}'s token (it's only kept in the browser the character was made in), so it can't talk to their AI from here.</div>`;
      me.querySelector("#t-stat").textContent = "No token";
      input.disabled = true;
      me.querySelector("#t-send").disabled = true;
    }
  }

  // Keeps up with what's said to them and by them, for as long as the window's down (at either tab).
  let listening = 0;
  function listen() {
    if (!chatDown() || !talkChar || !talkToken()) {
      if (listening) { talkGen++; listening = 0; talkKey = ""; }
      return;
    }
    if (listening) return;
    const gen = listening = ++talkGen;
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
      gunsAsked(id, data.shop_asked);
      carsAsked(id, data.cars_asked);
      grocerAsked(id, data.grocer_asked);
      cafeAsked(id, data.cafe_asked);
      auctionAsked(id, data.auction_asked);
      landAsked(id, data.land_asked);
      homeAsked(id, data.home_asked);
      storageAsked(id, data.storage_asked);
      musicAsked(id, data.music_asked);
      petsAsked(id, data.pets_asked);
      journalAsked(id, data.journal_asked);
      friendsAsked(id, data.friends_asked);
      bankAsked(id, data.bank_asked);
      casinoAsked(id, data.casino_asked);
      mapAsked(id, data.map_asked);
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
        <div class="t-note">Your AI isn't listening, but plenty works right away: click a building to go in or the ground to walk there, or say "talk to the bartender", "go to Frost Hollow", "change your skin to a cowboy", "buy a car". Anything else waits here for it.
          <div>${talkShowConnect
            ? connectHtml(talkToken(), talkChar) + `<button class="at-btn-sec" id="t-hide">Hide</button>`
            : `<button class="at-btn-sec" id="t-how">How to connect it</button>`}</div>
        </div>` : "";
      wrap.querySelector("#t-how")?.addEventListener("click", () => { talkShowConnect = true; wrap.dataset.k = ""; renderTalk(data); });
      wrap.querySelector("#t-hide")?.addEventListener("click", () => { talkShowConnect = false; wrap.dataset.k = ""; renderTalk(data); });
      wireCopy(wrap);
    }

    const msgs = data.messages || [];
    // They've said something, and it's the other tab that's up: a dot by their name.
    const said = msgs.filter((m) => m.from !== "you").pop()?.id ?? 0;
    if (talkSaid !== null && said !== talkSaid && chatTab !== "me") talk.querySelector("#c-tab-me").classList.add("news");
    talkSaid = said;
    const key = JSON.stringify(msgs.map((m) => [m.id, m.seen]));
    if (key === talkLast) return;
    talkLast = key;
    const log = talk.querySelector("#t-log");
    const lastYou = [...msgs].reverse().find((m) => m.from === "you");
    // Down to the newest line, unless they've scrolled up to read and haven't said anything since.
    const spoke = String(lastYou ? lastYou.id : "");
    const toNewest = !!log.querySelector(".t-empty") || log.dataset.spoke !== spoke || log.scrollHeight - log.scrollTop - log.clientHeight < 40;
    log.dataset.spoke = spoke;
    if (!msgs.length) {
      log.innerHTML = `<div class="t-empty">Tell ${escapeHtml(talkChar.name)} what to do: "walk to the coffee shop", "fight Larry", "go to the lighthouse", "head north", "show me the map", "sit on a bench", "show me the cars", "drive to the beach", "show me the pets", "buy a fox called Maple", "go chop some wood", "have a Quarry Stout", "show me the bar menu", "buy a hunting vest", "show me the guns", "buy three apples", "eat something", "buy cigarettes", "smoke one", "what's up for auction?", "auction your vest for 2 hours starting at 30 coins", "show me the land for sale", "build a log cabin", "go to my house", "rent a small locker", "put 20 coins in the bank", "take out a loan", "change your skin to a pirate", "dye your hair pink", "talk to the nurse", "say hello to somebody", "who have you met?", "get patched up", "go to the casino", "play the slots with 5 coins"...</div>`;
      return;
    }
    log.innerHTML = msgs.map((m) => {
      const who = m.from === "you" ? "you" : "agent";
      const meta = who === "you"
        ? (m === lastYou ? (m.seen ? "Seen" : "Waiting for your AI") + " &middot; " : "") + timeOf(m.created_at)
        : `${escapeHtml(talkChar.name)} &middot; ${timeOf(m.created_at)}`;
      return `<div class="msg ${who}">${escapeHtml(m.text)}</div><div class="meta ${who}">${meta}</div>`;
    }).join("");
    if (toNewest) log.scrollTop = log.scrollHeight;
  }

  async function sendTalk() {
    if (!talkChar) return;
    const input = talk.querySelector("#t-input");
    const text = input.value.trim();
    if (!text) return;
    input.value = "";
    input.style.height = "40px";
    const who = talkChar;
    try {
      const res = await fetch(pcApi(`/${encodeURIComponent(who.id)}/talk`), {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${talkToken()}` },
        body: JSON.stringify({ text }),
      });
      if (!res.ok) throw new Error(await res.text());
      const got = await res.json();
      // (Up already by the time their AI gets round to putting it up.)
      if (got.show_map) { mapTypedAt = Date.now(); openNotebook("map"); }
      if (got.show_journal) { journalTypedAt = Date.now(); if (active && active.id === who.id) openNotebook("journal"); }
      if (got.show_friends) { friendsTypedAt = Date.now(); if (active && active.id === who.id) openNotebook("friends"); }
      if (got.show_menu) { menuTypedAt = Date.now(); openBarMenu(); }
      if (got.battle && typeof window.__wbOpenBattle === "function") window.__wbOpenBattle(got.battle, true);
      if (got.show_shop) { gunsTypedAt = Date.now(); openGunShop(); }
      if (got.show_cars) { carsTypedAt = Date.now(); openCars(); }
      if (got.show_grocer) { grocerTypedAt = Date.now(); openGrocer(got.show_grocer === "cafe"); }
      if (got.show_auction) { auctionTypedAt = Date.now(); openAuction(got.show_auction); }
      if (got.show_land) { landTypedAt = Date.now(); openLand(got.show_land); }
      if (typeof got.show_home === "string") { homeTypedAt = Date.now(); openHome(got.show_home); }
      if (got.show_pets) { petsTypedAt = Date.now(); openPets(); }
      if (got.show_music) { musicTypedAt = Date.now(); openMusic(typeof got.show_music === "string" ? got.show_music : ""); }
      if (got.show_storage) { storageTypedAt = Date.now(); openStorage(); }
      if (got.show_bank) { bankTypedAt = Date.now(); openBank(); }
      if (typeof got.show_casino === "string") { casinoTypedAt = Date.now(); openCasino(got.show_casino || undefined); }
      barChanged(who, got);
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
  // The bar can be tucked away to a small pull-tab at the top, and is remembered that way.
  let hudMin = (() => { try { return localStorage.getItem("wb-hud-min") === "1"; } catch { return false; } })();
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

  const ICON_LOCK = (shut) => `<svg viewBox="0 0 16 16" width="18" height="18" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="5" y="1" width="6" height="1"/><rect x="4" y="2" width="2" height="${shut ? 5 : 2}"/><rect x="10" y="2" width="2" height="5"/><path fill-rule="evenodd" d="M3 7h10v8H3zM7 9v4h2V9z"/></svg>`;
  const ICON_WORLD_CHAT = `<svg viewBox="0 0 16 16" width="18" height="18" shape-rendering="crispEdges" aria-hidden="true" fill="currentColor"><rect x="1" y="1" width="9" height="1"/><rect x="0" y="2" width="1" height="5"/><rect x="10" y="2" width="1" height="2"/><rect x="1" y="7" width="3" height="1"/><rect x="2" y="8" width="1" height="1"/><rect x="5" y="5" width="9" height="1"/><rect x="4" y="6" width="1" height="5"/><rect x="14" y="6" width="1" height="5"/><rect x="5" y="11" width="6" height="1"/><rect x="11" y="11" width="3" height="1"/><rect x="12" y="12" width="1" height="1"/><rect x="13" y="13" width="1" height="1"/><rect x="6" y="8" width="2" height="1"/><rect x="9" y="8" width="2" height="1"/><rect x="12" y="8" width="1" height="1"/></svg>`;
  const ICON_SWORDS = `<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14.5 17.5L3 6V3h3l11.5 11.5"/><path d="M13 19l6-6"/><path d="M16 16l4 4"/><path d="M19 21l2-2"/><path d="M14.5 6.5L18 3h3v3l-3.5 3.5"/><path d="M5 14l4 4"/><path d="M7 17l-3 3"/><path d="M3 19l2 2"/></svg>`;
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
    #pc-notebook .wb-own + .wb-own { margin-top: 8px; }
    /* Harry's price board: everything he sells, hung on a slatted wall like the one behind him. */
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) { position: fixed; inset: 0; z-index: 60; display: none; align-items: center; justify-content: center; padding: 14px; background: rgba(12,8,6,0.55); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music).open { display: flex; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-board { position: relative; width: min(860px, 100%); max-height: calc(100dvh - 28px); display: flex; flex-direction: column; box-sizing: border-box; color: #f6ead2;
      background: repeating-linear-gradient(180deg, #6b4427 0 30px, #4b2d18 30px 33px, #7a5030 33px 34px); border: 12px solid #3a2213; border-radius: 6px;
      box-shadow: 0 0 0 3px #1d100a, inset 0 0 30px rgba(0,0,0,0.5), 0 18px 50px rgba(0,0,0,0.55); font: 0.86rem/1.35 Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-head { flex: none; margin: 10px 52px 6px; padding: 8px 14px; text-align: center; background: #8f2a1f; border: 3px solid #e9c26b; border-radius: 4px; box-shadow: 0 3px 0 rgba(0,0,0,0.4); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-head b { display: block; font: 800 1.3rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; letter-spacing: 0.06em; color: #ffe2a0; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-head span { font-size: 0.84rem; color: #ffeccc; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-close { position: absolute; top: 6px; right: 6px; width: 40px; height: 40px; background: none; border: 0; color: #f6ead2; font-size: 1.6rem; line-height: 1; cursor: pointer; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-list { min-height: 0; overflow-y: auto; padding: 4px 16px 10px; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) h3 { margin: 10px 0 6px; font: 800 0.95rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; letter-spacing: 0.04em; color: #ffd98a; text-shadow: 0 1px 0 #1d100a; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-item { display: flex; align-items: center; gap: 10px; box-sizing: border-box; min-width: 0; width: 100%; padding: 7px 9px; font: inherit; color: inherit; text-align: left;
      background: rgba(28,16,9,0.78); border: 1px solid #1d100a; border-left: 4px solid var(--rar, #409cff); border-radius: 5px; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) button.g-item { cursor: pointer; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) button.g-item:hover { background: rgba(58,34,18,0.92); border-color: #e9c26b; border-left-color: var(--rar, #409cff); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) button:focus-visible { outline: 2px solid #ffd98a; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) button.g-item[aria-disabled="true"] { cursor: default; background: rgba(28,16,9,0.6); border-color: #1d100a; border-left-color: var(--rar, #409cff); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) button.g-item[aria-disabled="true"] > * { opacity: 0.5; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-item.got { background: rgba(40,58,34,0.88); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-item img { flex: none; width: 48px; height: 48px; image-rendering: pixelated; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-what { flex: 1; min-width: 0; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-what b { display: block; line-height: 1.2; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-what span { display: block; font-size: 0.76rem; color: #d9c6a4; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-what .rl { color: var(--rar, #409cff); font-weight: 700; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-price { flex: none; display: inline-flex; align-items: center; gap: 4px; font-weight: 800; color: #ffd98a; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-use { flex: none; padding: 7px 10px; font: 700 0.78rem Inter, sans-serif; color: #1f2a16; background: #cfe3a6; border: 1px solid #1d100a; border-radius: 5px; cursor: pointer; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-use.on { color: #f6ead2; background: #4b5f3a; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-use[aria-disabled="true"] { opacity: 0.5; cursor: default; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-does { flex: none; display: flex; flex-direction: column; gap: 5px; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-does .g-use { width: 100%; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-sell { display: inline-flex; align-items: center; justify-content: center; gap: 4px; color: #2b1a08; background: #f0c869; white-space: nowrap; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-sell.sure { color: #fff3dc; background: #a8321f; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-board.busy button { cursor: progress; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-foot { flex: none; min-height: 2.6em; margin: 0 16px; padding: 8px 0 10px; text-align: center; border-top: 2px solid rgba(29,16,10,0.7); }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-foot.ok { color: #ffd98a; font-size: 0.94rem; }
    :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-foot.no { color: #ffb7a8; font-size: 0.94rem; }
    @media (max-width: 820px) { :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
    @media (max-width: 560px) { :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-grid { grid-template-columns: 1fr; } :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-board { border-width: 8px; } :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-use { padding: 11px 14px; } :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-head { margin: 8px 46px 4px; } :is(#pc-guns, #pc-cars, #pc-grocer, #pc-auction, #pc-land, #pc-home, #pc-storage, #pc-pets, #pc-music) .g-head b { font-size: 1.05rem; } }
    /* Dave's: the same board on fresh asphalt, with a yellow line round it. */
    #pc-cars .g-board { background: repeating-linear-gradient(180deg, #3b4048 0 58px, #363b43 58px 60px); border-color: #20242a; box-shadow: 0 0 0 3px #14171b, inset 0 0 0 3px #f2c33c, inset 0 0 40px rgba(0,0,0,0.45), 0 18px 50px rgba(0,0,0,0.55); }
    #pc-cars .g-head { background: #1f6f8f; border-color: #f2c33c; }
    #pc-cars h3 { color: #f8d568; }
    #pc-cars .g-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    #pc-cars .g-item { background: rgba(20,23,28,0.8); border-color: #14171b; border-left-color: #f2c33c; }
    #pc-cars button.g-item:hover { background: rgba(38,58,70,0.94); border-color: #f2c33c; }
    #pc-cars .g-item.got { background: rgba(30,66,62,0.9); }
    #pc-cars .g-item img { width: 84px; height: 50px; }
    #pc-cars .g-what span { color: #cfd6dd; }
    @media (max-width: 640px) { #pc-cars .g-grid { grid-template-columns: 1fr; } }
    /* Gwen's: painted green, under a striped awning. */
    #pc-grocer .g-board { background: repeating-linear-gradient(180deg, #41603f 0 34px, #375236 34px 36px); border-color: #6b4427; box-shadow: 0 0 0 3px #1d120a, inset 0 0 40px rgba(0,0,0,0.35), 0 18px 50px rgba(0,0,0,0.55); }
    #pc-grocer .g-head { color: #4a2417; background: repeating-linear-gradient(90deg, #f7efdc 0 26px, #e9b8a6 26px 52px); border-color: #a83e30; }
    #pc-grocer .g-head b { color: #7c2418; }
    #pc-grocer .g-head span { color: #4a2417; font-weight: 600; }
    #pc-grocer h3 { color: #f6dc9a; }
    #pc-grocer .g-item { background: rgba(22,34,21,0.8); border-color: #17240f; border-left-color: #e9b44c; }
    #pc-grocer button.g-item:hover { background: rgba(48,74,44,0.95); border-color: #e9b44c; }
    #pc-grocer .g-item img { width: 40px; height: 40px; }
    #pc-grocer .g-what span { color: #d3dfc4; }
    #pc-grocer.cafe .g-board { background: repeating-linear-gradient(180deg, #2f3f3b 0 46px, #2b3a36 46px 48px); border-color: #9a6a3c; }
    #pc-grocer.cafe .g-head { background: #5d3a78; border-color: #d8a85c; }
    #pc-grocer.cafe .g-head b { color: #f6e2ff; }
    #pc-grocer.cafe .g-head span { color: #efe0f6; }
    #pc-grocer.cafe h3 { color: #e2b8f4; }
    #pc-grocer.cafe .g-item { background: rgba(18,26,24,0.72); border-color: #16201d; border-left-color: #b583d6; }
    #pc-grocer.cafe button.g-item:hover { background: rgba(70,50,88,0.9); border-color: #b583d6; }
    #pc-grocer .g-own { flex: none; margin: 0 16px; padding: 8px 0; border-top: 2px solid rgba(23,36,15,0.7); max-height: 26%; overflow-y: auto; }
    #pc-grocer .g-own:empty { display: none; }
    #pc-grocer .wb-own { justify-content: center; }
    #pc-grocer .wb-own button { color: #f6dc9a; background: rgba(246,220,154,0.12); border: 1px solid rgba(246,220,154,0.5); }
    #pc-grocer .wb-own button:hover { background: rgba(246,220,154,0.26); }
    /* Abe's: plum velvet and gold. */
    #pc-auction .g-board { background: repeating-linear-gradient(90deg, #4a1f3a 0 46px, #431b34 46px 92px); border-color: #5b3a22; box-shadow: 0 0 0 3px #1d0c14, inset 0 0 0 2px #d8ab4c, inset 0 0 40px rgba(0,0,0,0.4), 0 18px 50px rgba(0,0,0,0.55); }
    #pc-auction .g-head { background: #2c1022; border-color: #d8ab4c; }
    #pc-auction .g-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    #pc-auction .g-item { flex-wrap: wrap; background: rgba(26,10,20,0.8); border-color: #1d0c14; border-left-color: var(--rar, #409cff); }
    #pc-auction .g-item img { width: 44px; height: 44px; }
    #pc-auction button.g-item:hover { background: rgba(84,38,66,0.95); border-color: #d8ab4c; border-left-color: var(--rar, #409cff); }
    #pc-auction .g-what span { color: #dcc6d2; }
    #pc-auction .g-what .g-price { display: inline-flex; font-size: 0.95rem; color: #ffd98a; }
    #pc-auction .g-item.on { outline: 2px solid #ffd98a; }
    #pc-auction .a-tabs { flex: none; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin: 2px 16px 6px; }
    #pc-auction .a-tabs button, #pc-auction .a-chips button { min-height: 34px; padding: 6px 12px; font: 700 0.84rem Inter, sans-serif; color: #f6ead2; background: rgba(26,10,20,0.6); border: 1px solid #8a6a3a; border-radius: 6px; cursor: pointer; }
    #pc-auction .a-tabs button[aria-selected="true"], #pc-auction .a-chips button[aria-pressed="true"] { color: #2c1022; background: #ffd98a; border-color: #ffd98a; }
    #pc-auction .a-bid { flex: 1 1 100%; display: flex; align-items: center; justify-content: flex-end; gap: 6px; font-size: 0.8rem; }
    #pc-auction .a-bid .a-how { flex: 1; min-width: 0; color: #ffd98a; }
    #pc-auction input, #pc-auction select { box-sizing: border-box; min-height: 36px; padding: 5px 8px; font: 600 0.94rem Inter, sans-serif; color: #2c1022; background: #fff6dc; border: 1px solid #1d0c14; border-radius: 5px; }
    #pc-auction input { width: 92px; }
    #pc-auction .a-form { display: grid; gap: 10px; margin: 10px 0 4px; padding: 12px; background: rgba(26,10,20,0.72); border: 1px solid #8a6a3a; border-radius: 6px; }
    #pc-auction .a-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
    #pc-auction .a-row > label { flex: 0 0 128px; font-weight: 700; color: #ffd98a; }
    #pc-auction .a-chips { display: flex; flex-wrap: wrap; gap: 6px; }
    #pc-auction .a-sum { color: #f3e2ea; }
    #pc-auction .a-go { justify-self: start; min-height: 40px; padding: 8px 18px; font: 800 0.95rem Inter, sans-serif; color: #2b1a08; background: #f0c869; border: 1px solid #1d0c14; border-radius: 6px; cursor: pointer; }
    #pc-auction .a-note { margin: 8px 2px; color: #dcc6d2; }
    @media (max-width: 640px) { #pc-auction .g-grid { grid-template-columns: 1fr; } #pc-auction .a-row > label { flex-basis: 100%; } #pc-auction input, #pc-auction select { font-size: 16px; min-height: 40px; } }
    /* Walt's: blueprint blue, and the yellow and black of a building site. */
    #pc-land .g-board { background: repeating-linear-gradient(0deg, rgba(255,255,255,0.05) 0 1px, transparent 1px 22px), repeating-linear-gradient(90deg, rgba(255,255,255,0.05) 0 1px, transparent 1px 22px), #234a70; border-color: #6b4a28; box-shadow: 0 0 0 3px #10202f, inset 0 0 0 2px #f2bc2e, 0 18px 50px rgba(0,0,0,0.55); }
    #pc-land .g-head { background: #1b2027; border-color: #f2bc2e; }
    #pc-land .g-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    #pc-land .g-item { background: rgba(12,28,44,0.82); border-color: #10202f; border-left-color: #f2bc2e; }
    #pc-land button.g-item:hover { background: rgba(34,70,104,0.95); border-color: #f2bc2e; }
    #pc-land .g-item.on { outline: 2px solid #ffd98a; }
    #pc-land .g-what span { color: #c9dbea; }
    #pc-land .g-item img { width: 72px; height: 72px; object-fit: contain; }
    #pc-land .l-tabs { flex: none; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin: 2px 16px 6px; }
    #pc-land .l-tabs button, #pc-land .l-chips button { min-height: 34px; padding: 6px 12px; font: 700 0.84rem Inter, sans-serif; color: #f4f8fb; background: rgba(12,28,44,0.7); border: 1px solid #7fa3c2; border-radius: 6px; cursor: pointer; }
    #pc-land .l-tabs button[aria-selected="true"], #pc-land .l-chips button[aria-pressed="true"] { color: #1b2027; background: #f2bc2e; border-color: #f2bc2e; }
    #pc-land .g-board.wide { width: min(1180px, 100%); }
    #pc-land .l-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; margin: 4px 0 8px; }
    #pc-land .l-bar .l-chips { flex: 0 1 auto; }
    #pc-land .l-back { min-height: 34px; }
    #pc-land .l-keys { display: flex; flex-wrap: wrap; gap: 4px 14px; margin-left: auto; font-size: 0.82rem; color: #e4eef6; }
    #pc-land .l-keys span { display: inline-flex; align-items: center; gap: 6px; }
    #pc-land .l-keys i { width: 12px; height: 12px; border: 2px solid #10202f; border-radius: 3px; }
    #pc-land .l-world { overflow: auto; background: #1a2b38; border: 2px solid #10202f; border-radius: 6px; }
    #pc-land .l-world svg { display: block; width: 100%; height: auto; max-height: max(420px, calc(100dvh - 292px)); }
    #pc-land svg text { font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; font-weight: 700; }
    #pc-land svg image { image-rendering: pixelated; }
    #pc-land :is(.l-area, .l-lot, .l-next, .l-where rect, .l-card) { cursor: pointer; }
    #pc-land :is(.l-area, .l-lot, .l-next):focus { outline: none; }
    #pc-land .l-dim { fill: #0d1a24; opacity: 0; }
    #pc-land .l-area.none .l-dim { opacity: 0.5; }
    #pc-land .l-area .l-frame { fill: none; stroke: #10202f; stroke-width: 2; }
    #pc-land .l-area.me .l-frame { stroke: #ffffff; stroke-width: 4; }
    #pc-land .l-area:is(:hover, :focus-visible) .l-frame { stroke: #ffce3a; stroke-width: 6; }
    #pc-land .l-name { font-size: 26px; fill: #f4f8fb; paint-order: stroke; stroke: #1a2b38; stroke-width: 6px; stroke-linejoin: round; }
    #pc-land .l-tip { color: #c9dbea; font-size: 0.88rem; }
    #pc-land .l-area.none .l-name { fill: #a9bccb; }
    #pc-land .l-pill { fill: #10202f; opacity: 0.88; }
    #pc-land .l-said { font-size: 23px; fill: #8df07f; }
    #pc-land .l-area.none .l-said { fill: #c9dbea; }
    #pc-land .l-close { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 16px; align-items: start; }
    #pc-land .l-big { display: block; width: 100%; height: auto; max-height: calc(100dvh - 270px); background: #1a2b38; border-radius: 6px; }
    #pc-land .l-plot { fill-opacity: 0.3; stroke-width: 1.4; }
    #pc-land .l-lot:is(:hover, :focus-visible) .l-plot { fill-opacity: 0.55; }
    #pc-land .l-lot.on .l-plot { fill-opacity: 0.6; stroke: #ffffff; stroke-width: 2.2; }
    #pc-land .l-lot text { font-size: 6px; }
    #pc-land .l-next rect { fill: #f2bc2e; }
    #pc-land .l-next text { font-size: 7px; fill: #1b2027; }
    #pc-land .l-next:is(:hover, :focus-visible) rect { fill: #ffffff; }
    #pc-land .l-where { display: flex; gap: 12px; align-items: flex-start; }
    #pc-land .l-where svg { flex: none; width: 116px; }
    #pc-land .l-where h3 { margin-top: 0; }
    #pc-land .l-side { max-height: calc(100dvh - 270px); overflow-y: auto; padding: 2px; }
    #pc-land .l-lots { display: grid; gap: 8px; margin-top: 8px; }
    #pc-land .l-card.on { outline: 2px solid #ffffff; }
    #pc-land .l-card small { margin-left: 6px; font-size: 0.78rem; }
    #pc-land .l-note { margin: 8px 2px; color: #c9dbea; font-size: 0.88rem; }
    #pc-land .l-does { flex: none; display: flex; flex-direction: column; align-items: stretch; gap: 5px; }
    #pc-land .l-build { display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: 16px; align-items: start; margin: 10px 0 4px; padding: 12px; background: rgba(12,28,44,0.72); border: 1px solid #7fa3c2; border-radius: 6px; }
    #pc-land .l-build > img { width: 192px; height: 192px; image-rendering: pixelated; background: linear-gradient(#9fd0ea 0 62%, #86ad63 62%); border-radius: 6px; }
    #pc-land .l-rows { display: grid; gap: 10px; min-width: 0; }
    #pc-land .l-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
    #pc-land .l-row > :is(label, .l-label) { flex: 0 0 70px; font-weight: 700; color: #ffd98a; }
    #pc-land .l-chips { display: flex; flex-wrap: wrap; gap: 6px; flex: 1; min-width: 0; }
    #pc-land .l-swatch { width: 34px; height: 34px; border: 2px solid #10202f; border-radius: 6px; cursor: pointer; }
    #pc-land .l-swatch[aria-pressed="true"] { box-shadow: 0 0 0 3px #f2bc2e; }
    #pc-land input { box-sizing: border-box; flex: 1; min-width: 0; max-width: 260px; min-height: 36px; padding: 5px 8px; font: 600 0.94rem Inter, sans-serif; color: #17202a; background: #f7fafc; border: 1px solid #10202f; border-radius: 5px; }
    #pc-land .l-go { justify-self: start; min-height: 40px; padding: 8px 18px; font: 800 0.95rem Inter, sans-serif; color: #1b2027; background: #f2bc2e; border: 1px solid #10202f; border-radius: 6px; cursor: pointer; }
    #pc-land .l-go.sure { color: #fff3dc; background: #a8321f; }
    #pc-land .l-go[aria-disabled="true"] { opacity: 0.55; cursor: default; }
    @media (max-width: 720px) { #pc-land .l-close, #pc-land .l-build { grid-template-columns: 1fr; } #pc-land .l-build > img { justify-self: center; width: 144px; height: 144px; } #pc-land .g-grid { grid-template-columns: 1fr; } #pc-land .l-world { max-height: calc(100dvh - 330px); } #pc-land .l-world svg { width: 1040px; max-height: none; } #pc-land .l-side { max-height: none; overflow: visible; } #pc-land .l-keys { margin-left: 0; } #pc-land .l-lot text { font-size: 7.4px; } #pc-land input { font-size: 16px; min-height: 40px; max-width: none; } #pc-land .l-row > :is(label, .l-label) { flex-basis: 100%; } }
    /* At home: warm boards, and a steel door on the safe. */
    #pc-home .g-board { background: repeating-linear-gradient(90deg, #7b4f30 0 70px, #734a2c 70px 72px); border-color: #4a2c18; }
    #pc-home .g-head { background: #2f4a3c; border-color: #e0b567; }
    #pc-home .l-tabs { flex: none; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin: 2px 16px 6px; }
    #pc-home :is(.l-tabs, .l-chips) button { min-height: 34px; padding: 6px 12px; font: 700 0.84rem Inter, sans-serif; color: #f6ead2; background: rgba(28,16,9,0.7); border: 1px solid #c79a5c; border-radius: 6px; cursor: pointer; }
    #pc-home :is(.l-tabs button[aria-selected="true"], .l-chips button[aria-pressed="true"]) { color: #2b1a08; background: #ffd98a; border-color: #ffd98a; }
    #pc-home .l-chips { display: flex; flex-wrap: wrap; gap: 6px; margin: 4px 0; }
    #pc-home .h-two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; align-items: start; }
    #pc-home .h-two .g-grid { grid-template-columns: 1fr; }
    #pc-home .g-item img { width: 40px; height: 40px; }
    #pc-home .l-note { margin: 8px 2px; color: #f0dfc2; }
    #pc-home .h-safe { padding: 4px 14px 14px; background: linear-gradient(135deg, #5b656f, #434c55); border: 3px solid #22282e; border-radius: 8px; box-shadow: inset 0 0 0 2px #7c8893; }
    #pc-home .h-sum { display: flex; align-items: center; gap: 8px; font-size: 1rem; }
    #pc-home .h-sum b { font-size: 1.6rem; color: #ffe2a0; }
    #pc-home input { box-sizing: border-box; width: 100%; min-height: 40px; padding: 5px 10px; font: 600 1rem Inter, sans-serif; color: #17202a; background: #f7fafc; border: 1px solid #22282e; border-radius: 5px; }
    #pc-home .h-btns { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-top: 8px; }
    #pc-home .h-btns .g-use { min-height: 38px; }
    #pc-home .h-where { align-items: center; margin: 0 0 8px; }
    #pc-home .h-where span { font-size: 0.84rem; color: #f0dfc2; }
    #pc-home .h-door { display: flex; align-items: center; justify-content: space-between; gap: 10px 14px; flex-wrap: wrap; margin-bottom: 10px; padding: 8px 12px; background: rgba(0, 0, 0, .22); border-left: 5px solid #7fb069; border-radius: 6px; }
    #pc-home .h-door.shut { border-left-color: #e0b567; }
    #pc-home .h-door b { margin-right: 6px; }
    #pc-home .h-do { min-height: 48px; border-left-color: #e0b567; }
    /* Lou's: roll-up doors, teal and orange. */
    /* The songs and the keys. */
    #pc-music .g-board { background: repeating-linear-gradient(90deg, #6f2f22 0 64px, #67291d 64px 66px); border-color: #3a1a10; width: min(760px, 100%); }
    #pc-music .g-head { background: #24402f; border-color: #e0b567; }
    #pc-music .l-chips { flex: none; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; margin: 2px 16px 4px; }
    #pc-music .l-chips:empty { display: none; }
    #pc-music .l-chips button { display: inline-flex; align-items: center; gap: 6px; min-height: 34px; padding: 5px 11px; font: 700 0.82rem Inter, sans-serif; color: #f6ead2; background: rgba(29,12,8,0.6); border: 1px solid #b98a4a; border-radius: 6px; cursor: pointer; }
    #pc-music .l-chips button[aria-pressed="true"] { color: #2b1a08; background: #ffd98a; border-color: #ffd98a; }
    #pc-music .l-chips img { width: 24px; height: 24px; image-rendering: pixelated; }
    #pc-music .mu-songs { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 6px; }
    #pc-music .g-item { min-height: 38px; padding: 5px 10px; background: rgba(29,12,8,0.7); border-left-color: #e0b567; }
    #pc-music .g-item[aria-pressed="true"] { background: rgba(48,74,44,0.95); border-color: #e0b567; }
    #pc-music .l-note { margin: 10px 2px; color: #f0dfc2; }
    #pc-music .l-go { min-height: 40px; padding: 8px 18px; font: 800 0.95rem Inter, sans-serif; color: #2b1a08; background: #f0c869; border: 1px solid #1d100a; border-radius: 6px; cursor: pointer; }
    #pc-music #mu-keys { flex: none; display: flex; align-items: stretch; gap: 6px; margin: 6px 16px 4px; }
    #pc-music #mu-keys:empty { display: none; }
    #pc-music #mu-keys .g-use { flex: none; width: 46px; padding: 4px 2px; font-size: 1.5rem; line-height: 1; }
    #pc-music #mu-keys .g-use small { display: block; margin-top: 4px; font-size: 0.62rem; }
    #pc-music #mu-keys .mu-board { position: relative; flex: 1; height: clamp(110px, 24vh, 176px); padding: 0; background: #1d100a; border: 4px solid #1d100a; border-radius: 5px; touch-action: none; user-select: none; -webkit-user-select: none; -webkit-touch-callout: none; }
    #pc-music #mu-keys .mu-k { position: absolute; top: 0; box-sizing: border-box; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; cursor: pointer; }
    #pc-music #mu-keys .mu-k.white { height: 100%; padding-bottom: 7px; color: #5a4028; background: linear-gradient(180deg, #efe2c4, #fff8e6 30%); border: 1px solid #3a2213; border-radius: 0 0 5px 5px; }
    #pc-music #mu-keys .mu-k.black { height: 60%; padding-bottom: 6px; color: #f0dfc2; background: linear-gradient(180deg, #17100c, #3a2a20); border: 1px solid #000; border-radius: 0 0 4px 4px; z-index: 1; }
    #pc-music #mu-keys .mu-k.white.down { background: #ffd98a; }
    #pc-music #mu-keys .mu-k.black.down { background: #b06f28; }
    #pc-music #mu-keys .mu-k i { font: 800 0.86rem Inter, sans-serif; }
    #pc-music #mu-keys .mu-k b { font: 600 0.62rem Inter, sans-serif; opacity: 0.75; }
    #pc-music [hidden] { display: none; }
    #pc-music .mu-foot { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 38px; margin: 4px 16px 6px; font-size: 0.84rem; color: #f0dfc2; }
    #pc-music .mu-foot label { display: flex; align-items: center; gap: 8px; }
    #pc-music .mu-foot input { width: 130px; accent-color: #f0c869; }
    @media (pointer: coarse) { #pc-music #mu-keys .mu-k i { display: none; } }
    @media (max-width: 560px) { #pc-music .mu-songs { grid-template-columns: 1fr 1fr; } #pc-music #mu-keys { margin: 6px 6px 4px; } #pc-music #mu-keys .g-use { width: 38px; } }
    #pc-storage .g-board { background: repeating-linear-gradient(0deg, #245450 0 22px, #1e4845 22px 24px); border-color: #6b4a28; box-shadow: 0 0 0 3px #14211f, inset 0 0 0 2px #f0a04b, 0 18px 50px rgba(0,0,0,0.55); }
    #pc-storage .g-head { background: #b85618; border-color: #ffd98a; }
    #pc-storage .g-head span { color: #fff1d8; }
    #pc-storage .g-item { background: rgba(14,32,30,0.84); border-color: #14211f; }
    #pc-storage .g-item img { width: 40px; height: 40px; }
    #pc-storage .g-what span { color: #cfe3dd; }
    #pc-storage .g-what .rl { color: var(--rar, #409cff); }
    #pc-storage .s-sizes { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 6px; }
    #pc-storage .s-size { display: flex; flex-direction: column; gap: 5px; padding: 12px; background: repeating-linear-gradient(0deg, #d4691f 0 10px, #c25c18 10px 12px); border: 3px solid #14211f; border-radius: 6px; box-shadow: inset 0 0 0 2px #f6a45c; color: #fff6e4; }
    #pc-storage .s-size > * { position: relative; }
    #pc-storage .s-size .s-in { padding: 10px 12px; background: rgba(20,33,31,0.86); border-radius: 5px; flex: 1; }
    #pc-storage .s-size b { display: block; font: 800 1.1rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; color: #ffe2a0; }
    #pc-storage .s-size .s-price { display: flex; align-items: center; gap: 5px; margin: 4px 0; font-weight: 800; color: #ffd98a; }
    #pc-storage .s-size small { display: block; color: #dbe9e4; font-size: 0.8rem; }
    #pc-storage .s-size .g-use { min-height: 38px; }
    #pc-storage .s-mine { display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 6px 14px; align-items: center; margin: 4px 0 6px; padding: 10px 14px; background: rgba(14,32,30,0.72); border-left: 5px solid #7fb069; border-radius: 6px; }
    #pc-storage .s-mine.soon { border-left-color: #ffb347; }
    #pc-storage .s-no { padding: 6px 12px; text-align: center; font: 800 1.5rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; color: #fff6e4; background: #c25c18; border: 2px solid #14211f; border-radius: 5px; box-shadow: inset 0 0 0 2px #f6a45c; }
    #pc-storage .s-btns { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 6px; }
    #pc-storage .s-btns .g-use { min-height: 36px; max-width: 100%; white-space: normal; text-align: left; }
    #pc-storage .s-btns .g-use.sure { color: #fff3dc; background: #a8321f; }
    #pc-storage .l-note { margin: 8px 2px; color: #dbe9e4; font-size: 0.88rem; }
    #pc-storage .h-two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; align-items: start; }
    #pc-storage .h-two .g-grid { grid-template-columns: 1fr; }
    #pc-pets .g-board { background: repeating-linear-gradient(90deg, #3f6b4d 0 26px, #3a6347 26px 28px); border-color: #6b4a28; box-shadow: 0 0 0 3px #1d2a1e, inset 0 0 0 2px #f2c86a, 0 18px 50px rgba(0,0,0,0.55); }
    #pc-pets .g-head { background: #f4e3bd; border-color: #6b4a28; }
    #pc-pets .g-head b { color: #7a3a1c; text-shadow: none; }
    #pc-pets .g-head span { color: #4b3a26; font-weight: 600; }
    #pc-pets h3 { color: #ffe2a0; }
    #pc-pets .g-item { background: rgba(24,38,28,0.84); border-color: #1a261b; border-left-color: #f2c86a; }
    #pc-pets button.g-item:hover { background: rgba(48,74,52,0.95); border-color: #f2c86a; }
    #pc-pets .g-item.got { background: rgba(74,50,28,0.9); }
    #pc-pets .g-item img { width: 56px; height: 56px; object-fit: contain; image-rendering: pixelated; }
    #pc-pets .g-what span { color: #d5e3d0; }
    #pc-pets .p-call { grid-column: 1 / -1; flex-wrap: wrap; background: rgba(74,50,28,0.95); border-color: #f2c86a; }
    #pc-pets .p-call .g-what { flex: 1 1 150px; }
    #pc-pets .p-call form { display: flex; flex-wrap: wrap; gap: 6px; flex: 1 1 260px; }
    #pc-pets .p-call input { flex: 1 1 140px; min-width: 0; min-height: 38px; box-sizing: border-box; padding: 6px 10px; font: 600 16px Inter, sans-serif; color: #2b1a08; background: #fdf3da; border: 2px solid #6b4a28; border-radius: 5px; }
    #pc-pets .p-call .g-use { min-height: 38px; }
    #pc-pets .p-mine { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    #pc-pets .p-mine .g-item { flex-wrap: wrap; }
    #pc-pets .p-mine .g-what { flex: 1 1 120px; }
    #pc-pets .p-does { display: flex; flex-wrap: wrap; gap: 5px; flex: 1 1 100%; }
    #pc-pets .p-does .g-use { min-height: 34px; }
    #pc-pets .l-note { margin: 8px 2px; color: #dbe9d8; font-size: 0.88rem; }
    @media (max-width: 640px) { #pc-pets .p-mine { grid-template-columns: 1fr; } }
    @media (max-width: 640px) { #pc-storage :is(.h-two, .s-sizes) { grid-template-columns: 1fr; } }
    #pc-home .l-go { min-height: 40px; padding: 8px 18px; font: 800 0.95rem Inter, sans-serif; color: #2b1a08; background: #f0c869; border: 1px solid #1d100a; border-radius: 6px; cursor: pointer; }
    @media (max-width: 640px) { #pc-home .h-two { grid-template-columns: 1fr; } #pc-land .l-own { flex-wrap: wrap; } #pc-land .l-own .g-what { flex: 1 1 55%; } #pc-land .l-own .l-does { flex: 1 1 100%; display: grid; grid-template-columns: 1fr 1fr; } }
    /* The bank's board: brass on green, like the front of its counter. */
    #pc-bank { position: fixed; inset: 0; z-index: 60; display: none; align-items: center; justify-content: center; padding: 14px; background: rgba(10,14,12,0.55); }
    #pc-bank.open { display: flex; }
    #pc-bank .b-board { position: relative; width: min(640px, 100%); max-height: calc(100dvh - 28px); display: flex; flex-direction: column; box-sizing: border-box; color: #f3ecd8;
      background: #17402f; border: 10px solid #5b3a22; border-radius: 6px; box-shadow: 0 0 0 3px #1d120a, inset 0 0 0 2px #d8ab4c, 0 18px 50px rgba(0,0,0,0.55);
      font: 0.9rem/1.4 Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    #pc-bank .b-head { flex: none; padding: 14px 52px 10px; text-align: center; }
    #pc-bank .b-head b { display: block; font: 800 1.35rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; letter-spacing: 0.08em; color: #f2cf7a; }
    #pc-bank .b-head span { color: #d9e6d6; }
    #pc-bank .b-close { position: absolute; top: 6px; right: 6px; width: 40px; height: 40px; background: none; border: 0; color: #f3ecd8; font-size: 1.6rem; line-height: 1; cursor: pointer; }
    #pc-bank .b-body { min-height: 0; overflow-y: auto; padding: 2px 16px 8px; }
    #pc-bank .b-two { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
    #pc-bank .b-card { display: flex; flex-direction: column; box-sizing: border-box; min-width: 0; padding: 12px 14px 14px; color: #2c2417; background: #f6edd3; border: 1px solid #0d2a1e; border-radius: 4px; }
    #pc-bank h3 { margin: 0; font: 800 0.95rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; color: #17402f; }
    #pc-bank .b-sum { margin: 2px 0; font: 800 1.7rem/1.2 Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; font-variant-numeric: tabular-nums; }
    #pc-bank .b-sum small { font-size: 0.85rem; font-weight: 700; }
    #pc-bank .b-why { flex: 1; margin: 0 0 10px; font-size: 0.82rem; color: #5d5038; }
    #pc-bank .b-why.late { color: #a3271a; font-weight: 700; }
    #pc-bank input { box-sizing: border-box; width: 100%; height: 40px; padding: 0 10px; font: 700 1rem Inter, sans-serif; color: #2c2417; background: #fffaf0; border: 1px solid #a28f63; border-radius: 4px; }
    #pc-bank .b-btns { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-top: 6px; }
    #pc-bank .b-btns button { min-height: 40px; padding: 6px 8px; font: 700 0.84rem Inter, sans-serif; color: #fdf6e0; background: #1f5a41; border: 1px solid #0d2a1e; border-radius: 4px; cursor: pointer; }
    #pc-bank .b-btns button:hover { background: #2a7254; }
    #pc-bank .b-btns button.alt { color: #2c2417; background: #e5cf96; }
    #pc-bank .b-btns button.alt:hover { background: #efdcaa; }
    #pc-bank .b-btns button.wide { grid-column: 1 / -1; }
    #pc-bank .b-btns button[aria-disabled="true"] { opacity: 0.45; cursor: default; }
    #pc-bank button:focus-visible, #pc-bank input:focus-visible { outline: 2px solid #f2cf7a; outline-offset: 1px; }
    #pc-bank .b-book { margin-top: 12px; padding: 10px 14px; color: #2c2417; background: #f6edd3; border: 1px solid #0d2a1e; border-radius: 4px; }
    #pc-bank .b-book table { width: 100%; border-collapse: collapse; font-size: 0.84rem; }
    #pc-bank .b-book td { padding: 3px 0; border-top: 1px solid #ddcfa6; }
    #pc-bank .b-book td:last-child { text-align: right; font-weight: 700; font-variant-numeric: tabular-nums; }
    #pc-bank .b-book tr:first-child td { border-top: 0; }
    #pc-bank .b-board.busy button { cursor: progress; }
    #pc-bank .b-foot { flex: none; min-height: 2.8em; margin: 0 16px; padding: 8px 0 10px; text-align: center; }
    #pc-bank .b-foot.ok { color: #f2cf7a; }
    #pc-bank .b-foot.no { color: #ffb7a8; }
    @media (max-width: 560px) { #pc-bank .b-two { grid-template-columns: 1fr; } #pc-bank .b-board { border-width: 7px; } #pc-bank .b-body { padding: 2px 10px 8px; } #pc-bank .b-head { padding: 10px 46px 8px; } #pc-bank .b-sum { font-size: 1.45rem; } }
    /* The casinos' games: gold on burgundy, with a green felt table in the middle. */
    #pc-casino { position: fixed; inset: 0; z-index: 60; display: none; align-items: center; justify-content: center; padding: 14px; background: rgba(14,6,10,0.55); }
    #pc-casino.open { display: flex; }
    #pc-casino .c-board { position: relative; width: min(720px, 100%); max-height: calc(100dvh - 28px); display: flex; flex-direction: column; box-sizing: border-box; color: #fbeccb;
      background: #5a1626; border: 10px solid #c9973a; border-radius: 6px; box-shadow: 0 0 0 3px #2b0a12, inset 0 0 0 2px #2b0a12, 0 18px 50px rgba(0,0,0,0.55); font: 0.88rem/1.4 Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; }
    #pc-casino .c-head { flex: none; padding: 12px 52px 8px; text-align: center; }
    #pc-casino .c-head b { display: block; font: 800 1.35rem Rockwell, "Rockwell Nova", "Roboto Slab", Georgia, serif; letter-spacing: 0.07em; color: #ffd873; }
    #pc-casino .c-close { position: absolute; top: 6px; right: 6px; width: 40px; height: 40px; background: none; border: 0; color: #fbeccb; font-size: 1.6rem; line-height: 1; cursor: pointer; }
    #pc-casino button { font-family: inherit; cursor: pointer; }
    #pc-casino button:focus-visible, #pc-casino input:focus-visible { outline: 2px solid #ffd873; outline-offset: 1px; }
    #pc-casino .c-tabs { flex: none; display: flex; gap: 4px; padding: 0 14px; overflow-x: auto; scrollbar-width: none; }
    #pc-casino .c-tabs button { flex: 1 0 auto; min-height: 38px; padding: 6px 10px; font-size: 0.82rem; font-weight: 700; color: #f3d9a4; background: #3d0d19; border: 1px solid #2b0a12; border-bottom: 0; border-radius: 6px 6px 0 0; }
    #pc-casino .c-tabs button[aria-pressed="true"] { color: #fff6df; background: #14533a; }
    #pc-casino .c-body { min-height: 0; overflow-y: auto; margin: 0 14px; padding: 14px; background: #14533a; border: 1px solid #2b0a12; border-radius: 0 0 6px 6px; }
    #pc-casino .c-stage { display: flex; align-items: center; justify-content: center; gap: 22px; min-height: 112px; margin-bottom: 12px; }
    #pc-casino .c-came { font-size: 1.15rem; font-weight: 800; font-variant-numeric: tabular-nums; color: #cfe3d4; white-space: nowrap; }
    #pc-casino .c-came.up { color: #ffd873; }
    #pc-casino .c-reels { display: flex; gap: 6px; padding: 10px; background: #c9973a; border: 2px solid #2b0a12; border-radius: 8px; }
    #pc-casino .c-reel { display: grid; place-items: center; width: 76px; height: 76px; background: #fdf6e3; border: 2px solid #2b0a12; border-radius: 4px; }
    #pc-casino .c-pocket { display: grid; place-items: center; width: 92px; height: 92px; font-size: 2.2rem; font-weight: 800; color: #fff; background: #0d3a28; border: 6px solid #c9973a; border-radius: 50%; font-variant-numeric: tabular-nums; }
    #pc-casino .red { --pk: #b5202c; } #pc-casino .black { --pk: #1d1d20; } #pc-casino .green { --pk: #1d8a4e; }
    #pc-casino .c-pocket.red, #pc-casino .c-pocket.black, #pc-casino .c-pocket.green { background: var(--pk); }
    #pc-casino .c-throws { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px 14px; }
    #pc-casino .c-throws > span { display: inline-flex; align-items: center; gap: 5px; }
    #pc-casino .c-throws em { min-width: 1.3em; font-style: normal; font-weight: 800; }
    #pc-casino .c-die { display: grid; grid-template: repeat(3, 1fr) / repeat(3, 1fr); width: 42px; height: 42px; padding: 6px; box-sizing: border-box; background: #fdf6e3; border: 1px solid #2b0a12; border-radius: 7px; }
    #pc-casino .c-die i { place-self: center; width: 7px; height: 7px; background: #7d1424; border-radius: 50%; }
    #pc-casino .d1 i { grid-area: 2 / 2; }
    #pc-casino .d2 i:nth-child(1), #pc-casino .d3 i:nth-child(1), #pc-casino .d4 i:nth-child(1), #pc-casino .d5 i:nth-child(1), #pc-casino .d6 i:nth-child(1) { grid-area: 1 / 1; }
    #pc-casino .d2 i:nth-child(2), #pc-casino .d3 i:nth-child(2), #pc-casino .d4 i:nth-child(2), #pc-casino .d5 i:nth-child(2), #pc-casino .d6 i:nth-child(2) { grid-area: 3 / 3; }
    #pc-casino .d3 i:nth-child(3), #pc-casino .d5 i:nth-child(5) { grid-area: 2 / 2; }
    #pc-casino .d4 i:nth-child(3), #pc-casino .d5 i:nth-child(3), #pc-casino .d6 i:nth-child(3) { grid-area: 1 / 3; }
    #pc-casino .d4 i:nth-child(4), #pc-casino .d5 i:nth-child(4), #pc-casino .d6 i:nth-child(4) { grid-area: 3 / 1; }
    #pc-casino .d6 i:nth-child(5) { grid-area: 2 / 1; } #pc-casino .d6 i:nth-child(6) { grid-area: 2 / 3; }
    #pc-casino .c-wheel { position: relative; width: 132px; height: 132px; }
    #pc-casino .c-wheel .disc { position: absolute; inset: 0; border: 5px solid #c9973a; border-radius: 50%; }
    #pc-casino .c-wheel::after { content: ""; position: absolute; left: 50%; top: -5px; transform: translateX(-50%); border: 9px solid transparent; border-top: 16px solid #fff6df; }
    #pc-casino .c-wheel b { position: absolute; inset: 40px; display: grid; place-items: center; font-size: 0.95rem; color: #fff6df; background: #3d0d19; border: 3px solid #c9973a; border-radius: 50%; }
    #pc-casino .c-felt { max-width: 46em; text-align: center; color: #e3f0e2; }
    #pc-casino .c-hand { display: flex; align-items: center; gap: 12px; margin: 4px 0; text-align: left; }
    #pc-casino .c-hand > span { flex: none; width: 116px; font-weight: 700; overflow-wrap: anywhere; }
    #pc-casino .c-hand > div { display: flex; flex-wrap: wrap; gap: 5px; }
    #pc-casino .c-card { display: flex; flex-direction: column; align-items: center; justify-content: center; width: 42px; height: 58px; line-height: 1.05; color: #1d1d20; background: #fffaf0; border: 1px solid #2b0a12; border-radius: 5px; }
    #pc-casino .c-card b { font-size: 1.05rem; } #pc-casino .c-card i { font-style: normal; font-size: 1.25rem; }
    #pc-casino .c-card.red { color: #b5202c; }
    #pc-casino .c-card.back { background: repeating-linear-gradient(45deg, #7d1424 0 5px, #9c2a3a 5px 10px); border: 3px solid #fffaf0; box-shadow: 0 0 0 1px #2b0a12; box-sizing: border-box; }
    #pc-casino .c-sides { display: grid; grid-template-columns: repeat(6, 1fr); gap: 5px; margin-bottom: 5px; }
    #pc-casino .c-sides.three { grid-template-columns: repeat(3, 1fr); } #pc-casino .c-sides.two { grid-template-columns: repeat(2, 1fr); } #pc-casino .c-sides.wheel { grid-template-columns: repeat(4, 1fr); }
    #pc-casino #c-picks button { min-height: 38px; padding: 4px 6px; font-size: 0.85rem; font-weight: 700; color: #fff6df; background: var(--pk, #0d3a28); border: 1px solid rgba(255,246,223,0.35); border-radius: 4px; }
    #pc-casino #c-picks button small { display: block; font-weight: 500; font-size: 0.76rem; color: #d3e4d2; }
    #pc-casino #c-picks button i { display: inline-block; width: 11px; height: 11px; margin-right: 6px; border: 1px solid #2b0a12; border-radius: 50%; }
    #pc-casino #c-picks button:hover { border-color: #ffd873; }
    #pc-casino #c-picks button[aria-pressed="true"] { border-color: #ffd873; box-shadow: 0 0 0 2px #ffd873; }
    #pc-casino .c-nums { display: flex; gap: 4px; }
    #pc-casino .c-nums .z { display: grid; gap: 4px; width: 44px; }
    #pc-casino .c-nums .n { flex: 1; display: grid; grid-template-columns: repeat(12, 1fr); gap: 4px; }
    #pc-casino #c-picks .c-nums button { min-height: 32px; padding: 2px 0; font-variant-numeric: tabular-nums; }
    #pc-casino .c-stake { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
    #pc-casino .c-stake label { font-weight: 700; }
    #pc-casino input { box-sizing: border-box; width: 118px; height: 42px; padding: 0 10px; font: 700 1.05rem Inter, sans-serif; color: #2c1a10; background: #fffaf0; border: 1px solid #2b0a12; border-radius: 4px; }
    #pc-casino .c-money { display: flex; }
    #pc-casino .c-money button { display: inline-flex; align-items: center; gap: 5px; min-height: 42px; padding: 4px 11px; font-weight: 700; color: #e3f0e2; background: #0d3a28; border: 1px solid #2b0a12; }
    #pc-casino .c-money button:first-child { border-radius: 4px 0 0 4px; } #pc-casino .c-money button:last-child { border-radius: 0 4px 4px 0; border-left: 0; }
    #pc-casino .c-money button[aria-pressed="true"] { color: #2c1a10; background: #f3dca6; }
    #pc-casino .c-chips { display: flex; flex-wrap: wrap; gap: 5px; }
    #pc-casino .c-chips button { min-width: 46px; height: 42px; padding: 0 5px; font-weight: 800; color: #fff6df; background: #7d1424; border: 3px dashed #f3dca6; border-radius: 21px; }
    #pc-casino .c-go { flex: 1 1 100%; display: flex; gap: 8px; }
    #pc-casino .c-go button { flex: 1; min-height: 46px; padding: 6px 10px; font-size: 0.95rem; font-weight: 800; color: #fff6df; background: #7d1424; border: 1px solid #2b0a12; border-radius: 5px; }
    #pc-casino .c-go button.main { color: #2c1a10; background: #ffd05c; }
    #pc-casino .c-go button:hover { filter: brightness(1.08); }
    #pc-casino button[aria-disabled="true"] { opacity: 0.5; cursor: default; filter: none !important; }
    #pc-casino .c-stake.dealt > :not(.c-go) { display: none; }
    #pc-casino .c-odds { margin-top: 12px; font-size: 0.82rem; color: #d3e4d2; }
    #pc-casino .c-pays { display: flex; flex-wrap: wrap; gap: 3px 16px; margin-bottom: 4px; }
    #pc-casino .c-pays span { display: inline-flex; align-items: center; gap: 5px; }
    #pc-casino .c-odds .edge { color: #fff6df; }
    #pc-casino .c-home { margin-top: 8px; padding: 8px 12px; font-weight: 700; color: #fff6df; background: #0d3a28; border: 1px solid rgba(255,246,223,0.35); border-radius: 5px; }
    #pc-casino .c-board.busy button { cursor: progress; }
    #pc-casino .c-foot { flex: none; min-height: 3.2em; margin: 0 16px; padding: 8px 0 10px; text-align: center; box-sizing: content-box; }
    #pc-casino .c-foot.ok { color: #ffd873; } #pc-casino .c-foot.no { color: #ffc0b3; }
    @media (max-width: 560px) { #pc-casino { padding: 6px; } #pc-casino .c-board { border-width: 6px; max-height: calc(100dvh - 12px); } #pc-casino .c-head { padding: 8px 46px 6px; } #pc-casino .c-head b { font-size: 1.05rem; } #pc-casino .c-tabs { padding: 0 6px; } #pc-casino .c-body { margin: 0 6px; padding: 10px; }
      #pc-casino .c-stage { min-height: 92px; gap: 14px; } #pc-casino .c-reel { width: 64px; height: 64px; } #pc-casino .c-sides { grid-template-columns: repeat(3, 1fr); } #pc-casino .c-sides.wheel { grid-template-columns: repeat(3, 1fr); } #pc-casino .c-nums .n { grid-template-columns: repeat(6, 1fr); } #pc-casino .c-hand > span { width: 84px; } #pc-casino .c-card { width: 36px; height: 50px; } }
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
    #pc-notebook .tabs { position: absolute; right: -40px; top: 34px; bottom: 20px; display: flex; flex-direction: column; gap: 6px; z-index: 1; }
    #pc-notebook .tab { width: 44px; flex: 0 1 84px; min-height: 0; border: 0; border-radius: 0 8px 8px 0; cursor: pointer; writing-mode: vertical-rl;
      font: 700 0.74rem Inter, sans-serif; color: #2b2a26; padding: 0; box-shadow: 2px 2px 0 rgba(0,0,0,0.25); opacity: 0.82; }
    #pc-notebook .tab.on { opacity: 1; transform: translateX(4px); }
    #pc-notebook .tab[data-tab=inventory] { background: #f2c94c; }
    #pc-notebook .tab[data-tab=stats] { background: #8fd18a; }
    #pc-notebook .tab[data-tab=quests] { background: #8cc2f0; }
    #pc-notebook .tab[data-tab=map] { background: #e8a0c8; }
    #pc-notebook .tab[data-tab=journal] { background: #e9a66b; }
    #pc-notebook .met { display: flex; gap: 14px; margin-top: 28px; }
    #pc-notebook .met .face { flex: 0 0 auto; align-self: flex-start; width: 62px; height: 74px; box-sizing: border-box; padding: 4px 4px 12px; background: #fffdf5; border: 1px solid #d8cdb0;
      box-shadow: 1px 2px 4px rgba(60,40,10,0.35); transform: rotate(-2.5deg); }
    #pc-notebook .met:nth-of-type(even) .face { transform: rotate(2deg); }
    #pc-notebook .met .face span { display: block; width: 100%; height: 100%; overflow: hidden; background: #b9d3c0; }
    #pc-notebook .met .face img { display: block; width: 100%; height: 100%; object-fit: contain; object-position: center bottom; image-rendering: pixelated; }
    #pc-notebook .met .who { flex: 1; min-width: 0; }
    #pc-notebook .met .nm { font-weight: 700; font-size: 1.08rem; color: #3a3326; }
    #pc-notebook .met .at { font-size: 0.82rem; color: #8a6a3c; margin-left: 8px; font-weight: 400; }
    #pc-notebook .met ul { margin: 0; padding: 0; list-style: none; }
    #pc-notebook .met li { padding-left: 10px; text-indent: -10px; }
    #pc-notebook .met li::before { content: "- "; color: #b5553f; }
    #pc-notebook .met li.more { color: #8a8273; }
    #pc-notebook .tab[data-tab=friends] { background: #b9a7ea; }
    #pc-notebook .tab .new { display: inline-block; min-width: 15px; padding: 1px 0; margin-block-start: 5px; border-radius: 8px; background: #b3402e; color: #fff; font-size: 0.66rem; writing-mode: horizontal-tb; text-align: center; }
    #pc-notebook .pal { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; padding: 6px 0; }
    #pc-notebook .pal .face { flex: 0 0 auto; width: 40px; height: 40px; border-radius: 6px; border: 1px solid #b7a67e; background: #b9d3c0; overflow: hidden; display: grid; place-items: center; font: 800 1rem Inter, sans-serif; color: #3a5540; }
    #pc-notebook .pal .face img { width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
    #pc-notebook .pal .who { flex: 1 1 100px; min-width: 100px; line-height: 20px; }
    #pc-notebook .pal .nm { font-weight: 700; overflow-wrap: anywhere; }
    #pc-notebook .pal .sub { font-size: 0.8rem; color: #6b6458; }
    #pc-notebook .pal .acts { display: flex; gap: 6px; margin-left: auto; }
    #pc-notebook .pal button { cursor: pointer; border: 1px solid #8a7a5c; border-radius: 6px; padding: 5px 10px; background: #fffaf0; color: #4a3a22; font: 700 0.76rem Inter, sans-serif; }
    #pc-notebook .pal button:hover { background: #fff1c9; border-color: #b08a3a; }
    #pc-notebook .pal button.yes { background: #4f8f4a; border-color: #35692f; color: #fff; }
    #pc-notebook .pal button.yes:hover { background: #5ca356; }
    #pc-notebook .roll { margin: 4px 0 6px; padding: 0; list-style: none; font-size: 0.84rem; line-height: 21px; color: #5c564b; }
    #pc-notebook .roll li { display: flex; gap: 8px; }
    #pc-notebook .roll li i { flex: 0 0 auto; width: 14px; font-style: normal; font-weight: 800; color: #6b5a3c; }
    #pc-notebook .roll li.met-one { color: #8a8273; text-decoration: line-through; }
    #pc-notebook .roll li.met-one i { color: #2f7d32; }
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
    #pc-notebook .qkind { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; }
    #pc-notebook .qkind .n { font-weight: 400; font-size: 0.76rem; color: #6b6458; }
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
    #pc-notebook .slots.gear { grid-template-columns: repeat(8, 56px); }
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
    @media (max-width: 560px) {
      #pc-notebook .slots.gear, #pc-notebook .slots.pack { grid-template-columns: repeat(4, 56px); }
      #pc-notebook .slots.gear { row-gap: 20px; }
    }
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
    #pc-hud-pop { position: fixed; top: 68px; left: 50%; transform: translateX(-50%); z-index: 56; width: min(480px, calc(100vw - 24px));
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
    /* Centred, and narrow enough to clear the chat in the top-left corner. */
    #pc-hud { left: 50%; gap: 6px; }
    #pc-hud .xp { min-width: 100px; }
    /* Their health, over the experience: empty, and it's the hospital. */
    #pc-hud .bars { display: flex; flex-direction: column; gap: 4px; min-width: 118px; }
    .pc-hp { display: flex; align-items: center; gap: 5px; }
    .pc-hp svg { flex: none; filter: drop-shadow(0 1px 0 #2e140a); }
    .pc-hp .bar { flex: 1; min-width: 34px; height: 10px; box-sizing: border-box; background: #2a1209; border: 1px solid #1c0b04; border-radius: 5px; overflow: hidden;
      box-shadow: inset 0 1px 2px rgba(0,0,0,0.6), 0 1px 0 rgba(255, 210, 160, 0.15); }
    .pc-hp .bar i { display: block; height: 100%; border-radius: 0 3px 3px 0; background: linear-gradient(180deg, #ee7a5e 0%, #cf3f2c 50%, #97231a 100%); transition: width 500ms ease; }
    .pc-hp .t { font: 700 0.74rem Georgia, "Iowan Old Style", serif; color: #fbecc8; text-shadow: 0 1px 0 #2e140a; font-variant-numeric: tabular-nums; white-space: nowrap; }
    .pc-hp.low svg { animation: pcHeart 0.9s ease-in-out infinite; }
    .pc-hp.low .t { color: #ffb8a3; }
    @keyframes pcHeart { 50% { transform: scale(1.28); } }
    @media (prefers-reduced-motion: reduce) { .pc-hp.low svg { animation: none; } .pc-hp .bar i { transition: none; } }
    #pc-hud-tab .pc-hp .bar { width: 40px; height: 8px; }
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
    #pc-scene button:focus-visible { outline: 2px solid #ffd98a; outline-offset: 2px; }
    #pc-scene { position: fixed; left: 50%; bottom: 18px; transform: translateX(-50%); z-index: 62; display: none; box-sizing: border-box; width: min(720px, calc(100vw - 20px));
      padding: 9px 13px 12px; border: 2px solid #2e140a; border-radius: 11px; color: #f6e7c8; background-color: #6e321d; cursor: pointer;
      background-image: repeating-linear-gradient(0deg, rgba(255,214,170,0.05) 0 2px, rgba(0,0,0,0) 2px 5px, rgba(30,10,4,0.10) 5px 6px, rgba(0,0,0,0) 6px 9px),
        linear-gradient(180deg, #8a4527 0%, #74361f 45%, #5c2915 100%);
      box-shadow: inset 0 1px 0 rgba(255,205,160,0.28), inset 0 -2px 0 rgba(30,10,4,0.45), 0 12px 34px rgba(0,0,0,0.65); }
    #pc-scene.open { display: block; animation: pcs-in 0.2s ease-out; }
    @keyframes pcs-in { from { opacity: 0; } to { opacity: 1; } }
    #pc-scene .s-head { display: flex; justify-content: space-between; gap: 10px; margin-bottom: 8px; font: italic 0.82rem Georgia, "Iowan Old Style", serif; color: #e3c79a; }
    #pc-scene .s-row { display: flex; gap: 12px; align-items: stretch; }
    #pc-scene .s-row.you { flex-direction: row-reverse; }
    #pc-scene .s-face { flex: none; width: 92px; height: 92px; box-sizing: border-box; border: 3px solid #a56b35; border-radius: 7px; background: #1f0e07; overflow: hidden;
      display: grid; place-items: center; font: 700 2.2rem Georgia, serif; color: #e3c79a; }
    #pc-scene .s-face img { width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
    #pc-scene .s-say { flex: 1; min-width: 0; min-height: 92px; box-sizing: border-box; padding: 10px 14px 12px; border: 1px solid #1c0b04; border-radius: 9px; background: #f4ead2; color: #33241a;
      font: 1rem/1.5 Georgia, "Iowan Old Style", serif; overflow-wrap: anywhere; }
    #pc-scene .s-say b { display: block; margin-bottom: 2px; font-size: 0.92rem; color: #7d3a1c; }
    #pc-scene .s-say.seen { font-style: italic; }
    #pc-scene .s-say em { display: block; margin-top: 8px; font: 700 0.9rem Georgia, "Iowan Old Style", serif; color: #7a5210; }
    #pc-scene .s-foot { display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px; }
    #pc-scene button { cursor: pointer; min-width: 84px; padding: 7px 16px; border: 1px solid #2e140a; border-radius: 7px; font: 700 0.9rem Georgia, "Iowan Old Style", serif; box-shadow: inset 0 1px 0 rgba(255,255,255,0.3), 0 2px 0 #2e140a; }
    #pc-scene .s-next { color: #2e1a08; background: linear-gradient(180deg, #ffdf8a 0%, #f2c94c 55%, #d9a52c 100%); }
    #pc-scene .s-skip { color: #fbecc8; background: linear-gradient(180deg, #a3603a, #723c21); }
    @media (max-width: 640px) {
      #pc-scene { bottom: 8px; padding: 8px 10px 10px; }
      #pc-scene .s-face { width: 62px; height: 62px; }
      #pc-scene .s-say { font-size: 0.95rem; padding: 8px 11px 10px; }
      #pc-scene button { padding: 10px 18px; }
    }
    #pc-notebook .quest .told { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; margin-top: 5px; font-size: 0.76rem; color: #6b6458; }
    #pc-notebook .quest .again { cursor: pointer; border: 1px solid #8a7a5c; border-radius: 6px; padding: 3px 9px; background: #fffaf0; color: #4a3a22; font: 700 0.72rem Inter, sans-serif; }
    #pc-notebook .quest .again:hover { background: #fff1c9; border-color: #b08a3a; }
    #pc-notebook .quest .qmain { flex: 1; }
    .pc-toast { position: fixed; left: 50%; top: 64px; width: max-content; max-width: min(640px, calc(100vw - 24px)); box-sizing: border-box; transform: translateX(-50%); z-index: 70; background: #f6efd9; color: #2b2a26;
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
        width: calc(100vw - 58px);
        margin-right: 38px;
        height: min(86dvh, 620px);
      }
      #pc-notebook .book:not(.wide) .body { padding: 4px 12px 22px 54px; }
      #pc-notebook .met { gap: 10px; }
      #pc-notebook .met .at { display: block; margin-left: 0; line-height: 22px; }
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
  // (The chat goes under the bar where there isn't room beside it, whatever size that comes to.)
  if (window.ResizeObserver) for (const el of [hud, hudTab]) new ResizeObserver(() => placeChat()).observe(el);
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
  const gunsEl = document.createElement("div");
  gunsEl.id = "pc-guns";
  document.body.appendChild(gunsEl);
  const carsEl = document.createElement("div");
  carsEl.id = "pc-cars";
  document.body.appendChild(carsEl);
  const grocerEl = document.createElement("div");
  grocerEl.id = "pc-grocer";
  document.body.appendChild(grocerEl);
  const auctionEl = document.createElement("div");
  auctionEl.id = "pc-auction";
  document.body.appendChild(auctionEl);
  const landEl = document.createElement("div");
  landEl.id = "pc-land";
  document.body.appendChild(landEl);
  const storageEl = document.createElement("div");
  storageEl.id = "pc-storage";
  document.body.appendChild(storageEl);
  const petsEl = document.createElement("div");
  petsEl.id = "pc-pets";
  document.body.appendChild(petsEl);
  const musicEl = document.createElement("div");
  musicEl.id = "pc-music";
  document.body.appendChild(musicEl);
  const homeEl = document.createElement("div");
  homeEl.id = "pc-home";
  document.body.appendChild(homeEl);
  const bankEl = document.createElement("div");
  bankEl.id = "pc-bank";
  document.body.appendChild(bankEl);
  const casinoEl = document.createElement("div");
  casinoEl.id = "pc-casino";
  document.body.appendChild(casinoEl);
  const notebook = document.createElement("div");
  notebook.id = "pc-notebook";
  notebook.setAttribute("role", "dialog");
  notebook.setAttribute("aria-modal", "true");
  document.body.appendChild(notebook);
  for (const el of [hud, menuEl, gunsEl, carsEl, grocerEl, auctionEl, landEl, homeEl, storageEl, petsEl, musicEl, bankEl, casinoEl, notebook]) {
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
    sceneSeen = null;
    if (scene) closeScene();
    portraitBroken = "";
    buildTalk(active);
    renderHud();
    syncChat();
    sendLock();
    refreshActive();
  }

  // ── The inspector: whoever's been clicked on (the game says who, and what's to go on it: `inspect.rs`) ──
  const look = document.createElement("div");
  look.id = "pc-look";
  look.setAttribute("role", "region");
  look.setAttribute("aria-label", "Who you're looking at");
  document.body.appendChild(look);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) {
    look.addEventListener(ev, (e) => e.stopPropagation());
  }
  for (const ev of ["touchstart", "touchmove", "touchend"]) {
    look.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  }
  const lookDo = (cmd) => (window.__wbLookQueue = window.__wbLookQueue || []).push(cmd);
  let looked = null; // what's on it now
  let lookPick = null; // the thing of theirs that's been clicked on, by its name

  const lookHealth = (it) => {
    const part = Math.max(0, Math.min(1, it.max_hp > 0 ? it.hp / it.max_hp : 0));
    return `<div class="l-hp"><span>Health</span><span class="bar"><i class="${part < 0.35 ? "low" : ""}" style="width:${Math.round(part * 100)}%"></i></span><span>${Math.round(it.hp)}</span></div>`;
  };
  const lookRows = (rows) => rows.map(([k, v]) => `<div class="l-row"><span>${escapeHtml(k)}</span><span>${escapeHtml(v)}</span></div>`).join("");

  function lookThings(w) {
    if (!w.things.length) return "";
    const picked = w.things.find((t) => t.name === lookPick) || w.things.find((t) => t.id && t.id === w.holds);
    const slot = (t) => {
      const tag = t.id && t.id === w.holds ? "In hand" : t.worn ? "On" : "";
      return `<button class="l-slot${t === picked ? " on" : ""}" data-thing="${escapeHtml(t.name)}" aria-label="${escapeHtml(t.name)}"${t.colour ? ` style="--edge:${escapeHtml(t.colour)}"` : ""}>
        <img src="${escapeHtml(t.icon)}" alt="">${tag ? `<span class="in">${tag}</span>` : ""}${t.qty > 1 ? `<span class="n">${t.qty}</span>` : ""}</button>`;
    };
    let about = "";
    if (picked) {
      const held = picked.id && picked.id === w.holds;
      const rarity = picked.rarity && !picked.name.toLowerCase().startsWith(picked.rarity.toLowerCase() + " ") ? ` (${picked.rarity})` : "";
      about = `<div class="l-pick"${picked.colour ? ` style="--edge:${escapeHtml(picked.colour)}"` : ""}><b>${escapeHtml(picked.name + rarity)}</b>${escapeHtml(picked.note)}
        ${picked.id ? `<div><button class="l-btn" data-look="${held ? "stow" : `hold:${picked.id}`}">${held ? "Put it away" : "Hold it"}</button></div>` : ""}</div>`;
    }
    return `<div><h3>Carrying</h3><div class="l-slots">${w.things.map(slot).join("")}</div>${about}</div>`;
  }

  function lookPerson(w) {
    const face = window.__wbLookFace && window.__wbLookFace.id === w.id ? window.__wbLookFace.url : "";
    const kind = [w.kind, w.traits].filter(Boolean).join(", ");
    return `<div class="l-top">${face ? `<img class="l-face" src="${escapeHtml(face)}" alt="">` : ""}
        <div class="l-side"><div class="l-kind">${escapeHtml(kind)}</div><div class="l-at">${escapeHtml(w.at)}</div><div class="l-do">${escapeHtml(w.doing)}</div>
        ${w.pet ? `<div class="l-do">With ${escapeHtml(w.pet)}</div>` : ""}</div></div>
      ${lookHealth(w)}
      ${w.beaten ? lookRows([["Beaten in a fight", String(w.beaten)]]) : ""}
      ${w.about ? `<div class="l-about">${escapeHtml(w.about)}</div>` : ""}
      ${w.said ? `<div class="l-said"><b>Last said</b>${escapeHtml(w.said)}</div>` : ""}
      ${lookThings(w)}`;
  }

  function lookPlace(p, who, titled) {
    const others = p.people.filter((u) => !who || u.id !== who.id);
    const people = others.map((u) => `<button class="l-who" data-look="unit:${u.id}"><b>${escapeHtml(u.name)}</b>${escapeHtml(u.doing)}</button>`).join("");
    const nobody = p.staff ? `${p.staff} staff, and no visitors.` : "Nobody's in.";
    // (Whoever's on the board already isn't said to be there again.)
    const heading = titled ? "Who's in" : others.length < p.people.length ? "Also here" : `In ${escapeHtml(p.name)}`;
    const list = others.length ? `<div><h3>${heading}</h3>${people}</div>` : p.people.length ? "" : `<div class="l-about">${nobody}</div>`;
    const whose = p.owner ? `<div class="l-about">${escapeHtml(p.owner)}'s house${p.locked ? ", and it's locked" : ""}.</div>` : "";
    return `${whose}${list}<button class="l-btn l-out" data-look="outside">Back outside</button>`;
  }

  function renderLook() {
    let v = null;
    try { v = window.__wbLook ? JSON.parse(window.__wbLook) : null; } catch {}
    look.classList.toggle("on", !!v);
    if (!v) { looked = null; lookPick = null; look.innerHTML = ""; return; }
    const { who, dragon, place, realm, ground } = v;
    const id = who ? `u${who.id}` : dragon ? `d${dragon.name}` : place ? `p${place.name}` : "g";
    const same = looked === id;
    if (!same) lookPick = null;
    looked = id;
    const title = who ? who.name : dragon ? dragon.name : place ? place.name : realm ? realm.name : ground.name;
    const parts = [];
    if (dragon) parts.push(`<div><div class="l-kind">${escapeHtml(dragon.kind)}</div><div class="l-at">${escapeHtml(dragon.doing)}</div></div>`, lookHealth(dragon), dragon.beaten ? lookRows([["Beaten in a fight", String(dragon.beaten)]]) : "");
    if (who) parts.push(lookPerson(who));
    if (place) parts.push(lookPlace(place, who, !who));
    if (realm) parts.push(`<div><h3>${who || dragon || place ? `The kingdom of ${escapeHtml(realm.name)}` : "Kingdom"}</h3>${lookRows([["Race", realm.kind], ...realm.rows])}</div>`);
    if (ground) {
      const rows = [...(realm ? [["Ground", ground.name]] : []), ...(ground.building ? [["Building", ground.building]] : []), ...(ground.left ? [["Left to gather", String(ground.left)]] : [])];
      parts.push(rows.length ? `<div>${lookRows(rows)}</div>` : `<div class="l-about">Nothing on it but the view.</div>`);
    }
    // Where it was scrolled to, and what had the keyboard, are kept when it's only been brought up to date.
    const at = same ? look.querySelector(".l-body")?.scrollTop || 0 : 0;
    const on = same && look.contains(document.activeElement) ? document.activeElement : null;
    const key = on && (on.dataset.thing ? `[data-thing="${CSS.escape(on.dataset.thing)}"]` : on.classList.contains("l-x") ? ".l-x" : on.classList.contains("l-btn") ? ".l-pick .l-btn, .l-out" : "");
    look.innerHTML = `<div class="l-head"><h2>${escapeHtml(title)}</h2><button class="l-x" data-look="close" aria-label="Close"><svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M2 2l8 8M10 2l-8 8"/></svg></button></div>
      <div class="l-body">${parts.join("")}</div>`;
    look.querySelector(".l-body").scrollTop = at;
    if (key) look.querySelector(key)?.focus({ preventScroll: true });
    placeLook();
  }
  // (Heard here rather than on the buttons, which are made again whenever something changes.)
  let lookPressed = null;
  const lookButton = (e) => e.target.closest?.("[data-look], [data-thing]");
  look.addEventListener("pointerdown", (e) => { const b = lookButton(e); lookPressed = b ? b.dataset.look || `thing:${b.dataset.thing}` : null; }, true);
  look.addEventListener("click", (e) => {
    const b = lookButton(e);
    const what = b ? b.dataset.look || `thing:${b.dataset.thing}` : e.target === look || e.target.closest?.(".l-body") ? lookPressed : null;
    lookPressed = null;
    if (!what) return;
    if (what.startsWith("thing:")) { lookPick = what.slice(6); renderLook(); look.querySelector(".l-pick")?.scrollIntoView({ block: "nearest" }); }
    else lookDo(what);
  });

  // Under the clock, on the right; or along the bottom on a phone, over the clock there and under the chat.
  function placeLook() {
    if (!look.classList.contains("on")) return;
    const tall = window.visualViewport ? window.visualViewport.height : window.innerHeight;
    const box = (id) => document.getElementById(id)?.getBoundingClientRect();
    const clockAt = box("pc-clock");
    if (window.innerWidth <= 640) {
      const foot = clockAt && clockAt.height ? tall - clockAt.top + 8 : 8;
      const chat = box("pc-talk");
      const over = chat && chat.height ? chat.bottom + 8 : 60;
      look.style.top = "auto";
      look.style.bottom = `${Math.round(foot)}px`;
      look.style.maxHeight = `${Math.max(150, Math.round(Math.min(tall * 0.44, tall - foot - over)))}px`;
      return;
    }
    const left = window.innerWidth - 14 - 316 - 8;
    let top = 12;
    for (const id of ["pc-hud", "pc-hud-tab", "pc-clock"]) {
      const r = box(id);
      if (r && r.height && r.right > left && r.top < tall / 2) top = Math.max(top, r.bottom + 10);
    }
    const foot = clockAt && clockAt.height && clockAt.top > tall / 2 ? tall - clockAt.top + 8 : 12;
    look.style.bottom = "auto";
    look.style.top = `${Math.round(top)}px`;
    look.style.maxHeight = `${Math.max(180, Math.round(tall - top - foot))}px`;
  }
  window.addEventListener("resize", placeLook);
  window.visualViewport?.addEventListener("resize", placeLook);
  if (window.ResizeObserver) for (const el of [hud, hudTab, talk]) new ResizeObserver(placeLook).observe(el);
  window.__wbLookNew = renderLook;
  renderLook();

  // ── The quest that's a story. Nothing on the page points the way or gets on with it: what there is to do is
  // in the notebook, in words, and the character's told to do it in the chat (or their AI is). ──
  const storyQuest = (c) => (c && (c.quests || []).find((q) => typeof q.step === "number")) || null;
  const questKind = (q) => (q.main ? "Main quest" : "Side quest");
  // Whether the world on screen is the one the character's in.
  function whereTheyAre() {
    const world = (activeSheet && activeSheet.at && activeSheet.at.world) || (active && active.world) || "";
    return (window.__wbCurrentServerId || getCurrentServerId() || "").toLowerCase() === String(world).toLowerCase();
  }

  // Tells the game how far along they are, for what there is of it to be seen where they're looking.
  function syncQuestWorld() {
    const main = active && !watching ? storyQuest(activeSheet) : null;
    window.__wbQuestStep = main && !main.done && whereTheyAre() ? main.step : null;
  }
  setInterval(syncQuestWorld, 1000);

  // ── What's said in the main quest: a redwood board along the bottom, a line at a time, with
  // whoever's saying it. It comes up when there's something new to hear, and from the notebook. ──
  const sceneEl = document.createElement("div");
  sceneEl.id = "pc-scene";
  sceneEl.setAttribute("role", "dialog");
  sceneEl.setAttribute("aria-live", "polite");
  document.body.appendChild(sceneEl);
  for (const ev of ["keydown", "keyup", "keypress", "wheel", "pointerdown", "mousedown", "click"]) sceneEl.addEventListener(ev, (e) => e.stopPropagation());
  for (const ev of ["touchstart", "touchmove", "touchend"]) sceneEl.addEventListener(ev, (e) => e.stopPropagation(), { passive: true });
  let scene = null, sceneAt = 0, sceneSince = 0;
  let sceneSeen = null; // { id, n }: how many of theirs have been seen
  const faces = {};
  const battleSprites = {};
  const battleSpriteRequested = {};
  window.__wbFaceGot = (name, url) => {
    faces[name] = url;
    if (scene) paintScene();
    if (typeof window.__wbBattleFaceUpdate === "function") window.__wbBattleFaceUpdate(name, url);
  };
  window.__wbSpriteGot = (name, url) => {
    if (!name || !url) return;
    battleSprites[name] = url;
    if (typeof window.__wbBattleSpriteUpdate === "function") window.__wbBattleSpriteUpdate(name, url);
  };

  function openScene(s) {
    if (!s || !s.lines || !s.lines.length) return;
    scene = s;
    sceneAt = 0;
    sceneSince = Date.now();
    for (const who of new Set(s.lines.map((l) => l.who))) if (who && who !== "you" && !faces[who]) (window.__wbFaceAsk = window.__wbFaceAsk || []).push(who);
    closeNotebook();
    sceneEl.classList.add("open");
    paintScene();
    sceneEl.querySelector(".s-next").focus({ preventScroll: true });
  }
  function closeScene() { scene = null; sceneEl.classList.remove("open"); sceneEl.innerHTML = ""; }
  function paintScene() {
    const l = scene.lines[sceneAt], last = sceneAt === scene.lines.length - 1;
    const you = l.who === "you";
    const name = you ? (active && active.name) || "You" : l.who;
    const pic = you ? (activeSheet && activeSheet.portrait_at ? portraitUrl(activeSheet) : "") : faces[l.who] || "";
    const face = l.who ? `<div class="s-face">${pic ? `<img src="${escapeHtml(pic)}" alt="">` : escapeHtml(name.charAt(0).toUpperCase())}</div>` : "";
    const had = sceneEl.contains(document.activeElement);
    sceneEl.setAttribute("aria-label", scene.title);
    sceneEl.innerHTML = `<div class="s-head"><span>${escapeHtml(scene.title)}</span><span class="s-n">${sceneAt + 1} of ${scene.lines.length}</span></div>
      <div class="s-row${you ? " you" : ""}">${face}<div class="s-say${l.who ? "" : " seen"}">${l.who ? `<b>${escapeHtml(name)}</b>` : ""}${escapeHtml(l.text)}${last && scene.got ? `<em>You have: ${escapeHtml(scene.got)}</em>` : ""}</div></div>
      <div class="s-foot">${last ? "" : `<button class="s-skip">Skip</button>`}<button class="s-next">${last ? "Done" : "Next"}</button></div>`;
    if (had) sceneEl.querySelector(".s-next").focus({ preventScroll: true });
  }
  function nextLine() {
    if (!scene) return;
    if (sceneAt >= scene.lines.length - 1) { closeScene(); return; }
    sceneAt += 1;
    paintScene();
  }
  sceneEl.addEventListener("click", (e) => {
    // (Not whatever click it was that brought it up.)
    if (!scene || Date.now() - sceneSince < 350) return;
    if (e.target.closest(".s-skip")) closeScene();
    else nextLine();
  });
  document.addEventListener("keydown", (e) => {
    if (!scene || /^(INPUT|TEXTAREA)$/.test((document.activeElement || {}).tagName || "")) return;
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); closeScene(); }
    else if (e.key === "Enter" || e.key === " " || e.key === "ArrowRight") { e.preventDefault(); e.stopPropagation(); if (!e.repeat) nextLine(); }
  }, true);
  // Something new's been said to them, or found: up it comes. (Not what was there when the page opened.)
  function sceneWord(c) {
    const q = storyQuest(c);
    if (!q) return;
    const n = (q.scenes || []).length;
    if (sceneSeen && sceneSeen.id === c.id && n > sceneSeen.n) openScene(q.scenes[n - 1]);
    sceneSeen = { id: c.id, n };
    // (Whoever's only just been made is told there's a quest, once.)
    if (n === 0 && !q.done && menuBuyer()) {
      try {
        if (localStorage.getItem(`wb-quest-told:${c.id}`)) return;
        localStorage.setItem(`wb-quest-told:${c.id}`, "1");
        toast(`${questKind(q)}: ${q.title}. ${q.detail}`);
      } catch {}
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

  const ICON_HEART = (s) => `<svg viewBox="0 0 16 16" width="${s}" height="${s}" aria-hidden="true"><path d="M8 14.2 L2.1 8.3 A3.6 3.6 0 0 1 2.1 3.1 A3.6 3.6 0 0 1 7.2 3.1 L8 3.9 L8.8 3.1 A3.6 3.6 0 0 1 13.9 3.1 A3.6 3.6 0 0 1 13.9 8.3 Z" fill="#e0523b" stroke="#4a100a" stroke-width="1"/><path d="M3.4 5.6 A1.8 1.8 0 0 1 5 4.1" stroke="#ffd2c4" stroke-width="1.3" stroke-linecap="round" fill="none"/></svg>`;
  // How much health there is to show: what they have, what they'd have at their best, and how full
  // that leaves the bar. (Nothing till it's known. A little's never shown as none.)
  let hpWas = 0;
  function healthOf(c) {
    const st = c.stats;
    if (!st || !(st.max_hp > 0)) return null;
    const hp = Math.max(0, Math.min(st.hp, st.max_hp));
    return { hp, max: st.max_hp, pct: hp > 0 ? Math.max(2, Math.round((100 * hp) / st.max_hp)) : 0, low: hp <= st.max_hp * 0.3 };
  }
  // The bar, going from what it was to what it is.
  function healthBar(c, heart, words) {
    const h = healthOf(c);
    if (!h) return "";
    return `<div class="pc-hp${h.low ? " low" : ""}" role="meter" aria-label="Health" aria-valuemin="0" aria-valuemax="${h.max}" aria-valuenow="${h.hp}" title="Health: ${fmt(h.hp)} of ${fmt(h.max)}. If it runs out, ${escapeHtml(c.name)} wakes up in the hospital.">${ICON_HEART(heart)}<div class="bar"><i data-to="${h.pct}" style="width:${hpWas}%"></i></div>${words ? `<span class="t">${fmt(h.hp)}</span>` : ""}</div>`;
  }
  function fillHealth(el) {
    const i = el.querySelector(".pc-hp i");
    if (!i) return;
    void i.offsetWidth;
    i.style.width = `${i.dataset.to}%`;
    hpWas = Number(i.dataset.to);
  }

  function renderHudTab(c, online) {
    const key = JSON.stringify([c.name, c.level, online, healthOf(c)]);
    if (hudTab.__key !== key) {
      hudTab.__key = key;
      hudTab.innerHTML = `<span class="dot ${online ? "on" : "off"}"></span><span class="nm">${escapeHtml(c.name)}</span><span class="lv">Lv ${fmt(c.level)}</span>${healthBar(c, 13, false)}${ICON_CHEVRON_DOWN}`;
      fillHealth(hudTab);
      hudTab.title = "Show the bar";
    }
    hudTab.classList.add("on");
  }

  function renderHud() {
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
    const key = JSON.stringify([c.name, c.race, c.level, c.level_progress, c.level_needs, c.experience, c.gold, c.gems, known, online, c.portrait_at || "", portraitBroken, chatOpen, drunkWord(c), lockOn, healthOf(c), inBattleNow]);
    if (hud.__key === key && hud.classList.contains("on")) return;
    hud.__key = key;
    hud.innerHTML = `
      <span class="who">
        ${known && portraitBroken !== portraitUrl(c)
          ? `<button class="face pic" id="hud-face" title="Retake ${escapeHtml(c.name)}'s snapshot"><img alt="${escapeHtml(c.name)}" src="${escapeHtml(portraitUrl(c))}"><span class="cam">${ICON_CAMERA}</span></button>`
          : `<button class="face" id="hud-face" title="Take ${escapeHtml(c.name)}'s snapshot" style="background:${RACE_COLOR[c.race] || "#c2c6ce"}">${escapeHtml((c.name || "?").charAt(0).toUpperCase())}<span class="cam">${ICON_CAMERA}</span></button>`}
        <span><div class="nm">${escapeHtml(c.name)}</div><div class="lv">Level ${fmt(c.level)}${c.race ? ` · ${escapeHtml(c.race)}` : ""}${drunkWord(c) ? ` · <b style="color:#ffb347">${escapeHtml(drunkWord(c))}</b>` : ""}</div></span>
      </span>
      <div class="bars">${healthBar(c, 15, true)}
      <div class="xp" title="${fmt(c.experience)} experience in all, ${fmt(left)} to level ${fmt((c.level || 1) + 1)}">
        <div class="bar"><i style="width:${pct}%"></i></div>
        <div class="t">${fmt(c.level_progress)} / ${fmt(c.level_needs)} XP</div>
      </div></div>
      <span class="sep"></span>
      <span class="cur" title="Coins">${ICON_COIN(22)} ${fmt(c.gold)}</span>
      <span class="cur" title="Gems">${ICON_GEM(22)} ${fmt(c.gems)}</span>
      <span class="sep"></span>
      ${known ? (online
        ? `<button class="chip on" id="hud-status" title="An AI is playing ${escapeHtml(c.name)}"><span class="dot"></span>AI connected</button>`
        : `<button class="chip off" id="hud-status" title="How to connect an AI"><span class="dot"></span>Not connected</button>`) : ""}
      <button class="nb-btn" id="hud-nb" title="Notebook: inventory, stats, quests and map" aria-label="Open notebook">${ICON_NOTEBOOK(30)}</button>
      <button class="fight-btn${inBattleNow ? " live" : ""}" id="hud-battle" title="Battle Arena: start a fight or pit two characters against each other" aria-label="Battle Arena">${ICON_SWORDS}<span>${inBattleNow ? "In Battle" : "Fight"}</span></button>
      <button class="ibtn ${chatOpen ? "on" : ""}" id="hud-chat" title="${chatOpen ? "Close the chat" : `Chat: the world, and ${escapeHtml(c.name)}`}" aria-label="Chat" aria-pressed="${chatOpen}">${ICON_WORLD_CHAT}</button>
      <button class="ibtn ${lockOn ? "on" : ""}" id="hud-lock" title="${lockOn ? `The camera goes with ${escapeHtml(c.name)} when they move (click to stop)` : `Keep the camera on ${escapeHtml(c.name)} when they move`}" aria-label="Lock the camera onto ${escapeHtml(c.name)}" aria-pressed="${lockOn}">${ICON_LOCK(lockOn)}</button>
      <button class="ibtn" id="hud-exit" title="Exit to the main screen" aria-label="Exit to the main screen">${ICON_EXIT}</button>
      <button class="ibtn min" id="hud-min" title="Hide the bar" aria-label="Hide the bar">${ICON_CHEVRON_UP}</button>`;
    hud.classList.add("on");
    fillHealth(hud);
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
    hud.querySelector("#hud-lock").addEventListener("click", () => setLock(!lockOn));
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
      closeConnectPop();
      setChat(!chatOpen);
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
  // The world on screen goes to the one they're in: somewhere else on the map, or back to town.
  const onScreen = () => window.__wbCurrentServerId || getCurrentServerId() || "";
  let wentAt = 0;
  function goWhereTheyAre(at) {
    if (!at || !at.world || !active || onScreen() === at.world || townOf(onScreen()) !== active.world) return false;
    if (at.away) { try { localStorage.setItem(`wb_way_home:${at.world}`, active.world); } catch {} }
    wentAt = performance.now();
    return !!(window.__wbGoToWorld && window.__wbGoToWorld(at.world, at.away ? `${at.place || "Out of town"} (${active.world})` : at.world));
  }
  // Once the world they're in is on screen, the camera goes to them there.
  const lookAt = (name, world, wait) => setTimeout(() => (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(`${name}@at:${world}`), wait || 0);
  // The lock (the button in the bar): the camera goes along with the character you play as whenever
  // they move, in and out of doors and on into the next place on the map. While they stand still, and
  // with it off, it's left where it's put.
  const LOCK_KEY = "wb-camera-lock";
  let lockOn = true;
  try { lockOn = localStorage.getItem(LOCK_KEY) !== "0"; } catch {}
  const sendLock = () => (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(lockOn && active && !watching ? `${active.name}@lock` : "@unlock");
  function setLock(on) {
    lockOn = on;
    try { localStorage.setItem(LOCK_KEY, on ? "1" : "0"); } catch {}
    sendLock();
    if (on && active) {
      const at = (activeSheet && activeSheet.at) || { world: active.world };
      goWhereTheyAre(at);
      lookAt(active.name, at.world);
    }
    renderHud();
    toast(on ? `The camera stays with ${active ? active.name : "them"} when they move` : "The camera stays where you put it");
  }
  // After anything they've been asked to do: how they stand now. Nothing moves the camera but the
  // lock, or having fast travelled.
  function barChanged(who, got) {
    if (got.friends && activeSheet && activeSheet.id === who.id) { activeSheet.friends = got.friends; if (notebook.classList.contains("open")) renderNotebook(); }
    if (!got.bar || !active || active.id !== who.id) return;
    if (activeSheet && activeSheet.id === who.id) {
      for (const k of ["bar", "shop", "bank", "casino", "cars", "grocer", "auction", "land", "home", "storage", "pets", "journal", "at", "portrait_at", "portrait_url"]) if (got[k]) activeSheet[k] = got[k];
      if (typeof got.gold === "number") activeSheet.gold = got.gold;
      if (typeof got.gems === "number") activeSheet.gems = got.gems;
    }
    if (got.teleported && got.at) {
      goWhereTheyAre(got.at);
      // (The game waits to hear that they're there.)
      lookAt(who.name, got.at.world, 400);
    }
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
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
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
      barChanged(who, got);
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
    body.wb-in-battle { overflow: hidden; }

    /* ── Cinematic VS Encounter Transition Overlay ── */
    #pc-battle-trans { position: fixed; inset: 0; z-index: 74; display: none; pointer-events: none; overflow: hidden;
      font-family: Inter, system-ui, sans-serif; }
    #pc-battle-trans.play { display: block; }
    #pc-battle-trans .bt-half { position: absolute; top: -10%; bottom: -10%; width: 64%; will-change: transform;
      background: linear-gradient(135deg, #1b1410 0%, #2a1d14 55%, #121520 100%);
      box-shadow: 0 0 36px rgba(0,0,0,0.85); }
    #pc-battle-trans .bt-half.l { left: -8%; border-right: 4px solid #f2c94c; transform: skewX(-12deg) translateX(-115%); }
    #pc-battle-trans .bt-half.r { right: -8%; border-left: 4px solid #f2c94c; transform: skewX(-12deg) translateX(115%); }
    #pc-battle-trans.play .bt-half.l { animation: wbCurtainL 0.92s cubic-bezier(.72,.04,.24,.98) forwards; }
    #pc-battle-trans.play .bt-half.r { animation: wbCurtainR 0.92s cubic-bezier(.72,.04,.24,.98) forwards; }
    @keyframes wbCurtainL {
      0% { transform: skewX(-12deg) translateX(-115%); }
      26%, 68% { transform: skewX(-12deg) translateX(0%); }
      100% { transform: skewX(-12deg) translateX(-115%); }
    }
    @keyframes wbCurtainR {
      0% { transform: skewX(-12deg) translateX(115%); }
      26%, 68% { transform: skewX(-12deg) translateX(0%); }
      100% { transform: skewX(-12deg) translateX(115%); }
    }
    #pc-battle-trans .bt-flash { position: absolute; inset: 0; opacity: 0;
      background: radial-gradient(circle, rgba(255,244,180,0.92) 0%, rgba(255,140,40,0.38) 45%, transparent 74%); }
    #pc-battle-trans.play .bt-flash { animation: wbIntroFlash 0.92s ease-out forwards; }
    @keyframes wbIntroFlash {
      0%, 20% { opacity: 0; }
      30% { opacity: 0.95; }
      60%, 100% { opacity: 0; }
    }
    #pc-battle-trans .bt-clash { position: absolute; inset: 0; display: flex; flex-direction: column;
      align-items: center; justify-content: center; gap: 10px; opacity: 0; padding: 16px; text-align: center; }
    #pc-battle-trans.play .bt-clash { animation: wbClashPop 0.92s ease-out forwards; }
    @keyframes wbClashPop {
      0%, 18% { opacity: 0; transform: scale(0.76); }
      30%, 64% { opacity: 1; transform: scale(1); }
      82%, 100% { opacity: 0; transform: scale(1.16); }
    }
    #pc-battle-trans .bt-kicker { font-size: 0.82rem; font-weight: 900; letter-spacing: 0.22em; text-transform: uppercase;
      color: #ffe38f; text-shadow: 0 2px 8px rgba(0,0,0,0.9); }
    #pc-battle-trans .bt-names { display: flex; align-items: center; justify-content: center; gap: clamp(14px, 3vw, 28px);
      flex-wrap: wrap; max-width: 90vw; }
    #pc-battle-trans .bt-nm { font-size: clamp(1.55rem, 4.4vw, 3rem); font-weight: 900; color: #fff;
      text-shadow: 0 4px 0 #000, 0 0 22px var(--bt-col, #f2c94c); }
    #pc-battle-trans .bt-vs { font-size: clamp(1.2rem, 3vw, 2.2rem); font-weight: 900; color: #ffd95e;
      padding: 4px 14px; border-radius: 99px; border: 2.5px solid #ffe88f;
      background: linear-gradient(180deg, #b83b22, #6b190d); box-shadow: 0 0 24px rgba(255,190,70,0.65); }
    #pc-battle-trans .bt-venue { font-size: 0.82rem; font-weight: 700; color: #d8cdb4; letter-spacing: 0.06em; }

    /* ── Full-Viewport Battle Arena Page ── */
    #pc-battle-hud { position: fixed; inset: 0; width: 100vw; height: 100dvh; z-index: 72; display: none;
      padding: 0; background: #0c111d; font-family: Inter, system-ui, sans-serif; color: #f8f3e4; }
    #pc-battle-hud.open { display: flex; animation: wbHudFadeIn 0.2s ease-out; }
    #pc-battle-hud.leaving { animation: wbHudFadeOut 0.22s ease-in forwards; pointer-events: none; }
    @keyframes wbHudFadeIn { from { opacity: 0; } to { opacity: 1; } }
    @keyframes wbHudFadeOut { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(1.02); } }

    #pc-battle-hud .bh-frame { width: 100%; height: 100%; max-height: none;
      display: flex; flex-direction: column; overflow: hidden; border-radius: 0;
      background: linear-gradient(180deg, #1b2232 0%, #141824 100%);
      border: 0; box-shadow: none; position: relative; }

    /* ── Top Turn-Order & Controls Bar ── */
    #pc-battle-hud .bh-topbar { display: grid; grid-template-columns: auto 1fr auto; align-items: center; gap: 14px;
      padding: 10px 20px; position: relative; z-index: 8; flex: 0 0 auto;
      background: linear-gradient(180deg, #32241a 0%, #1f1713 100%);
      border-bottom: 2.5px solid #c99b44; box-shadow: 0 4px 18px rgba(0,0,0,0.45); }
    #pc-battle-hud .bh-venue-wrap { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
    #pc-battle-hud .bh-venue { font-size: 0.92rem; font-weight: 900; color: #ffe18f; letter-spacing: 0.02em;
      white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 240px;
      text-shadow: 0 1px 3px rgba(0,0,0,0.85); }
    #pc-battle-hud .bh-turn-pill { font-size: 0.68rem; font-weight: 800; color: #d6cbb3; text-transform: uppercase; letter-spacing: 0.08em; }

    #pc-battle-hud .bh-order { display: flex; align-items: center; justify-content: center; gap: 8px; overflow: hidden; padding: 2px 4px; }
    #pc-battle-hud .bh-ord-slot { width: 36px; height: 36px; border-radius: 8px; overflow: hidden; flex: 0 0 auto;
      display: flex; align-items: center; justify-content: center; font-weight: 900; font-size: 0.85rem;
      background: linear-gradient(180deg, #2b3244, #1a1f2b); color: #e8e2d2;
      border: 2px solid #6b6352; box-shadow: 0 2px 6px rgba(0,0,0,0.55); opacity: 0.85; position: relative;
      transition: transform 0.2s ease, opacity 0.2s ease; }
    #pc-battle-hud .bh-ord-slot img { width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
    #pc-battle-hud .bh-ord-slot.active { width: 46px; height: 46px; opacity: 1; border-color: #93ff6e;
      box-shadow: 0 0 0 2.5px #f6c959, 0 0 16px rgba(147,255,110,0.6); transform: translateY(-1px); }
    #pc-battle-hud .bh-ord-slot.active::after { content: "▼"; position: absolute; top: -1px; left: 50%; transform: translateX(-50%);
      font-size: 0.52rem; color: #ffe88a; text-shadow: 0 1px 2px #000; line-height: 1; }
    #pc-battle-hud .bh-ord-arrow { font-size: 0.72rem; color: #c7a662; font-weight: 900; }

    #pc-battle-hud .bh-ctrl { display: inline-flex; align-items: center; gap: 7px; position: relative; }
    #pc-battle-hud .bh-ico { width: 34px; height: 34px; border-radius: 9px; border: 1.5px solid #9d7d3f;
      background: linear-gradient(180deg, #3c4252 0%, #242936 100%); color: #fff2cf; font: 800 0.88rem Inter, sans-serif;
      cursor: pointer; display: inline-flex; align-items: center; justify-content: center;
      box-shadow: inset 0 1px 0 rgba(255,255,255,0.2), 0 2px 5px rgba(0,0,0,0.45); }
    #pc-battle-hud .bh-ico:hover { filter: brightness(1.12); }
    #pc-battle-hud .bh-ico.help { border-radius: 50%; background: linear-gradient(180deg, #f3bd49 0%, #be7e18 100%);
      border-color: #ffe99e; color: #241404; }
    #pc-battle-hud .bh-leave { padding: 7px 16px; border-radius: 9px; border: 1.5px solid #9be2ff;
      background: linear-gradient(180deg, #4cb4ef 0%, #1c6da6 100%); color: #fff; font: 900 0.76rem Inter, sans-serif;
      letter-spacing: 0.07em; text-transform: uppercase; cursor: pointer;
      text-shadow: 0 1px 2px rgba(0,0,0,0.6); box-shadow: inset 0 1px 0 rgba(255,255,255,0.4), 0 3px 8px rgba(0,0,0,0.45); }
    #pc-battle-hud .bh-leave:hover { filter: brightness(1.1); }

    #pc-battle-hud .bh-help-pop { position: absolute; top: 42px; right: 0; width: 270px; z-index: 30;
      display: none; background: #1c202c; border: 1.5px solid #d4a64a; border-radius: 10px; padding: 11px 13px;
      font-size: 0.75rem; line-height: 1.48; color: #ede5d0; box-shadow: 0 12px 28px rgba(0,0,0,0.72); }
    #pc-battle-hud .bh-help-pop.open { display: block; }
    #pc-battle-hud .bh-help-pop b { color: #ffd97d; }
    #pc-battle-hud .bh-help-pop ul { margin: 5px 0 0; padding-left: 16px; }
    #pc-battle-hud .bh-help-pop li { margin: 2px 0; }

    /* ── Full-Screen Perspective Battle Field Stage ── */
    #pc-battle-hud .bh-stage {
      --ground-top: #d6b174; --ground-mid: #b3894e; --ground-bot: #78552e;
      --ring-col: rgba(255, 240, 192, 0.56); --wall-col: #6f6659; --wall-dark: #494138;
      --grass-col: #568545; --torch-a: #ffe46b; --torch-b: #ff6a1a;
      position: relative; flex: 1 1 auto; min-height: 0;
      overflow: hidden; user-select: none;
      background: linear-gradient(180deg, #2b7bb9 0%, #6cbbe8 32%, #cbeeff 54%, #6a6354 55%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-coast {
      --ground-top: #edd29d; --ground-mid: #d3b278; --ground-bot: #9d7f4e;
      --ring-col: rgba(255, 250, 230, 0.68); --wall-col: #7d6d5a; --wall-dark: #54473a;
      --grass-col: #5fa06d; --torch-a: #fff2a8; --torch-b: #ff9c2e;
      background: linear-gradient(180deg, #1b87b8 0%, #5cc4e4 34%, #fbe5b2 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-forest {
      --ground-top: #8f9e5a; --ground-mid: #6e7d43; --ground-bot: #47522a;
      --ring-col: rgba(235, 245, 200, 0.52); --wall-col: #5b6352; --wall-dark: #384032;
      --grass-col: #3f7a3c; --torch-a: #ffeb8a; --torch-b: #ff7e29;
      background: linear-gradient(180deg, #1d4a3d 0%, #3c7d63 32%, #a6d5a3 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-frost {
      --ground-top: #d7e6f5; --ground-mid: #adc6e0; --ground-bot: #6d89a8;
      --ring-col: rgba(255, 255, 255, 0.72); --wall-col: #6c8099; --wall-dark: #425266;
      --grass-col: #8cb2cf; --torch-a: #c2f4ff; --torch-b: #3ea6ff;
      background: linear-gradient(180deg, #324f7c 0%, #6d98cc 34%, #d9eefb 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-casino {
      --ground-top: #4b435c; --ground-mid: #322c40; --ground-bot: #1d1828;
      --ring-col: rgba(255, 214, 102, 0.68); --wall-col: #3d334c; --wall-dark: #221b2e;
      --grass-col: #753864; --torch-a: #ffd966; --torch-b: #ff4fa3;
      background: linear-gradient(180deg, #331942 0%, #7d2c68 32%, #e8865f 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-ghost {
      --ground-top: #555c6b; --ground-mid: #3d4350; --ground-bot: #22262f;
      --ring-col: rgba(176, 224, 255, 0.45); --wall-col: #464b57; --wall-dark: #2a2e38;
      --grass-col: #3f4f4c; --torch-a: #9cf6ff; --torch-b: #3a86ff;
      background: linear-gradient(180deg, #1a202c 0%, #343c4d 34%, #6d7382 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }
    #pc-battle-hud .bh-stage.theme-sunset {
      --ground-top: #c98659; --ground-mid: #9c5f3b; --ground-bot: #5c331e;
      --ring-col: rgba(255, 226, 173, 0.56); --wall-col: #7d523c; --wall-dark: #4d2f20;
      --grass-col: #787338; --torch-a: #ffe680; --torch-b: #ff5719;
      background: linear-gradient(180deg, #382c6e 0%, #b5545c 32%, #f5b164 54%, var(--ground-top) 60%, var(--ground-bot) 100%); }

    #pc-battle-hud .bh-stage.shake-med { animation: wbShakeMed 0.34s ease; }
    #pc-battle-hud .bh-stage.shake-big { animation: wbShakeBig 0.56s ease; }
    @keyframes wbShakeMed {
      0%,100% { transform: translate(0,0); }
      20% { transform: translate(-6px, 3px); }
      40% { transform: translate(6px, -4px); }
      60% { transform: translate(-4px, 2px); }
      80% { transform: translate(3px, -2px); }
    }
    @keyframes wbShakeBig {
      0%,100% { transform: translate(0,0) scale(1); }
      12% { transform: translate(-12px, 6px) scale(1.015); }
      25% { transform: translate(12px, -7px) scale(1.01); }
      38% { transform: translate(-8px, 5px); }
      52% { transform: translate(7px, -4px); }
      66% { transform: translate(-5px, 3px); }
      82% { transform: translate(3px, -2px); }
    }

    #pc-battle-hud .bh-field-svg { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 1; }
    #pc-battle-hud .bh-torch-flame { transform-box: fill-box; transform-origin: center bottom;
      animation: wbTorchFlicker 0.62s ease-in-out infinite alternate; }
    #pc-battle-hud .bh-torch-flame.f2 { animation-delay: -0.21s; animation-duration: 0.74s; }
    #pc-battle-hud .bh-torch-flame.f3 { animation-delay: -0.44s; animation-duration: 0.55s; }
    #pc-battle-hud .bh-torch-flame.f4 { animation-delay: -0.11s; animation-duration: 0.68s; }
    @keyframes wbTorchFlicker {
      0% { transform: scaleY(0.88) scaleX(1.06) skewX(-2deg); opacity: 0.9; }
      50% { transform: scaleY(1.12) scaleX(0.92) skewX(3deg); opacity: 1; }
      100% { transform: scaleY(0.96) scaleX(1.03) skewX(-1deg); opacity: 0.94; }
    }
    #pc-battle-hud .bh-banner { transform-box: fill-box; transform-origin: center top;
      animation: wbBannerSway 2.8s ease-in-out infinite; }
    #pc-battle-hud .bh-banner.b2 { animation-delay: -1.4s; }
    @keyframes wbBannerSway {
      0%,100% { transform: skewX(0deg); }
      50% { transform: skewX(3.5deg); }
    }

    #pc-battle-hud .bh-cloud { position: absolute; height: 24px; border-radius: 99px; background: rgba(255,255,255,0.42);
      filter: blur(1px); pointer-events: none; z-index: 1; animation: wbCloudDrift linear infinite; }
    #pc-battle-hud .bh-cloud::before, #pc-battle-hud .bh-cloud::after { content: ""; position: absolute; border-radius: 50%; background: inherit; }
    #pc-battle-hud .bh-cloud.c1 { width: 136px; top: 9%; left: -160px; animation-duration: 46s; }
    #pc-battle-hud .bh-cloud.c1::before { width: 56px; height: 48px; top: -20px; left: 20px; }
    #pc-battle-hud .bh-cloud.c1::after { width: 40px; height: 34px; top: -14px; left: 70px; }
    #pc-battle-hud .bh-cloud.c2 { width: 104px; top: 20%; left: -130px; opacity: 0.7; animation-duration: 60s; animation-delay: -22s; }
    #pc-battle-hud .bh-cloud.c2::before { width: 44px; height: 36px; top: -16px; left: 16px; }
    #pc-battle-hud .bh-cloud.c2::after { width: 30px; height: 26px; top: -9px; left: 52px; }
    #pc-battle-hud .bh-cloud.c3 { width: 118px; top: 30%; left: -140px; opacity: 0.45; animation-duration: 68s; animation-delay: -44s; }
    #pc-battle-hud .bh-cloud.c3::before { width: 46px; height: 40px; top: -17px; left: 22px; }
    #pc-battle-hud .bh-cloud.c3::after { width: 34px; height: 28px; top: -10px; left: 60px; }
    @keyframes wbCloudDrift { from { transform: translateX(0); } to { transform: translateX(120vw); } }

    #pc-battle-hud .bh-motes { position: absolute; inset: 0; pointer-events: none; overflow: hidden; z-index: 2; }
    #pc-battle-hud .bh-mote { position: absolute; width: 4px; height: 4px; border-radius: 50%;
      background: rgba(255, 224, 130, 0.85); box-shadow: 0 0 8px rgba(255, 160, 60, 0.95);
      animation: wbMoteFloat ease-in-out infinite; }
    @keyframes wbMoteFloat { 0%,100% { transform: translateY(0) scale(0.75); opacity: 0.2; } 50% { transform: translateY(-34px) scale(1.2); opacity: 0.92; } }

    #pc-battle-hud .bh-spotlight { position: absolute; top: -8%; width: 42%; height: 115%; pointer-events: none; z-index: 2;
      opacity: 0; transition: left 0.45s cubic-bezier(.22,.68,0,1.2), opacity 0.3s ease;
      background: radial-gradient(ellipse at top, rgba(255,245,180,0.34) 0%, rgba(255,236,145,0.12) 48%, rgba(255,236,145,0) 76%);
      clip-path: polygon(35% 0%, 65% 0%, 100% 100%, 0% 100%); }
    #pc-battle-hud .bh-spotlight.left { left: 5%; opacity: 0.88; }
    #pc-battle-hud .bh-spotlight.right { left: 53%; opacity: 0.88; }

    #pc-battle-hud .bh-flash { position: absolute; inset: 0; pointer-events: none; opacity: 0; z-index: 9; }
    #pc-battle-hud .bh-flash.go { animation: wbFlashBang 0.48s ease-out; }
    @keyframes wbFlashBang { 0% { opacity: 0.82; } 100% { opacity: 0; } }

    /* Subtle battlefield VS watermark over the arena wall */
    #pc-battle-hud .bh-center-vs { position: absolute; left: 50%; top: 38%; transform: translate(-50%, -50%); z-index: 2;
      font-weight: 900; font-size: clamp(1.8rem, 3.8vw, 2.8rem); letter-spacing: 0.14em; pointer-events: none;
      color: rgba(255, 236, 170, 0.36); text-shadow: 0 3px 14px rgba(0,0,0,0.55); }

    /* ── Standing Fighters Directly ON the Battle Field Floor ── */
    #pc-battle-hud .bh-field-actors { position: absolute; inset: 0; z-index: 4; pointer-events: none; }
    #pc-battle-hud .bh-side { position: absolute; bottom: clamp(16px, 3vh, 32px); width: min(320px, 44vw);
      transform: translateX(-50%); display: flex; flex-direction: column; align-items: center; justify-content: flex-end; }
    #pc-battle-hud .bh-side.left { left: 26%; }
    #pc-battle-hud .bh-side.right { left: 74%; }

    #pc-battle-hud .bh-actor-wrap { position: relative; display: flex; flex-direction: column; align-items: center;
      margin-bottom: clamp(14px, 3.2vh, 34px); z-index: 3; transition: filter 0.25s ease, transform 0.28s ease; }
    #pc-battle-hud .bh-actor-wrap.bob .bh-sprite { animation: wbIdleHop 1.55s ease-in-out infinite; }
    #pc-battle-hud .bh-side.right .bh-actor-wrap.bob .bh-sprite { animation-delay: -0.78s; }
    @keyframes wbIdleHop { 0%,100% { transform: translateY(0); } 50% { transform: translateY(-6px); } }

    #pc-battle-hud .bh-actor-wrap.lunge-r { animation: wbDashR 0.48s cubic-bezier(.22,.82,.26,1) forwards !important; z-index: 6; }
    #pc-battle-hud .bh-actor-wrap.lunge-l { animation: wbDashL 0.48s cubic-bezier(.22,.82,.26,1) forwards !important; z-index: 6; }
    @keyframes wbDashR {
      0% { transform: translateX(0) translateY(0) scale(1); }
      32% { transform: translateX(var(--dash-x, 220px)) translateY(-16px) scale(1.1); }
      46% { transform: translateX(var(--dash-x, 220px)) translateY(0) scale(1.12); }
      100% { transform: translateX(0) translateY(0) scale(1); }
    }
    @keyframes wbDashL {
      0% { transform: translateX(0) translateY(0) scale(1); }
      32% { transform: translateX(var(--dash-x, -220px)) translateY(-16px) scale(1.1); }
      46% { transform: translateX(var(--dash-x, -220px)) translateY(0) scale(1.12); }
      100% { transform: translateX(0) translateY(0) scale(1); }
    }

    #pc-battle-hud .bh-actor-wrap.hit-recoil { animation: wbHitSkidL 0.38s ease !important; }
    #pc-battle-hud .bh-side.right .bh-actor-wrap.hit-recoil { animation: wbHitSkidR 0.38s ease !important; }
    @keyframes wbHitSkidL {
      0% { transform: translateX(0); filter: brightness(2.5) drop-shadow(0 0 18px #fff); }
      24% { transform: translateX(-28px) rotate(-6deg); filter: brightness(1.8) saturate(0.25); }
      60% { transform: translateX(8px) rotate(2deg); filter: brightness(1.1); }
      100% { transform: translateX(0); filter: none; }
    }
    @keyframes wbHitSkidR {
      0% { transform: translateX(0); filter: brightness(2.5) drop-shadow(0 0 18px #fff); }
      24% { transform: translateX(28px) rotate(6deg); filter: brightness(1.8) saturate(0.25); }
      60% { transform: translateX(-8px) rotate(-2deg); filter: brightness(1.1); }
      100% { transform: translateX(0); filter: none; }
    }

    /* Defeated fighter falls sideways onto the battlefield dirt */
    #pc-battle-hud .bh-actor-wrap.ko { filter: grayscale(0.95) brightness(0.6); transform: translateY(22px) rotate(-78deg); animation: none !important; }
    #pc-battle-hud .bh-side.right .bh-actor-wrap.ko { transform: translateY(22px) rotate(78deg); }
    #pc-battle-hud .bh-actor-wrap.ko .bh-aura-ring,
    #pc-battle-hud .bh-actor-wrap.ko .bh-ground-shadow { opacity: 0.28; }
    #pc-battle-hud .bh-ko-stamp { display: none; position: absolute; top: 38%; left: 50%; transform: translate(-50%,-50%) rotate(66deg);
      font: 900 1.85rem Inter, sans-serif; color: #ff4747; letter-spacing: 0.12em;
      padding: 3px 14px; border: 3.5px solid #ff4747; border-radius: 8px; background: rgba(18,6,6,0.86);
      text-shadow: 0 2px 8px rgba(0,0,0,0.9); z-index: 6; }
    #pc-battle-hud .bh-side.right .bh-ko-stamp { transform: translate(-50%,-50%) rotate(-66deg); }
    #pc-battle-hud .bh-actor-wrap.ko .bh-ko-stamp { display: block; }

    #pc-battle-hud .bh-actor-wrap.winner .bh-sprite { animation: wbWinHop 0.85s ease-in-out infinite !important; }
    @keyframes wbWinHop { 0%,100% { transform: translateY(0) scale(1.06); } 50% { transform: translateY(-20px) scale(1.1); } }
    #pc-battle-hud .bh-win-rays { display: none; position: absolute; width: 320px; height: 320px; top: 45%; left: 50%;
      transform: translate(-50%,-50%); border-radius: 50%; pointer-events: none; z-index: 0;
      background: repeating-conic-gradient(rgba(255,228,110,0.44) 0deg 14deg, transparent 14deg 30deg);
      animation: wbSpinSlow 8s linear infinite; -webkit-mask-image: radial-gradient(circle, #000 18%, transparent 72%); mask-image: radial-gradient(circle, #000 18%, transparent 72%); }
    #pc-battle-hud .bh-actor-wrap.winner .bh-win-rays { display: block; }
    @keyframes wbSpinSlow { from { transform: translate(-50%,-50%) rotate(0deg); } to { transform: translate(-50%,-50%) rotate(360deg); } }

    #pc-battle-hud .bh-turn-arrow { position: absolute; top: -30px; left: 50%; transform: translateX(-50%);
      font-size: 1.4rem; color: #ffe46e; opacity: 0; pointer-events: none;
      text-shadow: 0 2px 8px rgba(0,0,0,0.85), 0 0 12px rgba(255,228,110,0.95);
      animation: wbArrowBob 0.75s ease-in-out infinite; z-index: 6; }
    #pc-battle-hud .bh-side.turn .bh-turn-arrow { opacity: 1; }
    @keyframes wbArrowBob { 0%,100% { transform: translateX(-50%) translateY(0); } 50% { transform: translateX(-50%) translateY(-7px); } }

    /* Ground contact shadow + flat weapon rarity ring painted right on the dirt */
    #pc-battle-hud .bh-ground-shadow { position: absolute; bottom: -2px; left: 50%; transform: translateX(-50%);
      width: clamp(92px, 14vh, 146px); height: clamp(18px, 3vh, 26px); border-radius: 50%;
      background: radial-gradient(ellipse at center, rgba(0,0,0,0.52) 0%, rgba(0,0,0,0.22) 55%, rgba(0,0,0,0) 78%);
      pointer-events: none; z-index: 1; }
    #pc-battle-hud .bh-aura-ring { position: absolute; bottom: -10px; left: 50%; transform: translateX(-50%);
      width: clamp(128px, 20vh, 198px); height: clamp(32px, 5.2vh, 48px); border-radius: 50%;
      pointer-events: none; z-index: 0; opacity: 0.56;
      border: 3.5px solid var(--aura, #68b4ff);
      box-shadow: 0 0 20px var(--aura, #68b4ff), inset 0 0 14px var(--aura, #68b4ff);
      transition: opacity 0.25s ease; }
    #pc-battle-hud .bh-side.turn .bh-aura-ring { opacity: 0.96; animation: wbAuraRingPulse 1.3s ease-in-out infinite; }
    @keyframes wbAuraRingPulse { 0%,100% { transform: translateX(-50%) scale(1); } 50% { transform: translateX(-50%) scale(1.1); } }

    /* Full-body transparent pixel-art fighter — NO card frame, NO background! */
    #pc-battle-hud .bh-sprite { position: relative; z-index: 3;
      width: clamp(132px, 22vh, 212px); height: clamp(148px, 24.8vh, 238px);
      display: flex; align-items: flex-end; justify-content: center;
      background: transparent; border: 0; border-radius: 0; box-shadow: none;
      transition: filter 0.2s ease; }
    #pc-battle-hud .bh-sprite-img { width: 100%; height: 100%; object-fit: contain; object-position: bottom center;
      image-rendering: pixelated; filter: drop-shadow(0 6px 10px rgba(0,0,0,0.42)); pointer-events: none; }
    #pc-battle-hud .bh-side.right .bh-sprite-img { transform: scaleX(-1); }
    #pc-battle-hud .bh-sprite-loading { width: 46%; height: 76%; border-radius: 40% 40% 18% 18%;
      background: rgba(255, 244, 214, 0.2); filter: blur(4px); animation: wbSpritePulse 0.9s ease-in-out infinite alternate; }
    @keyframes wbSpritePulse { from { opacity: 0.25; } to { opacity: 0.55; } }

    /* Active status visuals applied directly onto the standing fighter */
    #pc-battle-hud .bh-sprite.st-burn .bh-sprite-img { filter: drop-shadow(0 0 12px #ff6614) drop-shadow(0 0 22px rgba(255,140,30,0.85)); }
    #pc-battle-hud .bh-sprite.st-stun { animation: wbStunJitter 0.26s linear infinite !important; }
    #pc-battle-hud .bh-sprite.st-stun .bh-sprite-img { filter: drop-shadow(0 0 12px #ffe84d) drop-shadow(0 6px 10px rgba(0,0,0,0.42)); }
    #pc-battle-hud .bh-sprite.st-bleed .bh-sprite-img { filter: drop-shadow(0 0 12px #e62646) drop-shadow(0 6px 10px rgba(0,0,0,0.42)); }
    #pc-battle-hud .bh-sprite.st-weaken .bh-sprite-img { filter: saturate(0.65) hue-rotate(25deg) drop-shadow(0 0 10px rgba(155,70,255,0.7)); }
    #pc-battle-hud .bh-shield-dome { display: none; position: absolute; inset: 4% 6% 2%; border-radius: 50%;
      border: 3px solid rgba(125,232,255,0.92);
      background: radial-gradient(circle at 38% 30%, rgba(200,248,255,0.34) 0%, rgba(64,180,255,0.12) 55%, rgba(24,110,235,0.28) 100%);
      box-shadow: 0 0 18px rgba(78,204,255,0.7), inset 0 0 18px rgba(120,232,255,0.45);
      pointer-events: none; z-index: 4; }
    #pc-battle-hud .bh-sprite.st-shield .bh-shield-dome { display: block; }
    @keyframes wbStunJitter { 0%,100% { transform: translateX(0); } 25% { transform: translateX(-3px); } 75% { transform: translateX(3px); } }

    /* Compact floating HUD nameplate & bars anchored beneath the fighter on the dirt */
    #pc-battle-hud .bh-plate { position: relative; z-index: 5; width: min(296px, 96%); pointer-events: auto;
      display: flex; flex-direction: column; align-items: center; gap: 3px;
      padding: 6px 10px 7px; border-radius: 12px;
      background: rgba(14, 16, 24, 0.72); backdrop-filter: blur(4px);
      border: 1.5px solid rgba(255, 224, 150, 0.34); box-shadow: 0 6px 18px rgba(0,0,0,0.48); }
    #pc-battle-hud .bh-side.turn .bh-plate { border-color: var(--aura, #ffd97d);
      box-shadow: 0 0 0 1px rgba(255,236,160,0.45), 0 0 18px var(--aura-glow, rgba(255,217,125,0.45)), 0 6px 18px rgba(0,0,0,0.48); }
    #pc-battle-hud .bh-name { font-size: 0.98rem; font-weight: 900; color: #fff; letter-spacing: 0.01em;
      text-shadow: 0 2px 0 #000, -1px -1px 0 #000, 1px -1px 0 #000, -1px 1px 0 #000, 1px 1px 0 #000;
      white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
    #pc-battle-hud .bh-wp { font-size: 0.66rem; font-weight: 800; padding: 1px 8px; border-radius: 99px;
      background: rgba(10,12,20,0.9); border: 1.5px solid var(--aura, #68b4ff); color: var(--aura, #68b4ff);
      max-width: 100%; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
      text-shadow: 0 1px 2px rgba(0,0,0,0.9); }

    #pc-battle-hud .bh-bar-wrap { position: relative; width: 100%; height: 18px; border-radius: 99px;
      background: #140f10; border: 2px solid #2b231d; overflow: hidden;
      box-shadow: 0 0 0 1px rgba(255,235,190,0.3), 0 2px 5px rgba(0,0,0,0.5), inset 0 2px 4px rgba(0,0,0,0.65); }
    #pc-battle-hud .bh-hp-trail { position: absolute; left: 0; top: 0; bottom: 0;
      background: linear-gradient(180deg, #fff6cc 0%, #f5b942 100%);
      transition: width 0.6s ease 0.22s; }
    #pc-battle-hud .bh-hp-fill { position: absolute; left: 0; top: 0; bottom: 0;
      background: linear-gradient(180deg, #74f05d 0%, #24a82a 100%);
      transition: width 0.22s ease, background 0.3s ease; }
    #pc-battle-hud .bh-hp-fill.mid { background: linear-gradient(180deg, #ffe35a 0%, #e09119 100%); }
    #pc-battle-hud .bh-hp-fill.low { background: linear-gradient(180deg, #ff705c 0%, #c82121 100%); }
    #pc-battle-hud .bh-bar-wrap::after { content: ""; position: absolute; left: 4px; right: 4px; top: 2px; height: 4px;
      border-radius: 99px; background: rgba(255,255,255,0.28); pointer-events: none; }
    #pc-battle-hud .bh-bar-txt { position: relative; z-index: 2; width: 100%; height: 100%; display: flex;
      align-items: center; justify-content: center; font-size: 0.64rem; font-weight: 900; color: #fff;
      text-shadow: 0 1px 2px #000, 0 0 3px #000; }

    #pc-battle-hud .bh-st-wrap { position: relative; width: 88%; height: 10px; border-radius: 99px;
      background: #0d1624; border: 1.5px solid #1e2d45; overflow: hidden;
      box-shadow: 0 2px 4px rgba(0,0,0,0.45), inset 0 1px 3px rgba(0,0,0,0.65); }
    #pc-battle-hud .bh-st-fill { position: absolute; left: 0; top: 0; bottom: 0;
      background: linear-gradient(180deg, #7ce0ff 0%, #1c85e8 100%); transition: width 0.28s ease; }
    #pc-battle-hud .bh-st-txt { position: relative; z-index: 2; width: 100%; height: 100%; display: flex;
      align-items: center; justify-content: center; font-size: 0.54rem; font-weight: 900; color: #fff;
      text-shadow: 0 1px 2px #000; }

    #pc-battle-hud .bh-statuses { display: flex; gap: 4px; justify-content: center; flex-wrap: wrap; min-height: 20px; margin-top: 1px; }
    #pc-battle-hud .bh-st-badge { position: relative; width: 22px; height: 22px; border-radius: 6px;
      display: inline-flex; align-items: center; justify-content: center; font-size: 0.72rem;
      border: 1.5px solid rgba(255,255,255,0.65); box-shadow: 0 2px 5px rgba(0,0,0,0.6); }
    #pc-battle-hud .bh-st-badge.burn { background: linear-gradient(180deg, #ff7b29, #b52b0e); }
    #pc-battle-hud .bh-st-badge.stun { background: linear-gradient(180deg, #ffe24d, #bf8c00); }
    #pc-battle-hud .bh-st-badge.shield { background: linear-gradient(180deg, #4ec6ff, #1760b8); }
    #pc-battle-hud .bh-st-badge.bleed { background: linear-gradient(180deg, #f04867, #8a1126); }
    #pc-battle-hud .bh-st-badge.weaken { background: linear-gradient(180deg, #b866ff, #5b1d96); }
    #pc-battle-hud .bh-st-badge i { position: absolute; bottom: -4px; right: -4px; min-width: 12px; height: 12px;
      padding: 0 2px; border-radius: 99px; background: #141418; border: 1px solid #fff; color: #ffe78a;
      font: 900 0.52rem Inter, sans-serif; display: flex; align-items: center; justify-content: center; }

    /* ── Transient VFX Layer ── */
    #pc-battle-hud .bh-vfx-layer { position: absolute; inset: 0; pointer-events: none; z-index: 12; overflow: hidden; }
    #pc-battle-hud .bh-callout { position: absolute; top: 14px; left: 50%; transform: translateX(-50%);
      padding: 6px 20px; border-radius: 10px; border: 2px solid #ffd97d; white-space: nowrap;
      background: linear-gradient(180deg, #2b7ad4 0%, #164488 100%); color: #fff8de;
      font: 900 0.9rem Inter, sans-serif; letter-spacing: 0.06em; text-transform: uppercase;
      text-shadow: 0 2px 3px rgba(0,0,0,0.85);
      box-shadow: 0 0 0 2px #1d2a4a, 0 8px 24px rgba(0,0,0,0.65);
      animation: wbCalloutPop 1.2s cubic-bezier(.18,.9,.3,1) forwards; }
    #pc-battle-hud .bh-callout::before { content: ""; position: absolute; left: 50%; top: 50%; width: 220px; height: 220px;
      transform: translate(-50%,-50%); z-index: -1; border-radius: 50%;
      background: repeating-conic-gradient(rgba(255,244,180,0.34) 0deg 10deg, transparent 10deg 22deg);
      -webkit-mask-image: radial-gradient(circle, #000 10%, transparent 68%); mask-image: radial-gradient(circle, #000 10%, transparent 68%);
      animation: wbSpinSlow 3.5s linear infinite; }
    #pc-battle-hud .bh-callout.ultimate { background: linear-gradient(180deg, #e07b16 0%, #8f1a1a 100%); border-color: #fff2a8; font-size: 1.04rem; }
    #pc-battle-hud .bh-callout.recharge { background: linear-gradient(180deg, #28a6cc 0%, #12567d 100%); border-color: #a8f0ff; }
    #pc-battle-hud .bh-callout.tactical { background: linear-gradient(180deg, #7d36c7 0%, #3d186e 100%); border-color: #e4b8ff; }
    @keyframes wbCalloutPop {
      0% { opacity: 0; transform: translateX(-50%) translateY(-12px) scale(0.75); }
      14% { opacity: 1; transform: translateX(-50%) translateY(0) scale(1.06); }
      24% { transform: translateX(-50%) translateY(0) scale(1); }
      82% { opacity: 1; transform: translateX(-50%) translateY(0) scale(1); }
      100% { opacity: 0; transform: translateX(-50%) translateY(-8px) scale(0.95); }
    }

    #pc-battle-hud .bh-fx-burst { position: absolute; width: 170px; height: 170px; transform: translate(-50%,-50%); pointer-events: none; }
    #pc-battle-hud .bh-fx-burst svg { width: 100%; height: 100%; overflow: visible; }
    #pc-battle-hud .bh-fx-slash { stroke-dasharray: 220; stroke-dashoffset: 220; animation: wbSlashDraw 0.42s ease-out forwards; }
    @keyframes wbSlashDraw { 0% { stroke-dashoffset: 220; opacity: 1; } 60% { stroke-dashoffset: 0; opacity: 1; } 100% { stroke-dashoffset: -120; opacity: 0; } }
    #pc-battle-hud .bh-fx-ring { transform-origin: 85px 85px; animation: wbRingExpand 0.56s ease-out forwards; }
    @keyframes wbRingExpand { 0% { transform: scale(0.2); opacity: 0.95; } 100% { transform: scale(1.55); opacity: 0; } }
    #pc-battle-hud .bh-fx-spark { position: absolute; width: 7px; height: 7px; border-radius: 50%;
      animation: wbSparkFly 0.58s ease-out forwards; }
    @keyframes wbSparkFly {
      0% { opacity: 1; transform: translate(0,0) scale(1.2); }
      100% { opacity: 0; transform: translate(var(--dx), var(--dy)) scale(0.2); }
    }
    #pc-battle-hud .bh-fx-beam { position: absolute; width: 118px; height: 210px; transform: translate(-50%,-62%);
      border-radius: 99px; background: linear-gradient(180deg, rgba(120,235,255,0) 0%, rgba(120,235,255,0.58) 55%, rgba(255,255,255,0.88) 100%);
      animation: wbBeamUp 0.72s ease-out forwards; }
    @keyframes wbBeamUp { 0% { opacity: 0; transform: translate(-50%,-40%) scaleX(0.4); } 28% { opacity: 1; transform: translate(-50%,-64%) scaleX(1.05); } 100% { opacity: 0; transform: translate(-50%,-82%) scaleX(0.7); } }

    /* Ground dust puffs kicked up on dash, hit & KO */
    #pc-battle-hud .bh-fx-dust { position: absolute; width: 24px; height: 14px; border-radius: 50%;
      background: radial-gradient(circle, rgba(242, 224, 186, 0.85) 0%, rgba(186, 152, 102, 0.45) 65%, transparent 100%);
      transform: translate(-50%,-50%); pointer-events: none; animation: wbDustPuff 0.54s ease-out forwards; }
    @keyframes wbDustPuff {
      0% { opacity: 0.9; transform: translate(-50%,-50%) scale(0.5); }
      100% { opacity: 0; transform: translate(calc(-50% + var(--dx, 0px)), calc(-50% - 16px)) scale(2.1); }
    }

    /* Elemental projectile traveling across the battlefield */
    #pc-battle-hud .bh-fx-proj { position: absolute; width: 30px; height: 30px; border-radius: 50%;
      transform: translate(-50%,-50%); pointer-events: none; z-index: 14;
      background: radial-gradient(circle, #fff 0%, var(--pc1, #ffe84d) 45%, var(--pc2, #ff5522) 85%, transparent 100%);
      box-shadow: 0 0 22px var(--pc1, #ffe84d), 0 0 36px var(--pc2, #ff5522);
      transition: left 0.24s cubic-bezier(.35,.08,.75,.55), top 0.24s cubic-bezier(.35,.08,.75,.55); }

    #pc-battle-hud .bh-popup { position: absolute; transform: translate(-50%,-50%); pointer-events: none; z-index: 15;
      font: 900 1.45rem Inter, sans-serif; color: #fff; white-space: nowrap;
      text-shadow: 0 3px 0 #000, -2px -2px 0 #000, 2px -2px 0 #000, -2px 2px 0 #000, 2px 2px 0 #000;
      animation: wbDmgPop 1.08s cubic-bezier(.16,.92,.28,1) forwards; }
    #pc-battle-hud .bh-popup.heavy { font-size: 1.78rem; color: #ffd44d; }
    #pc-battle-hud .bh-popup.ultimate { font-size: 2.1rem; color: #ffea66; filter: drop-shadow(0 0 12px rgba(255,110,20,0.95)); }
    #pc-battle-hud .bh-popup.heal { color: #7dff8b; font-size: 1.38rem; }
    #pc-battle-hud .bh-popup.stamina { color: #7fe6ff; font-size: 1.28rem; }
    #pc-battle-hud .bh-popup.status { color: #ffbe66; font-size: 1rem; }
    @keyframes wbDmgPop {
      0% { opacity: 0; transform: translate(-50%,-50%) scale(0.4); }
      18% { opacity: 1; transform: translate(-50%,-85%) scale(1.22); }
      38% { opacity: 1; transform: translate(-50%,-100%) scale(1); }
      100% { opacity: 0; transform: translate(-50%,-165%) scale(0.92); }
    }

    #pc-battle-hud .bh-confetti { position: absolute; width: 8px; height: 12px; border-radius: 2px;
      animation: wbConfettiFall 1.8s ease-in forwards; }
    @keyframes wbConfettiFall {
      0% { opacity: 1; transform: translateY(-10px) rotate(0deg); }
      100% { opacity: 0; transform: translateY(310px) rotate(420deg); }
    }

    /* ── Bottom Narration Ticker & Command Strip (NO 4-ability deck!) ── */
    #pc-battle-hud .bh-bottom { background: linear-gradient(180deg, #27221d 0%, #151210 100%);
      border-top: 2.5px solid #c99b44; padding: 10px 16px 12px; position: relative; z-index: 8; flex: 0 0 auto;
      box-shadow: 0 -6px 22px rgba(0,0,0,0.45); }
    #pc-battle-hud .bh-bottom-inner { max-width: 980px; width: 100%; margin: 0 auto; display: flex; flex-direction: column; gap: 7px; }
    #pc-battle-hud .bh-ticker { display: flex; align-items: center; justify-content: space-between; gap: 8px;
      background: #12141a; border: 1px solid #3c3a37; border-radius: 8px; padding: 5px 10px; font-size: 0.78rem; color: #f6ecd2; }
    #pc-battle-hud .bh-ticker-txt { flex: 1 1 auto; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-weight: 600; }
    #pc-battle-hud .bh-log-toggle { background: #262934; border: 1px solid #59554c; color: #ded6c1; border-radius: 6px;
      padding: 2px 8px; font: 700 0.68rem Inter, sans-serif; cursor: pointer; flex: 0 0 auto; }
    #pc-battle-hud .bh-log-toggle:hover { background: #343846; }
    #pc-battle-hud .bh-log-drawer { display: none; background: #101218; border: 1px solid #3a3733; border-radius: 8px;
      padding: 6px 10px; font-size: 0.74rem; color: #c4beae; max-height: 98px; overflow-y: auto; flex-direction: column; gap: 3px; }
    #pc-battle-hud .bh-log-drawer.open { display: flex; }
    #pc-battle-hud .bh-log-drawer div:last-child { color: #ffeab0; font-weight: 700; }

    #pc-battle-hud .bh-cmd-bar { display: flex; gap: 9px; align-items: stretch; flex-wrap: wrap; }
    #pc-battle-hud .bh-form { flex: 1 1 300px; display: flex; gap: 8px; align-items: center; }
    #pc-battle-hud .bh-form input { flex: 1 1 auto; min-width: 160px; padding: 10px 13px; border-radius: 10px;
      border: 1.5px solid #756549; background: #101319; color: #fff8e6; font: 600 0.86rem Inter, sans-serif;
      box-shadow: inset 0 2px 4px rgba(0,0,0,0.6); }
    #pc-battle-hud .bh-form input:focus { outline: none; border-color: #f2c94c; box-shadow: 0 0 0 2px rgba(242,201,76,0.28), inset 0 2px 4px rgba(0,0,0,0.6); }
    #pc-battle-hud .bh-util { display: flex; gap: 7px; flex: 0 0 auto; align-items: center; }
    #pc-battle-hud .bh-btn { padding: 9px 13px; border-radius: 9px; border: 1.5px solid #656b7a;
      background: linear-gradient(180deg, #3a404f 0%, #242833 100%); color: #f6f1e3; font: 800 0.8rem Inter, sans-serif;
      cursor: pointer; white-space: nowrap; box-shadow: inset 0 1px 0 rgba(255,255,255,0.2), 0 2px 5px rgba(0,0,0,0.4); }
    #pc-battle-hud .bh-btn:hover:not(:disabled) { filter: brightness(1.1); }
    #pc-battle-hud .bh-btn.pri { background: linear-gradient(180deg, #f5cb5c 0%, #c78b24 100%); border-color: #ffe99c; color: #241604; text-shadow: none; }
    #pc-battle-hud .bh-btn.recharge { background: linear-gradient(180deg, #42b8e8 0%, #17699e 100%); border-color: #9fe6ff; color: #fff; }
    #pc-battle-hud .bh-btn.auto-on { background: linear-gradient(180deg, #40916c 0%, #205c40 100%); border-color: #74c69d; color: #eafff2; }
    #pc-battle-hud .bh-btn.warn { background: linear-gradient(180deg, #6e2d2d 0%, #441919 100%); border-color: #b85353; color: #ffd9d9; }
    #pc-battle-hud .bh-btn:disabled { opacity: 0.48; cursor: default; }

    #pc-battle-hud .bh-msg { font-size: 0.74rem; min-height: 15px; color: #ff9c9c; font-weight: 600; }
    #pc-battle-hud .bh-msg.hint { color: #ffd47a; }
    #pc-battle-hud .bh-msg.info { color: #8ef2b2; }

    #pc-battle-hud .bh-win { display: none; background: linear-gradient(90deg, rgba(242,201,76,0.22), rgba(242,201,76,0.12));
      border: 1.5px solid #f2c94c; border-radius: 10px; padding: 10px 14px;
      justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; font-size: 0.88rem; }
    #pc-battle-hud .bh-win.open { display: flex; }

    @media (max-width: 640px) {
      #pc-battle-hud .bh-topbar { grid-template-columns: 1fr auto; gap: 6px; padding: 8px 10px; }
      #pc-battle-hud .bh-order { display: none; }
      #pc-battle-hud .bh-side { width: 47vw; bottom: 12px; }
      #pc-battle-hud .bh-side.left { left: 25%; }
      #pc-battle-hud .bh-side.right { left: 75%; }
      #pc-battle-hud .bh-actor-wrap { margin-bottom: 12px; }
      #pc-battle-hud .bh-sprite { width: 108px; height: 122px; }
      #pc-battle-hud .bh-ground-shadow { width: 76px; height: 15px; }
      #pc-battle-hud .bh-aura-ring { width: 104px; height: 26px; bottom: -7px; }
      #pc-battle-hud .bh-plate { width: 168px; padding: 5px 7px 6px; }
      #pc-battle-hud .bh-name { font-size: 0.82rem; }
      #pc-battle-hud .bh-bar-wrap { height: 15px; }
      #pc-battle-hud .bh-bottom { padding: 8px 10px 10px; }
      #pc-battle-hud .bh-util { width: 100%; justify-content: space-between; }
      #pc-battle-hud .bh-util .bh-btn { flex: 1 1 0; text-align: center; padding: 8px 6px; font-size: 0.74rem; }
      #pc-battle-hud .bh-callout { font-size: 0.76rem; padding: 5px 12px; }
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

  const battleTrans = document.createElement("div");
  battleTrans.id = "pc-battle-trans";
  battleTrans.setAttribute("aria-hidden", "true");
  battleTrans.innerHTML = `
    <div class="bt-half l"></div>
    <div class="bt-half r"></div>
    <div class="bt-flash"></div>
    <div class="bt-clash">
      <div class="bt-kicker">Battle Start!</div>
      <div class="bt-names">
        <span class="bt-nm" id="bt-nm-a"></span>
        <span class="bt-vs">VS</span>
        <span class="bt-nm" id="bt-nm-b"></span>
      </div>
      <div class="bt-venue" id="bt-venue"></div>
    </div>`;
  document.body.appendChild(battleTrans);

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
  let battleDomReady = false;
  let battleLogOpen = false;
  let battleHelpOpen = false;
  let battleAnimGen = 0;
  let seenLogBattleId = null;
  let seenLogCount = 0;
  let battleQueue = [];
  let battleQueuePlaying = false;
  let battleSfxCtx = null;
  let battleSfxMuted = false;
  try { battleSfxMuted = localStorage.getItem("wb_battle_sfx_mute") === "1"; } catch {}
  let prevHpSnapshot = {};
  let prevStSnapshot = {};
  let battleUi = null;

  const STATUS_ICONS = { burn: "🔥", stun: "⚡", shield: "🛡️", bleed: "🩸", weaken: "⬇️" };
  const battlesUrl = () => `${apiBase}/api/worlds/${encodeURIComponent(window.__wbCurrentServerId || getCurrentServerId() || "")}/battles`;

  function focusBattleArena(battle) {
    const f0 = battle && battle.fighters && battle.fighters[0];
    if (f0 && f0.name) {
      (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(`${f0.name}@in`);
    }
  }

  function hexToRgba(hex, a) {
    if (!/^#[0-9a-fA-F]{6}$/.test(hex || "")) return `rgba(104,180,255,${a})`;
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    return `rgba(${r},${g},${b},${a})`;
  }

  function safeAura(hex) {
    return /^#[0-9a-fA-F]{6}$/.test(hex || "") ? hex : "#68b4ff";
  }

  function venueThemeClass(venue) {
    const v = String(venue || "").toLowerCase();
    if (/coast|beach|harbor|pier|bay|lighthouse|pacific/.test(v)) return "theme-coast";
    if (/forest|wood|pine|camp|hollow|grove|redwood/.test(v)) return "theme-forest";
    if (/frost|snow|ice|ski|mountain|crown|peak/.test(v)) return "theme-frost";
    if (/casino|bend|lucky|neon|lounge/.test(v)) return "theme-casino";
    if (/ghost|granite|ruin|haunt|crater|gulch/.test(v)) return "theme-ghost";
    if (/saloon|bar|tavern|sunset|desert|ranch/.test(v)) return "theme-sunset";
    return "";
  }

  function requestBattleFace(name) {
    if (!name || faces[name]) return;
    const q = (window.__wbFaceAsk = window.__wbFaceAsk || []);
    if (!q.includes(name)) q.push(name);
  }

  function requestBattleSprite(name, forceRefresh) {
    if (!name) return;
    if (forceRefresh) delete battleSpriteRequested[name];
    const prevUrl = battleSprites[name] || "";
    const q = (window.__wbSpriteAsk = window.__wbSpriteAsk || []);
    if (!q.includes(name)) q.push(name);

    if (!STANDALONE && !battleSpriteRequested[name]) {
      battleSpriteRequested[name] = true;
      const wid = window.__wbCurrentServerId || getCurrentServerId() || "";
      setTimeout(async () => {
        if (battleSprites[name] && (battleSprites[name] !== prevUrl || !forceRefresh)) return;
        try {
          const res = await fetch(`${apiBase}/api/worlds/${encodeURIComponent(wid)}/sprite.png?character=${encodeURIComponent(name)}&t=${Date.now()}`);
          if (!res.ok) return;
          const ct = res.headers.get("content-type") || "";
          if (!ct.includes("image/png")) return;
          const blob = await res.blob();
          const url = URL.createObjectURL(blob);
          battleSprites[name] = url;
          if (typeof window.__wbBattleSpriteUpdate === "function") window.__wbBattleSpriteUpdate(name, url);
        } catch {}
      }, 280);
    }
  }

  // Synthesized Web Audio SFX — zero external audio files required.
  function ensureSfxCtx() {
    if (battleSfxMuted) return null;
    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return null;
      if (!battleSfxCtx) battleSfxCtx = new Ctx();
      if (battleSfxCtx.state === "suspended") battleSfxCtx.resume().catch(() => {});
      return battleSfxCtx;
    } catch {
      return null;
    }
  }

  function playTone(ctx, type, f0, f1, dur, vol, delay) {
    const t0 = ctx.currentTime + (delay || 0);
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(f0, t0);
    if (f1 !== f0) osc.frequency.exponentialRampToValueAtTime(Math.max(30, f1), t0 + dur);
    gain.gain.setValueAtTime(0.0001, t0);
    gain.gain.linearRampToValueAtTime(vol, t0 + 0.015);
    gain.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(t0);
    osc.stop(t0 + dur + 0.03);
  }

  function playBattleSfx(kind) {
    const ctx = ensureSfxCtx();
    if (!ctx) return;
    try {
      if (kind === "light") {
        playTone(ctx, "triangle", 520, 160, 0.14, 0.12, 0);
        playTone(ctx, "sawtooth", 240, 90, 0.09, 0.06, 0.03);
      } else if (kind === "heavy") {
        playTone(ctx, "sawtooth", 210, 58, 0.24, 0.15, 0);
        playTone(ctx, "square", 110, 42, 0.22, 0.11, 0.02);
      } else if (kind === "tactical") {
        playTone(ctx, "sine", 540, 920, 0.16, 0.1, 0);
        playTone(ctx, "triangle", 760, 420, 0.22, 0.09, 0.09);
      } else if (kind === "ultimate") {
        playTone(ctx, "sawtooth", 180, 620, 0.18, 0.11, 0);
        playTone(ctx, "sawtooth", 280, 48, 0.48, 0.18, 0.16);
        playTone(ctx, "triangle", 980, 220, 0.34, 0.09, 0.18);
      } else if (kind === "recharge") {
        playTone(ctx, "sine", 320, 640, 0.24, 0.09, 0);
        playTone(ctx, "sine", 480, 880, 0.26, 0.08, 0.08);
      } else if (kind === "status") {
        playTone(ctx, "square", 260, 150, 0.14, 0.07, 0);
      } else if (kind === "victory") {
        playTone(ctx, "triangle", 523.25, 523.25, 0.18, 0.11, 0);
        playTone(ctx, "triangle", 659.25, 659.25, 0.18, 0.11, 0.12);
        playTone(ctx, "triangle", 783.99, 783.99, 0.18, 0.11, 0.24);
        playTone(ctx, "triangle", 1046.5, 1046.5, 0.42, 0.13, 0.36);
      } else if (kind === "intro") {
        playTone(ctx, "sawtooth", 140, 320, 0.2, 0.08, 0);
        playTone(ctx, "sawtooth", 220, 110, 0.36, 0.14, 0.14);
        playTone(ctx, "triangle", 440, 220, 0.32, 0.09, 0.16);
      }
    } catch {}
  }

  let prevDocTitle = "";
  let battleTransTimer = null;

  function playBattleIntroTransition(battle, onMid) {
    const fa = (battle && battle.fighters && battle.fighters[0]) || { name: "Fighter A", aura_color: "#68b4ff" };
    const fb = (battle && battle.fighters && battle.fighters[1]) || { name: "Fighter B", aura_color: "#ff7a59" };
    const nmA = battleTrans.querySelector("#bt-nm-a");
    const nmB = battleTrans.querySelector("#bt-nm-b");
    const venueEl = battleTrans.querySelector("#bt-venue");
    if (nmA) { nmA.textContent = fa.name; nmA.style.setProperty("--bt-col", safeAura(fa.aura_color)); }
    if (nmB) { nmB.textContent = fb.name; nmB.style.setProperty("--bt-col", safeAura(fb.aura_color)); }
    if (venueEl) venueEl.textContent = (battle && battle.venue_name) || "Battle Arena";

    if (battleTransTimer) { clearTimeout(battleTransTimer); battleTransTimer = null; }
    battleTrans.classList.remove("play");
    void battleTrans.offsetWidth;
    battleTrans.classList.add("play");
    playBattleSfx("intro");

    const gen = battleAnimGen;
    setTimeout(() => {
      if (gen === battleAnimGen && typeof onMid === "function") onMid();
    }, 240);
    battleTransTimer = setTimeout(() => {
      battleTrans.classList.remove("play");
      battleTransTimer = null;
    }, 950);
  }

  function islandSvg(tint) {
    const top = tint || "#68a357";
    return `<svg viewBox="0 0 240 58" preserveAspectRatio="none" aria-hidden="true">
      <path d="M18,22 L222,22 L200,48 L152,55 L92,52 L40,46 Z" fill="#6d4c33"/>
      <path d="M32,24 L108,24 L94,52 L40,46 Z" fill="#825b3d"/>
      <path d="M140,24 L218,24 L200,48 L152,55 Z" fill="#523722"/>
      <path d="M58,28 L78,44 L86,32 Z" fill="#462e1c" opacity="0.5"/>
      <path d="M150,28 L168,48 L182,34 Z" fill="#3a2516" opacity="0.55"/>
      <ellipse cx="120" cy="18" rx="112" ry="15" fill="${top}"/>
      <ellipse cx="120" cy="16" rx="100" ry="10" fill="rgba(255,255,255,0.2)"/>
      <ellipse cx="120" cy="22" rx="110" ry="7" fill="rgba(0,0,0,0.22)"/>
    </svg>`;
  }

  function ensureBattleStageDom() {
    if (battleDomReady) return;
    battleDomReady = true;

    battleHud.innerHTML = `
      <div class="bh-frame" role="dialog" aria-label="1v1 Battle Arena">
        <div class="bh-topbar">
          <div class="bh-venue-wrap">
            <div class="bh-venue" id="bh-venue">Arena</div>
            <div class="bh-turn-pill" id="bh-turn-pill">Turn 1</div>
          </div>
          <div class="bh-order" id="bh-order" aria-label="Turn order"></div>
          <div class="bh-ctrl">
            <button class="bh-ico" id="bh-mute" type="button" title="Toggle battle sound" aria-label="Toggle sound">🔊</button>
            <button class="bh-ico help" id="bh-help" type="button" title="How to fight" aria-label="How to fight">?</button>
            <button class="bh-ico" id="bh-arena" type="button" title="Switch match / Arena" aria-label="Battle Arena">${ICON_SWORDS}</button>
            <button class="bh-leave" id="bh-leave" type="button" title="Return to town">LEAVE</button>
            <div class="bh-help-pop" id="bh-help-pop">
              <b>How to command your fighter</b>
              <ul>
                <li>Type naturally — e.g. <i>"light attack"</i>, <i>"big slash"</i>, <i>"stun them"</i>, or <i>"big ultimate"</i>.</li>
                <li>Light strikes are free and restore Stamina.</li>
                <li>Tap <b>Recharge</b> anytime to recover Stamina.</li>
                <li>Weapon moves stay hidden — discover how your weapon fights!</li>
              </ul>
            </div>
          </div>
        </div>

        <div class="bh-stage" id="bh-stage">
          <svg class="bh-field-svg" viewBox="0 0 1280 720" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
            <defs>
              <radialGradient id="wbSunGlow" cx="50%" cy="18%" r="44%">
                <stop offset="0%" stop-color="#fff8d6" stop-opacity="0.78"/>
                <stop offset="100%" stop-color="#fff8d6" stop-opacity="0"/>
              </radialGradient>
              <linearGradient id="wbArenaFloor" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color="var(--ground-top, #d6b174)"/>
                <stop offset="52%" stop-color="var(--ground-mid, #b3894e)"/>
                <stop offset="100%" stop-color="var(--ground-bot, #78552e)"/>
              </linearGradient>
              <radialGradient id="wbFloorLight" cx="50%" cy="56%" r="52%">
                <stop offset="0%" stop-color="rgba(255,248,220,0.22)"/>
                <stop offset="100%" stop-color="rgba(0,0,0,0.34)"/>
              </radialGradient>
              <radialGradient id="wbTorchHalo" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="var(--torch-a, #ffe46b)" stop-opacity="0.7"/>
                <stop offset="45%" stop-color="var(--torch-b, #ff6a1a)" stop-opacity="0.28"/>
                <stop offset="100%" stop-color="var(--torch-b, #ff6a1a)" stop-opacity="0"/>
              </radialGradient>
            </defs>

            <!-- Sky glow & distant mountain peaks -->
            <rect width="1280" height="410" fill="url(#wbSunGlow)"/>
            <path d="M0,332 L120,210 L248,282 L390,178 L545,274 L650,208 L770,278 L935,172 L1115,264 L1280,204 L1280,350 L0,350 Z" fill="rgba(22,38,62,0.22)"/>
            <path d="M0,348 L190,260 L345,316 L510,236 L685,308 L875,232 L1065,304 L1280,248 L1280,362 L0,362 Z" fill="rgba(16,28,48,0.3)"/>

            <!-- Pine / woodland silhouette beyond arena wall -->
            <g fill="var(--grass-col, #568545)" opacity="0.62">
              <polygon points="35,346 58,282 81,346"/>
              <polygon points="72,346 92,294 112,346"/>
              <polygon points="196,346 218,286 240,346"/>
              <polygon points="234,346 254,300 274,346"/>
              <polygon points="300,346 320,288 340,346"/>
              <polygon points="480,346 502,292 524,346"/>
              <polygon points="520,346 538,304 556,346"/>
              <polygon points="726,346 746,296 766,346"/>
              <polygon points="762,346 786,282 810,346"/>
              <polygon points="940,346 962,290 984,346"/>
              <polygon points="1032,346 1054,284 1076,346"/>
              <polygon points="1186,346 1210,278 1234,346"/>
              <polygon points="1224,346 1246,296 1268,346"/>
            </g>

            <!-- Curved Stone Arena Perimeter Wall -->
            <path d="M0,336 Q640,308 1280,336 L1280,404 L0,404 Z" fill="var(--wall-col, #6f6659)"/>
            <path d="M0,336 Q640,308 1280,336 L1280,346 Q640,318 0,346 Z" fill="rgba(255,244,218,0.28)"/>
            <path d="M0,390 Q640,378 1280,390 L1280,408 L0,408 Z" fill="var(--wall-dark, #494138)"/>
            <!-- Masonry courses -->
            <g stroke="rgba(0,0,0,0.22)" stroke-width="2">
              <path d="M0,362 Q640,338 1280,362"/>
              <path d="M0,382 Q640,362 1280,382"/>
              <line x1="90" y1="336" x2="90" y2="362"/><line x1="210" y1="332" x2="210" y2="360"/>
              <line x1="330" y1="326" x2="330" y2="356"/><line x1="470" y1="320" x2="470" y2="352"/>
              <line x1="640" y1="316" x2="640" y2="348"/><line x1="810" y1="320" x2="810" y2="352"/>
              <line x1="950" y1="326" x2="950" y2="356"/><line x1="1070" y1="332" x2="1070" y2="360"/>
              <line x1="1190" y1="336" x2="1190" y2="362"/>
            </g>
            <!-- Arched alcoves & wooden spectator rail -->
            <g fill="rgba(20,16,14,0.42)">
              <path d="M262,390 L262,356 Q286,336 310,356 L310,390 Z"/>
              <path d="M518,386 L518,350 Q542,330 566,350 L566,386 Z"/>
              <path d="M714,386 L714,350 Q738,330 762,350 L762,386 Z"/>
              <path d="M970,390 L970,356 Q994,336 1018,356 L1018,390 Z"/>
            </g>
            <path d="M0,334 Q640,306 1280,334" stroke="#423020" stroke-width="5" fill="none" opacity="0.65"/>

            <!-- Waving Arena Pennant Banners -->
            <g class="bh-banner">
              <line x1="68" y1="264" x2="68" y2="394" stroke="#3c2a1e" stroke-width="5"/>
              <polygon points="68,266 118,280 68,296" fill="#c8372d"/>
              <polygon points="68,274 102,280 68,288" fill="#f5ca5c" opacity="0.72"/>
            </g>
            <g class="bh-banner b2">
              <line x1="1212" y1="264" x2="1212" y2="394" stroke="#3c2a1e" stroke-width="5"/>
              <polygon points="1212,266 1162,280 1212,296" fill="#2c6eb8"/>
              <polygon points="1212,274 1178,280 1212,288" fill="#d9e8ff" opacity="0.72"/>
            </g>
            <g class="bh-banner b2">
              <line x1="640" y1="242" x2="640" y2="378" stroke="#3c2a1e" stroke-width="4"/>
              <polygon points="640,244 684,256 640,268" fill="#d49e2a"/>
            </g>

            <!-- 4 Stone Torch Pillars with animated fire -->
            <g>
              <!-- Pillar 1 (x=150) -->
              <rect x="134" y="316" width="32" height="92" rx="3" fill="var(--wall-col, #6f6659)" stroke="rgba(0,0,0,0.35)" stroke-width="2"/>
              <rect x="128" y="308" width="44" height="10" rx="2" fill="var(--wall-dark, #494138)"/>
              <circle cx="150" cy="292" r="46" fill="url(#wbTorchHalo)"/>
              <path d="M138,308 L162,308 L158,318 L142,318 Z" fill="#2b2624"/>
              <path class="bh-torch-flame" d="M150,276 Q162,294 156,308 L144,308 Q138,294 150,276 Z" fill="var(--torch-b, #ff6a1a)"/>
              <path class="bh-torch-flame f2" d="M150,285 Q156,296 153,306 L147,306 Q144,296 150,285 Z" fill="var(--torch-a, #ffe46b)"/>
              <!-- Pillar 2 (x=410) -->
              <rect x="396" y="310" width="28" height="84" rx="3" fill="var(--wall-col, #6f6659)" stroke="rgba(0,0,0,0.35)" stroke-width="2"/>
              <rect x="391" y="302" width="38" height="10" rx="2" fill="var(--wall-dark, #494138)"/>
              <circle cx="410" cy="288" r="42" fill="url(#wbTorchHalo)"/>
              <path d="M399,302 L421,302 L417,312 L403,312 Z" fill="#2b2624"/>
              <path class="bh-torch-flame f3" d="M410,272 Q421,288 415,302 L405,302 Q399,288 410,272 Z" fill="var(--torch-b, #ff6a1a)"/>
              <path class="bh-torch-flame" d="M410,281 Q416,291 413,300 L407,300 Q404,291 410,281 Z" fill="var(--torch-a, #ffe46b)"/>
              <!-- Pillar 3 (x=870) -->
              <rect x="856" y="310" width="28" height="84" rx="3" fill="var(--wall-col, #6f6659)" stroke="rgba(0,0,0,0.35)" stroke-width="2"/>
              <rect x="851" y="302" width="38" height="10" rx="2" fill="var(--wall-dark, #494138)"/>
              <circle cx="870" cy="288" r="42" fill="url(#wbTorchHalo)"/>
              <path d="M859,302 L881,302 L877,312 L863,312 Z" fill="#2b2624"/>
              <path class="bh-torch-flame f4" d="M870,272 Q881,288 875,302 L865,302 Q859,288 870,272 Z" fill="var(--torch-b, #ff6a1a)"/>
              <path class="bh-torch-flame f2" d="M870,281 Q876,291 873,300 L867,300 Q864,291 870,281 Z" fill="var(--torch-a, #ffe46b)"/>
              <!-- Pillar 4 (x=1130) -->
              <rect x="1114" y="316" width="32" height="92" rx="3" fill="var(--wall-col, #6f6659)" stroke="rgba(0,0,0,0.35)" stroke-width="2"/>
              <rect x="1108" y="308" width="44" height="10" rx="2" fill="var(--wall-dark, #494138)"/>
              <circle cx="1130" cy="292" r="46" fill="url(#wbTorchHalo)"/>
              <path d="M1118,308 L1142,308 L1138,318 L1122,318 Z" fill="#2b2624"/>
              <path class="bh-torch-flame f2" d="M1130,276 Q1142,294 1136,308 L1124,308 Q1118,294 1130,276 Z" fill="var(--torch-b, #ff6a1a)"/>
              <path class="bh-torch-flame f3" d="M1130,285 Q1136,296 1133,306 L1127,306 Q1124,296 1130,285 Z" fill="var(--torch-a, #ffe46b)"/>
            </g>

            <!-- Full Perspective Battle Field Ground -->
            <rect x="0" y="394" width="1280" height="326" fill="url(#wbArenaFloor)"/>
            <rect x="0" y="394" width="1280" height="326" fill="url(#wbFloorLight)"/>
            <!-- Grass & rubble trim along perimeter wall base -->
            <g fill="var(--grass-col, #568545)">
              <path d="M0,406 Q28,390 54,406 Q80,394 108,408 L108,414 L0,414 Z"/>
              <path d="M196,406 Q226,392 258,406 Q284,394 316,408 L316,412 L196,412 Z"/>
              <path d="M960,406 Q990,392 1022,406 Q1048,394 1082,408 L1082,412 L960,412 Z"/>
              <path d="M1168,406 Q1204,390 1240,406 Q1260,394 1280,404 L1280,414 L1168,414 Z"/>
            </g>

            <!-- Inscribed Perspective Duel Arena Circle -->
            <ellipse cx="640" cy="540" rx="458" ry="118" fill="rgba(255,244,210,0.08)" stroke="var(--ring-col, rgba(255,240,192,0.56))" stroke-width="6"/>
            <ellipse cx="640" cy="540" rx="420" ry="102" fill="none" stroke="rgba(0,0,0,0.22)" stroke-width="3" stroke-dasharray="18 12"/>
            <ellipse cx="640" cy="540" rx="112" ry="30" fill="none" stroke="var(--ring-col, rgba(255,240,192,0.5))" stroke-width="4"/>
            <line x1="640" y1="422" x2="640" y2="658" stroke="var(--ring-col, rgba(255,240,192,0.44))" stroke-width="4" stroke-dasharray="14 10"/>
            <!-- Subtle crossed-swords crest painted on the center dirt -->
            <g stroke="var(--ring-col, rgba(255,240,192,0.34))" stroke-width="5" stroke-linecap="round" opacity="0.72">
              <line x1="612" y1="528" x2="668" y2="552"/>
              <line x1="668" y1="528" x2="612" y2="552"/>
            </g>

            <!-- Scattered stones / dirt scuff marks for grounded depth -->
            <g fill="rgba(0,0,0,0.18)">
              <ellipse cx="148" cy="510" rx="16" ry="5"/>
              <ellipse cx="212" cy="602" rx="22" ry="6"/>
              <ellipse cx="384" cy="466" rx="14" ry="4"/>
              <ellipse cx="486" cy="628" rx="19" ry="5"/>
              <ellipse cx="792" cy="468" rx="16" ry="4"/>
              <ellipse cx="904" cy="622" rx="21" ry="6"/>
              <ellipse cx="1090" cy="524" rx="18" ry="5"/>
              <ellipse cx="1146" cy="598" rx="14" ry="4"/>
            </g>
            <!-- Soft foreground corner framing -->
            <path d="M0,620 L118,684 L0,720 Z" fill="rgba(22,16,12,0.38)"/>
            <path d="M1280,618 L1162,684 L1280,720 Z" fill="rgba(22,16,12,0.38)"/>
          </svg>
          <div class="bh-cloud c1"></div>
          <div class="bh-cloud c2"></div>
          <div class="bh-cloud c3"></div>
          <div class="bh-motes">
            <span class="bh-mote" style="left:12%;top:36%;animation-duration:4.1s"></span>
            <span class="bh-mote" style="left:32%;top:28%;animation-duration:5.2s;animation-delay:-1.2s"></span>
            <span class="bh-mote" style="left:50%;top:32%;animation-duration:4.7s;animation-delay:-2.1s"></span>
            <span class="bh-mote" style="left:68%;top:26%;animation-duration:3.8s;animation-delay:-0.7s"></span>
            <span class="bh-mote" style="left:86%;top:38%;animation-duration:4.9s;animation-delay:-1.8s"></span>
          </div>
          <div class="bh-spotlight" id="bh-spotlight"></div>
          <div class="bh-center-vs">VS</div>

          <div class="bh-field-actors">
            <div class="bh-side left" id="bh-side-0">
              <div class="bh-actor-wrap bob" id="bh-actor-0">
                <div class="bh-win-rays"></div>
                <div class="bh-turn-arrow">▼</div>
                <div class="bh-sprite" id="bh-sprite-0"><span class="bh-sprite-loading"></span><div class="bh-shield-dome"></div></div>
                <div class="bh-ko-stamp">KO</div>
                <div class="bh-ground-shadow"></div>
                <div class="bh-aura-ring"></div>
              </div>
              <div class="bh-plate">
                <div class="bh-name" id="bh-name-0"></div>
                <div class="bh-wp" id="bh-wp-0"></div>
                <div class="bh-bar-wrap">
                  <div class="bh-hp-trail" id="bh-hpt-0" style="width:100%"></div>
                  <div class="bh-hp-fill" id="bh-hpf-0" style="width:100%"></div>
                  <div class="bh-bar-txt" id="bh-hptxt-0">HP</div>
                </div>
                <div class="bh-st-wrap">
                  <div class="bh-st-fill" id="bh-stf-0" style="width:100%"></div>
                  <div class="bh-st-txt" id="bh-sttxt-0">ST</div>
                </div>
                <div class="bh-statuses" id="bh-sts-0"></div>
              </div>
            </div>

            <div class="bh-side right" id="bh-side-1">
              <div class="bh-actor-wrap bob" id="bh-actor-1">
                <div class="bh-win-rays"></div>
                <div class="bh-turn-arrow">▼</div>
                <div class="bh-sprite" id="bh-sprite-1"><span class="bh-sprite-loading"></span><div class="bh-shield-dome"></div></div>
                <div class="bh-ko-stamp">KO</div>
                <div class="bh-ground-shadow"></div>
                <div class="bh-aura-ring"></div>
              </div>
              <div class="bh-plate">
                <div class="bh-name" id="bh-name-1"></div>
                <div class="bh-wp" id="bh-wp-1"></div>
                <div class="bh-bar-wrap">
                  <div class="bh-hp-trail" id="bh-hpt-1" style="width:100%"></div>
                  <div class="bh-hp-fill" id="bh-hpf-1" style="width:100%"></div>
                  <div class="bh-bar-txt" id="bh-hptxt-1">HP</div>
                </div>
                <div class="bh-st-wrap">
                  <div class="bh-st-fill" id="bh-stf-1" style="width:100%"></div>
                  <div class="bh-st-txt" id="bh-sttxt-1">ST</div>
                </div>
                <div class="bh-statuses" id="bh-sts-1"></div>
              </div>
            </div>
          </div>

          <div class="bh-flash" id="bh-flash"></div>
          <div class="bh-vfx-layer" id="bh-vfx"></div>
        </div>

        <div class="bh-bottom">
          <div class="bh-bottom-inner">
            <div class="bh-ticker">
              <div class="bh-ticker-txt" id="bh-ticker-txt">The duel begins!</div>
              <button class="bh-log-toggle" id="bh-log-toggle" type="button">Log</button>
            </div>
            <div class="bh-log-drawer" id="bh-log-drawer"></div>

            <div class="bh-cmd-bar" id="bh-cmd-bar">
              <form class="bh-form" id="bh-form">
                <input id="bh-input" maxlength="200" autocomplete="off" placeholder='Command your fighter (e.g. "light attack", "big slash", "big ultimate")' />
                <button class="bh-btn pri" id="bh-send" type="submit">GO!</button>
              </form>
              <div class="bh-util">
                <button class="bh-btn recharge" id="bh-recharge" type="button" title="Restore Stamina">🔋 Recharge</button>
                <button class="bh-btn" id="bh-auto" type="button">▶ Auto</button>
                <button class="bh-btn warn" id="bh-flee" type="button">Forfeit</button>
              </div>
            </div>
            <div class="bh-msg" id="bh-msg"></div>

            <div class="bh-win" id="bh-win">
              <span id="bh-win-txt"></span>
              <span style="display:flex;gap:6px;flex-wrap:wrap">
                <button class="bh-btn pri" id="bh-rematch" type="button">Rematch</button>
                <button class="bh-btn" id="bh-new-match" type="button">New Match</button>
                <button class="bh-btn" id="bh-done" type="button">Leave</button>
              </span>
            </div>
          </div>
        </div>
      </div>`;

    battleUi = {
      venue: battleHud.querySelector("#bh-venue"),
      turnPill: battleHud.querySelector("#bh-turn-pill"),
      order: battleHud.querySelector("#bh-order"),
      mute: battleHud.querySelector("#bh-mute"),
      help: battleHud.querySelector("#bh-help"),
      helpPop: battleHud.querySelector("#bh-help-pop"),
      arena: battleHud.querySelector("#bh-arena"),
      leave: battleHud.querySelector("#bh-leave"),
      stage: battleHud.querySelector("#bh-stage"),
      spotlight: battleHud.querySelector("#bh-spotlight"),
      flash: battleHud.querySelector("#bh-flash"),
      vfx: battleHud.querySelector("#bh-vfx"),
      sides: [battleHud.querySelector("#bh-side-0"), battleHud.querySelector("#bh-side-1")],
      actors: [battleHud.querySelector("#bh-actor-0"), battleHud.querySelector("#bh-actor-1")],
      sprites: [battleHud.querySelector("#bh-sprite-0"), battleHud.querySelector("#bh-sprite-1")],
      names: [battleHud.querySelector("#bh-name-0"), battleHud.querySelector("#bh-name-1")],
      wps: [battleHud.querySelector("#bh-wp-0"), battleHud.querySelector("#bh-wp-1")],
      hpt: [battleHud.querySelector("#bh-hpt-0"), battleHud.querySelector("#bh-hpt-1")],
      hpf: [battleHud.querySelector("#bh-hpf-0"), battleHud.querySelector("#bh-hpf-1")],
      hptxt: [battleHud.querySelector("#bh-hptxt-0"), battleHud.querySelector("#bh-hptxt-1")],
      stf: [battleHud.querySelector("#bh-stf-0"), battleHud.querySelector("#bh-stf-1")],
      sttxt: [battleHud.querySelector("#bh-sttxt-0"), battleHud.querySelector("#bh-sttxt-1")],
      sts: [battleHud.querySelector("#bh-sts-0"), battleHud.querySelector("#bh-sts-1")],
      tickerTxt: battleHud.querySelector("#bh-ticker-txt"),
      logToggle: battleHud.querySelector("#bh-log-toggle"),
      logDrawer: battleHud.querySelector("#bh-log-drawer"),
      cmdBar: battleHud.querySelector("#bh-cmd-bar"),
      form: battleHud.querySelector("#bh-form"),
      input: battleHud.querySelector("#bh-input"),
      send: battleHud.querySelector("#bh-send"),
      recharge: battleHud.querySelector("#bh-recharge"),
      auto: battleHud.querySelector("#bh-auto"),
      flee: battleHud.querySelector("#bh-flee"),
      msg: battleHud.querySelector("#bh-msg"),
      win: battleHud.querySelector("#bh-win"),
      winTxt: battleHud.querySelector("#bh-win-txt"),
      rematch: battleHud.querySelector("#bh-rematch"),
      newMatch: battleHud.querySelector("#bh-new-match"),
      done: battleHud.querySelector("#bh-done"),
    };

    const syncMuteBtn = () => {
      battleUi.mute.textContent = battleSfxMuted ? "🔇" : "🔊";
      battleUi.mute.title = battleSfxMuted ? "Unmute battle sound" : "Mute battle sound";
    };
    syncMuteBtn();

    battleUi.mute.addEventListener("click", () => {
      battleSfxMuted = !battleSfxMuted;
      try { localStorage.setItem("wb_battle_sfx_mute", battleSfxMuted ? "1" : "0"); } catch {}
      syncMuteBtn();
    });
    battleUi.help.addEventListener("click", () => {
      battleHelpOpen = !battleHelpOpen;
      battleUi.helpPop.classList.toggle("open", battleHelpOpen);
    });
    battleUi.arena.addEventListener("click", () => {
      if (typeof window.__wbOpenArena === "function") window.__wbOpenArena();
    });
    battleUi.leave.addEventListener("click", closeBattleHud);
    battleUi.done.addEventListener("click", closeBattleHud);
    battleUi.newMatch.addEventListener("click", () => {
      if (typeof window.__wbOpenArena === "function") window.__wbOpenArena();
    });
    battleUi.logToggle.addEventListener("click", () => {
      battleLogOpen = !battleLogOpen;
      battleUi.logDrawer.classList.toggle("open", battleLogOpen);
      battleUi.logToggle.textContent = battleLogOpen ? "Hide Log" : "Log";
    });

    battleUi.rematch.addEventListener("click", async () => {
      if (battleBusy || !curBattle) return;
      const fa = curBattle.fighters[0], fb = curBattle.fighters[1];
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

    battleUi.form.addEventListener("submit", (e) => {
      e.preventDefault();
      runBattleCmd(battleUi.input.value, true);
    });
    battleUi.recharge.addEventListener("click", () => runBattleCmd("Recharge", false));
    battleUi.flee.addEventListener("click", () => runBattleCmd("flee", false));
    battleUi.auto.addEventListener("click", toggleAutoPlay);

    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && battleHud.classList.contains("open") && !battlePick.classList.contains("open")) {
        e.stopPropagation();
        if (battleHelpOpen) {
          battleHelpOpen = false;
          battleUi.helpPop.classList.remove("open");
        } else {
          closeBattleHud();
        }
      }
    }, true);
  }

  function paintSpriteEl(el, name) {
    if (!el) return;
    const url = battleSprites[name] || "";
    const curImg = el.querySelector(".bh-sprite-img");
    if (url) {
      if (!curImg || curImg.getAttribute("src") !== url) {
        el.innerHTML = `<img class="bh-sprite-img" src="${escapeHtml(url)}" alt="${escapeHtml(name || "")}"><div class="bh-shield-dome"></div>`;
      }
    } else if (!curImg && !el.querySelector(".bh-sprite-loading")) {
      el.innerHTML = `<span class="bh-sprite-loading"></span><div class="bh-shield-dome"></div>`;
    }
  }

  window.__wbBattleSpriteUpdate = (name, url) => {
    if (!battleDomReady || !curBattle || !url) return;
    curBattle.fighters.forEach((f, idx) => {
      if (f.name === name) paintSpriteEl(battleUi.sprites[idx], name);
    });
    renderTurnOrder(curBattle);
  };

  window.__wbBattleFaceUpdate = (name, url) => {
    if (!battleDomReady || !curBattle || !url) return;
    renderTurnOrder(curBattle);
  };

  function renderTurnOrder(b) {
    if (!battleUi) return;
    const fa = b.fighters[0];
    const fb = b.fighters[1];
    const startIdx = b.turn_unit_id === fb.unit_id ? 1 : 0;
    const parts = [];
    for (let i = 0; i < 6; i++) {
      const f = i % 2 === 0 ? b.fighters[startIdx] : b.fighters[1 - startIdx];
      const spUrl = battleSprites[f.name] || "";
      const fcUrl = faces[f.name] || "";
      const url = spUrl || fcUrl;
      const fit = spUrl ? "contain" : "cover";
      const inner = url ? `<img src="${escapeHtml(url)}" alt="" style="object-fit:${fit}">` : escapeHtml((f.name || "?").charAt(0).toUpperCase());
      const cls = !b.finished && i === 0 ? "bh-ord-slot active" : "bh-ord-slot";
      parts.push(`<span class="${cls}" title="${escapeHtml(f.name)}" style="border-color:${i === 0 && !b.finished ? "#93ff6e" : safeAura(f.aura_color)}">${inner}</span>`);
      if (i < 5) parts.push(`<span class="bh-ord-arrow">›</span>`);
    }
    battleUi.order.innerHTML = parts.join("");
  }

  // Generic callout label strictly derived from entry.kind — NEVER exposes secret weapon abilities!
  function calloutInfoFor(entry) {
    const k = String((entry && entry.kind) || "").toLowerCase();
    if (k === "ultimate") return { label: "🔥 ULTIMATE UNLEASHED!", cls: "ultimate" };
    if (k === "heavy") return { label: "💥 HEAVY SLASH!", cls: "heavy" };
    if (k === "tactical") return { label: "✨ SPECIAL MOVE!", cls: "tactical" };
    if (k === "light") return { label: "⚡ QUICK STRIKE!", cls: "light" };
    if (k === "recharge") return { label: "🔋 RECHARGE!", cls: "recharge" };
    if (k === "status") {
      const s = String((entry && entry.summary) || "").toLowerCase();
      if (s.includes("burn")) return { label: "🔥 BURN DAMAGE!", cls: "tactical" };
      if (s.includes("bleed")) return { label: "🩸 BLEED DAMAGE!", cls: "tactical" };
      if (s.includes("stun")) return { label: "⚡ STUNNED!", cls: "tactical" };
      return { label: "✨ STATUS EFFECT!", cls: "tactical" };
    }
    return null;
  }

  function actorCenterPercent(sideIdx) {
    if (battleUi && battleUi.stage && battleUi.sprites && battleUi.sprites[sideIdx]) {
      const sr = battleUi.stage.getBoundingClientRect();
      const pr = battleUi.sprites[sideIdx].getBoundingClientRect();
      if (sr.width > 0 && sr.height > 0 && pr.width > 0 && pr.height > 0) {
        return {
          x: ((pr.left + pr.width / 2 - sr.left) / sr.width) * 100,
          y: ((pr.top + pr.height * 0.48 - sr.top) / sr.height) * 100,
          feetY: ((pr.bottom - sr.top) / sr.height) * 100,
        };
      }
    }
    return { x: sideIdx === 0 ? 26 : 74, y: 52, feetY: 70 };
  }

  function clearAnimClass(el, cls, delay) {
    setTimeout(() => { if (el) el.classList.remove(cls); }, delay);
  }

  function spawnPopup(xPct, yPct, text, cls) {
    if (!battleUi) return;
    const p = document.createElement("div");
    p.className = `bh-popup${cls ? " " + cls : ""}`;
    p.style.left = `${xPct}%`;
    p.style.top = `${yPct}%`;
    p.textContent = text;
    battleUi.vfx.appendChild(p);
    setTimeout(() => p.remove(), 1120);
  }

  function spawnBurstFx(sideIdx, kind, statusLabel) {
    if (!battleUi) return;
    const pos = actorCenterPercent(sideIdx);
    const wrap = document.createElement("div");
    wrap.className = "bh-fx-burst";
    wrap.style.left = `${pos.x}%`;
    wrap.style.top = `${pos.y}%`;

    const st = String(statusLabel || "").toLowerCase();
    let color = "#fff4b8";
    let accent = "#ff7a33";
    let sparkCount = 6;
    if (kind === "light") { color = "#fff8dc"; accent = "#68d8ff"; sparkCount = 6; }
    else if (kind === "heavy") { color = "#ffd95e"; accent = "#ff5a26"; sparkCount = 10; }
    else if (kind === "ultimate") { color = "#fff3a0"; accent = "#ff3b2f"; sparkCount = 16; }
    else if (kind === "tactical") {
      sparkCount = 10;
      if (st.includes("stun")) { color = "#fff366"; accent = "#38d9ff"; }
      else if (st.includes("burn")) { color = "#ffbe3b"; accent = "#ff3b0d"; }
      else if (st.includes("shield")) { color = "#9eeeff"; accent = "#1c8eff"; }
      else if (st.includes("bleed")) { color = "#ff5978"; accent = "#990f28"; }
      else if (st.includes("weaken")) { color = "#e09cff"; accent = "#6c1fd6"; }
      else { color = "#9affb8"; accent = "#29d678"; }
    }

    if (kind === "recharge") {
      const beam = document.createElement("div");
      beam.className = "bh-fx-beam";
      beam.style.left = `${pos.x}%`;
      beam.style.top = `${pos.y + 8}%`;
      battleUi.vfx.appendChild(beam);
      setTimeout(() => beam.remove(), 760);
      sparkCount = 10;
      color = "#a8f0ff";
      accent = "#249bff";
    } else if (kind === "light") {
      wrap.innerHTML = `<svg viewBox="0 0 170 170"><path class="bh-fx-slash" d="M26,136 Q86,82 146,34" fill="none" stroke="${color}" stroke-width="10" stroke-linecap="round"/><path class="bh-fx-slash" d="M32,130 Q86,86 140,40" fill="none" stroke="${accent}" stroke-width="4" stroke-linecap="round"/></svg>`;
    } else if (kind === "heavy") {
      wrap.innerHTML = `<svg viewBox="0 0 170 170">
        <circle class="bh-fx-ring" cx="85" cy="85" r="52" fill="none" stroke="${color}" stroke-width="6"/>
        <path class="bh-fx-slash" d="M18,142 L152,28" fill="none" stroke="${color}" stroke-width="14" stroke-linecap="round"/>
        <path class="bh-fx-slash" d="M24,34 L148,138" fill="none" stroke="${accent}" stroke-width="10" stroke-linecap="round"/>
      </svg>`;
    } else if (kind === "ultimate") {
      wrap.innerHTML = `<svg viewBox="0 0 170 170">
        <circle class="bh-fx-ring" cx="85" cy="85" r="66" fill="none" stroke="${accent}" stroke-width="10"/>
        <circle class="bh-fx-ring" cx="85" cy="85" r="44" fill="none" stroke="${color}" stroke-width="8" style="animation-delay:0.08s"/>
        <path class="bh-fx-slash" d="M8,154 L162,16" fill="none" stroke="${color}" stroke-width="18" stroke-linecap="round"/>
        <path class="bh-fx-slash" d="M16,18 L156,154" fill="none" stroke="${accent}" stroke-width="14" stroke-linecap="round"/>
      </svg>`;
    } else if (kind === "tactical" && st.includes("shield")) {
      wrap.innerHTML = `<svg viewBox="0 0 170 170">
        <polygon class="bh-fx-ring" points="85,18 142,46 132,114 85,152 38,114 28,46" fill="rgba(78,198,255,0.22)" stroke="${color}" stroke-width="7"/>
      </svg>`;
    } else if (kind === "tactical" && st.includes("stun")) {
      wrap.innerHTML = `<svg viewBox="0 0 170 170">
        <polyline class="bh-fx-slash" points="98,8 60,78 96,78 68,160" fill="none" stroke="${color}" stroke-width="12" stroke-linejoin="round" stroke-linecap="round"/>
        <circle class="bh-fx-ring" cx="85" cy="85" r="48" fill="none" stroke="${accent}" stroke-width="5"/>
      </svg>`;
    } else {
      wrap.innerHTML = `<svg viewBox="0 0 170 170">
        <circle class="bh-fx-ring" cx="85" cy="85" r="50" fill="none" stroke="${color}" stroke-width="7"/>
        <circle class="bh-fx-ring" cx="85" cy="85" r="30" fill="none" stroke="${accent}" stroke-width="5" style="animation-delay:0.06s"/>
      </svg>`;
    }

    for (let i = 0; i < sparkCount; i++) {
      const ang = (Math.PI * 2 * i) / sparkCount + (Math.random() - 0.5) * 0.35;
      const dist = (kind === "ultimate" ? 95 : kind === "heavy" ? 72 : 56) + Math.random() * 26;
      const sp = document.createElement("span");
      sp.className = "bh-fx-spark";
      sp.style.left = "50%";
      sp.style.top = "50%";
      sp.style.background = i % 2 === 0 ? color : accent;
      sp.style.boxShadow = `0 0 8px ${sp.style.background}`;
      sp.style.setProperty("--dx", `${Math.round(Math.cos(ang) * dist)}px`);
      sp.style.setProperty("--dy", `${Math.round(Math.sin(ang) * dist)}px`);
      wrap.appendChild(sp);
    }

    battleUi.vfx.appendChild(wrap);
    setTimeout(() => wrap.remove(), 660);
  }

  function spawnVictoryConfetti() {
    if (!battleUi) return;
    const colors = ["#ffe84d", "#ff6b6b", "#5ce1e6", "#7dff8b", "#d08aff", "#fff"];
    for (let i = 0; i < 28; i++) {
      const c = document.createElement("span");
      c.className = "bh-confetti";
      c.style.left = `${4 + Math.random() * 92}%`;
      c.style.top = `${-6 - Math.random() * 40}px`;
      c.style.background = colors[i % colors.length];
      c.style.animationDelay = `${Math.random() * 0.55}s`;
      c.style.animationDuration = `${1.45 + Math.random() * 0.9}s`;
      battleUi.vfx.appendChild(c);
      setTimeout(() => c.remove(), 2900);
    }
  }

  function spawnGroundDust(xPct, feetYPct, count) {
    if (!battleUi) return;
    const n = count || 5;
    for (let i = 0; i < n; i++) {
      const d = document.createElement("span");
      d.className = "bh-fx-dust";
      d.style.left = `${xPct + (Math.random() - 0.5) * 6}%`;
      d.style.top = `${feetYPct + (Math.random() - 0.5) * 2}%`;
      d.style.setProperty("--dx", `${Math.round((Math.random() - 0.5) * 76)}px`);
      battleUi.vfx.appendChild(d);
      setTimeout(() => d.remove(), 580);
    }
  }

  function spawnProjectileFx(fromIdx, toIdx, statusLabel, onHit) {
    if (!battleUi) { if (onHit) onHit(); return; }
    const from = actorCenterPercent(fromIdx);
    const to = actorCenterPercent(toIdx);
    const st = String(statusLabel || "").toLowerCase();
    let c1 = "#ffe866", c2 = "#ff6a22";
    if (st.includes("stun")) { c1 = "#fff880"; c2 = "#29c7ff"; }
    else if (st.includes("burn")) { c1 = "#ffcf40"; c2 = "#ff2e00"; }
    else if (st.includes("bleed")) { c1 = "#ff6688"; c2 = "#9e0a24"; }
    else if (st.includes("weaken")) { c1 = "#e3a6ff"; c2 = "#6d18cc"; }
    else if (!st) { c1 = "#a6ffcf"; c2 = "#1bb87e"; }

    const orb = document.createElement("div");
    orb.className = "bh-fx-proj";
    orb.style.setProperty("--pc1", c1);
    orb.style.setProperty("--pc2", c2);
    orb.style.left = `${from.x}%`;
    orb.style.top = `${from.y}%`;
    battleUi.vfx.appendChild(orb);
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        orb.style.left = `${to.x}%`;
        orb.style.top = `${to.y}%`;
      });
    });
    setTimeout(() => {
      orb.remove();
      if (typeof onHit === "function") onHit();
    }, 240);
  }

  function playLogEntryVfx(entry, battle) {
    if (!battleUi || !entry || !battle) return;
    const kind = String(entry.kind || "").toLowerCase();
    const actorIdx = battle.fighters.findIndex((f) => f.name === entry.actor);
    const atkIdx = actorIdx >= 0 ? actorIdx : 0;
    const defIdx = 1 - atkIdx;
    const dmg = Number(entry.damage) || 0;
    const heal = Number(entry.healed) || 0;
    const stApplied = entry.status_applied || "";

    const info = calloutInfoFor(entry);
    if (info) {
      const oldCall = battleUi.vfx.querySelector(".bh-callout");
      if (oldCall) oldCall.remove();
      const call = document.createElement("div");
      call.className = `bh-callout ${info.cls}`;
      call.textContent = info.label;
      battleUi.vfx.appendChild(call);
      setTimeout(() => call.remove(), 1250);
    }

    if (kind === "light" || kind === "heavy" || kind === "tactical" || kind === "ultimate") {
      playBattleSfx(kind);
      const atkEl = battleUi.actors[atkIdx];
      const defEl = battleUi.actors[defIdx];
      const isSelfShield = kind === "tactical" && String(stApplied).toLowerCase().includes("shield") && dmg <= 0;
      const fxSide = isSelfShield ? atkIdx : defIdx;

      const applyImpact = () => {
        if (!battleUi) return;
        spawnBurstFx(fxSide, kind, stApplied);
        const dp = actorCenterPercent(fxSide);
        if (dmg > 0) {
          spawnGroundDust(dp.x, dp.feetY, kind === "ultimate" ? 9 : kind === "heavy" ? 6 : 4);
          defEl.classList.remove("hit-recoil");
          void defEl.offsetWidth;
          defEl.classList.add("hit-recoil");
          clearAnimClass(defEl, "hit-recoil", 400);
          spawnPopup(dp.x, dp.y - 12, `-${fmt(dmg)}${kind === "ultimate" || kind === "heavy" ? "!" : ""}`, kind === "ultimate" ? "ultimate" : kind === "heavy" ? "heavy" : "");
        }
        if (heal > 0) {
          const ap = actorCenterPercent(atkIdx);
          spawnPopup(ap.x, ap.y - 14, `+${fmt(heal)} HP`, "heal");
        }
        if (stApplied) {
          spawnPopup(dp.x, dp.y + 8, `${STATUS_ICONS[stApplied.toLowerCase()] || "✨"} ${String(stApplied).toUpperCase()}!`, "status");
        }
        if (kind === "heavy" || kind === "tactical") {
          battleUi.stage.classList.remove("shake-med", "shake-big");
          void battleUi.stage.offsetWidth;
          battleUi.stage.classList.add("shake-med");
          clearAnimClass(battleUi.stage, "shake-med", 360);
        } else if (kind === "ultimate") {
          battleUi.stage.classList.remove("shake-med", "shake-big");
          void battleUi.stage.offsetWidth;
          battleUi.stage.classList.add("shake-big");
          clearAnimClass(battleUi.stage, "shake-big", 580);
          battleUi.flash.style.background = "radial-gradient(circle, rgba(255,246,190,0.9) 0%, rgba(255,110,20,0.55) 55%, rgba(160,12,12,0.4) 100%)";
          battleUi.flash.classList.remove("go");
          void battleUi.flash.offsetWidth;
          battleUi.flash.classList.add("go");
        }
      };

      if (kind === "tactical" && !isSelfShield) {
        // Launch elemental projectile across the battlefield dirt
        const ap = actorCenterPercent(atkIdx);
        spawnGroundDust(ap.x, ap.feetY, 3);
        spawnProjectileFx(atkIdx, defIdx, stApplied, applyImpact);
      } else if (isSelfShield) {
        applyImpact();
      } else {
        // Physically sprint across the battlefield to meet the opponent
        const ar = atkEl.getBoundingClientRect();
        const dr = defEl.getBoundingClientRect();
        const dashDx = Math.round(((dr.left + dr.width / 2) - (ar.left + ar.width / 2)) * 0.72);
        atkEl.style.setProperty("--dash-x", `${dashDx}px`);
        const ap = actorCenterPercent(atkIdx);
        spawnGroundDust(ap.x, ap.feetY, 5);
        atkEl.classList.remove("lunge-r", "lunge-l");
        void atkEl.offsetWidth;
        atkEl.classList.add(atkIdx === 0 ? "lunge-r" : "lunge-l");
        clearAnimClass(atkEl, atkIdx === 0 ? "lunge-r" : "lunge-l", 500);
        setTimeout(applyImpact, 160);
      }
    } else if (kind === "recharge") {
      playBattleSfx("recharge");
      spawnBurstFx(atkIdx, "recharge", "");
      const ap = actorCenterPercent(atkIdx);
      spawnGroundDust(ap.x, ap.feetY, 4);
      spawnPopup(ap.x, ap.y - 12, "+40 ST", "stamina");
    } else if (kind === "status") {
      playBattleSfx("status");
      const p = actorCenterPercent(atkIdx);
      if (dmg > 0) {
        battleUi.actors[atkIdx].classList.remove("hit-recoil");
        void battleUi.actors[atkIdx].offsetWidth;
        battleUi.actors[atkIdx].classList.add("hit-recoil");
        clearAnimClass(battleUi.actors[atkIdx], "hit-recoil", 400);
        spawnGroundDust(p.x, p.feetY, 3);
        spawnPopup(p.x, p.y - 12, `-${fmt(dmg)}`, "");
      } else {
        spawnPopup(p.x, p.y - 12, "STUNNED!", "status");
      }
    }
  }

  function drainBattleQueue(gen) {
    if (gen !== battleAnimGen || !battleQueue.length) {
      battleQueuePlaying = false;
      if (gen === battleAnimGen && curBattle && curBattle.finished) {
        playBattleSfx("victory");
        const koIdx = curBattle.winner_name ? curBattle.fighters.findIndex((f) => f.name !== curBattle.winner_name) : -1;
        if (koIdx >= 0) {
          const kp = actorCenterPercent(koIdx);
          spawnGroundDust(kp.x, kp.feetY, 8);
        }
        spawnVictoryConfetti();
      }
      return;
    }
    battleQueuePlaying = true;
    const item = battleQueue.shift();
    playLogEntryVfx(item.entry, item.battle);
    setTimeout(() => drainBattleQueue(gen), battleQueue.length ? 680 : 420);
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
    ensureSfxCtx();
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
    }, 1600);
  }

  async function runBattleCmd(cmdText, clearInput) {
    ensureSfxCtx();
    if (battleBusy || !curBattle || !cmdText.trim()) return;
    const turnName = curBattle.turn_name || "";
    const aiOwned = !!(activeSheet && activeSheet.ai_online && activeSheet.name && activeSheet.name.toLowerCase() === turnName.toLowerCase());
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
        if (clearInput && battleUi) battleUi.input.value = "";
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
        if (clearInput && battleUi) battleUi.input.value = "";
        if (curBattle.finished) { refreshActive(); renderHud(); }
      }
    } catch (e) {
      battleMsg = String(e.message || e).slice(0, 180);
      battleMsgKind = /recover|stamina|breath|energy|try light|try a combat/i.test(battleMsg) ? "hint" : "";
    } finally {
      battleBusy = false;
      renderBattleHud();
    }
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
    ensureBattleStageDom();
    stopAutoPlay();
    battleAnimGen += 1;
    const gen = battleAnimGen;
    const wasOpen = battleHud.classList.contains("open") && !battleHud.classList.contains("leaving");
    battleHud.classList.remove("leaving");
    battleQueue = [];
    battleQueuePlaying = false;
    battleHelpOpen = false;
    if (battleUi) {
      battleUi.helpPop.classList.remove("open");
      battleUi.vfx.innerHTML = "";
    }
    curBattle = battle;
    seenLogBattleId = battle.id;
    seenLogCount = (battle.log || []).length;
    prevHpSnapshot = {};
    prevStSnapshot = {};
    battle.fighters.forEach((f, idx) => {
      const hpPct = Math.max(0, Math.min(100, Math.round((100 * (Number(f.hp) || 0)) / Math.max(1, Number(f.max_hp) || 100))));
      prevHpSnapshot[f.unit_id] = hpPct;
      prevStSnapshot[f.unit_id] = Number(f.stamina) || 0;
      if (battleUi) {
        battleUi.hpt[idx].style.transition = "none";
        battleUi.hpt[idx].style.width = `${hpPct}%`;
        void battleUi.hpt[idx].offsetWidth;
        battleUi.hpt[idx].style.transition = "";
      }
      requestBattleSprite(f.name, true);
      requestBattleFace(f.name);
    });
    battleMsg = "";
    battleMsgKind = "";

    const reveal = () => {
      if (gen !== battleAnimGen) return;
      if (!document.body.classList.contains("wb-in-battle")) {
        prevDocTitle = document.title;
        document.body.classList.add("wb-in-battle");
      }
      const fa = battle.fighters && battle.fighters[0];
      const fb = battle.fighters && battle.fighters[1];
      if (fa && fb) document.title = `⚔️ ${fa.name} vs ${fb.name} — WorldBox`;
      battleHud.classList.add("open");
      renderBattleHud();
      renderHud();
      if (focus) focusBattleArena(battle);
      startBattlePoll();
    };

    if (!wasOpen) {
      playBattleIntroTransition(battle, reveal);
    } else {
      reveal();
      if (battleUi && battleUi.flash) {
        battleUi.flash.style.background = "radial-gradient(circle, rgba(255,244,180,0.65) 0%, transparent 72%)";
        battleUi.flash.classList.remove("go");
        void battleUi.flash.offsetWidth;
        battleUi.flash.classList.add("go");
      }
    }
  }

  function closeBattleHud() {
    stopAutoPlay();
    battleAnimGen += 1;
    const gen = battleAnimGen;
    battleQueue = [];
    battleQueuePlaying = false;
    stopBattlePoll();
    if (document.body.classList.contains("wb-in-battle")) {
      document.body.classList.remove("wb-in-battle");
      if (prevDocTitle) document.title = prevDocTitle;
    }
    if (!battleHud.classList.contains("open")) {
      renderHud();
      return;
    }
    battleHud.classList.add("leaving");
    setTimeout(() => {
      if (gen !== battleAnimGen) return;
      battleHud.classList.remove("open", "leaving");
      renderHud();
    }, 220);
  }
  window.__wbOpenBattle = openBattle;

  function renderBattleHud() {
    if (!curBattle) return;
    ensureBattleStageDom();
    const b = curBattle;
    const logsArr = b.log || [];
    const fa = b.fighters[0];
    const fb = b.fighters[1];
    const turnName = b.turn_name || "";
    const aiOwned = !!(activeSheet && activeSheet.ai_online && activeSheet.name && activeSheet.name.toLowerCase() === turnName.toLowerCase());

    // Queue VFX only for brand-new log entries on the same battle
    if (seenLogBattleId !== b.id) {
      seenLogBattleId = b.id;
      seenLogCount = logsArr.length;
    } else if (logsArr.length > seenLogCount) {
      const fresh = logsArr.slice(seenLogCount);
      seenLogCount = logsArr.length;
      for (const e of fresh) battleQueue.push({ entry: e, battle: b });
      if (!battleQueuePlaying) drainBattleQueue(battleAnimGen);
    }

    // Update topbar & scenic battlefield
    battleUi.venue.textContent = `Battle Field · ${b.venue_name || "Arena"}`;
    battleUi.turnPill.textContent = b.finished ? `Finished · ${b.winner_name || "Draw"} wins` : `Turn ${fmt(b.turn_number || 1)} · ${turnName}`;
    battleUi.stage.className = `bh-stage ${venueThemeClass(b.venue_name)}`;
    renderTurnOrder(b);

    // Active spotlight beam
    if (b.finished) {
      battleUi.spotlight.className = `bh-spotlight ${b.winner_name === fa.name ? "left" : b.winner_name === fb.name ? "right" : ""}`;
    } else {
      battleUi.spotlight.className = `bh-spotlight ${b.turn_unit_id === fa.unit_id ? "left" : "right"}`;
    }

    // Update both fighters in-place (preserves idle hop, HP drain trails & VFX!)
    b.fighters.forEach((f, idx) => {
      const aura = safeAura(f.aura_color);
      const isTurn = !b.finished && b.turn_unit_id === f.unit_id;
      const isKo = b.finished && b.winner_name && b.winner_name !== f.name;
      const isWin = b.finished && b.winner_name && b.winner_name === f.name;
      const sideEl = battleUi.sides[idx];
      const actorEl = battleUi.actors[idx];
      const spriteEl = battleUi.sprites[idx];

      sideEl.classList.toggle("turn", isTurn);
      sideEl.style.setProperty("--aura", aura);
      sideEl.style.setProperty("--aura-glow", hexToRgba(aura, 0.55));
      actorEl.classList.toggle("ko", !!isKo);
      actorEl.classList.toggle("winner", !!isWin);
      actorEl.classList.toggle("bob", !isKo && !isWin);

      // Status visuals applied directly onto standing character
      const stKinds = (f.statuses || []).map((s) => String(s.kind || "").toLowerCase());
      spriteEl.className = `bh-sprite${stKinds.map((k) => ` st-${k}`).join("")}`;
      paintSpriteEl(spriteEl, f.name);

      const hpPct = Math.max(0, Math.min(100, Math.round((100 * (Number(f.hp) || 0)) / Math.max(1, Number(f.max_hp) || 100))));
      const stPct = Math.max(0, Math.min(100, Math.round((100 * (Number(f.stamina) || 0)) / Math.max(1, Number(f.max_stamina) || 100))));

      battleUi.names[idx].textContent = f.name || "Fighter";
      battleUi.wps[idx].textContent = f.weapon_name || "Unarmed";
      battleUi.hpf[idx].style.width = `${hpPct}%`;
      battleUi.hpf[idx].className = `bh-hp-fill${hpPct <= 28 ? " low" : hpPct <= 58 ? " mid" : ""}`;
      battleUi.hpt[idx].style.width = `${hpPct}%`;
      battleUi.hptxt[idx].textContent = `${fmt(f.hp)} / ${fmt(f.max_hp)} HP`;
      battleUi.stf[idx].style.width = `${stPct}%`;
      battleUi.sttxt[idx].textContent = `${fmt(f.stamina)} / ${fmt(f.max_stamina)} ST`;

      battleUi.sts[idx].innerHTML = (f.statuses || []).map((s) => {
        const k = String(s.kind || "").toLowerCase();
        return `<span class="bh-st-badge ${escapeHtml(k)}" title="${escapeHtml(s.label || k)} (${escapeHtml(s.turns)} turn${s.turns === 1 ? "" : "s"})">${STATUS_ICONS[k] || "•"}<i>${escapeHtml(s.turns)}</i></span>`;
      }).join("");
    });

    // Narration ticker & expandable drawer
    const lastEntry = logsArr[logsArr.length - 1];
    battleUi.tickerTxt.textContent = lastEntry ? lastEntry.summary : "The duel begins!";
    battleUi.logDrawer.innerHTML = logsArr.slice(-6).map((e) => `<div>${escapeHtml(e.summary)}</div>`).join("") || "<div>The duel begins!</div>";
    battleUi.logDrawer.scrollTop = battleUi.logDrawer.scrollHeight;

    // Bottom command bar vs victory footer (never touches #bh-input value/focus!)
    if (b.finished) {
      battleUi.cmdBar.style.display = "none";
      battleUi.msg.textContent = "";
      battleUi.win.classList.add("open");
      battleUi.winTxt.innerHTML = `🏆 <b>${escapeHtml(b.winner_name || "Draw")}</b> wins! &middot; Dmg: ${escapeHtml(fa.name)} ${fmt(fa.total_damage_dealt)} / ${escapeHtml(fb.name)} ${fmt(fb.total_damage_dealt)}${!fa.is_npc || !fb.is_npc ? " &middot; Reward: +50 XP, +25 coins" : ""}`;
    } else {
      battleUi.cmdBar.style.display = "flex";
      battleUi.win.classList.remove("open");
      battleUi.input.placeholder = `Command ${turnName} (e.g. "light attack", "big slash", "big ultimate")`;
      battleUi.send.textContent = aiOwned ? "Send to AI" : "GO!";
      battleUi.send.disabled = battleBusy;
      battleUi.recharge.disabled = battleBusy;
      battleUi.flee.disabled = battleBusy;
      battleUi.auto.disabled = battleBusy && !autoPlayOn;
      battleUi.auto.textContent = autoPlayOn ? "⏸ Pause" : "▶ Auto";
      battleUi.auto.classList.toggle("auto-on", autoPlayOn);
      battleUi.msg.textContent = battleMsg;
      battleUi.msg.className = `bh-msg${battleMsgKind ? " " + battleMsgKind : ""}`;
    }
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
        <div style="font-size:0.74rem;color:#9ea4b2;text-align:center">Each weapon hides 4 secret moves — type naturally during the fight!</div>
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

  // ── The Gun Shop: Harry's price board ──
  // It opens the way the bar's does: clicked in the shop, asked for in the talk window, or put up
  // by the character's AI (SHOW_GUN_SHOP). Clicking something buys it into the inventory; what they
  // have already can be held or worn, put away again, or sold back.
  let gunStock = null, gunsAt = 0, gunsTypedAt = 0;
  const gunsAskedSeen = {};
  const RARITY_COLOR = { common: "#409cff", uncommon: "#38da72", epic: "#ba55ff", legendary: "#ffe830" };
  function gunsAsked(id, at) {
    if (!at || gunsAskedSeen[id] === at) return;
    gunsAskedSeen[id] = at;
    if (Date.now() - gunsTypedAt < 45000) { gunsTypedAt = 0; return; }
    openGunShop();
  }
  const useWord = (g) => (g.slot === "hand" ? (g.on ? "Put away" : "Hold") : g.slot === "shield" ? (g.on ? "Put away" : "Carry") : g.on ? "Take off" : "Wear");
  const useBtn = (g, out, cls, inner) => `<button class="${cls}" data-gear="${g.on ? "unequip" : "equip"}" data-item="${escapeHtml(g.name)}" aria-disabled="${out}" aria-label="${useWord(g)} ${escapeHtml(g.name)}">${inner}</button>`;
  async function openGunShop() {
    if (gunsEl.classList.contains("open")) return;
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBarMenu();
    closeBank();
    closeCasino();
    const who = menuBuyer();
    gunsEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="The Gun Shop's price board"><button class="g-close" aria-label="Close the price board">&times;</button>
      <div class="g-head"><b>HILLBILLY HARRY GUNS</b><span id="g-purse">Weapons and armour, in coins</span></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-foot" role="status"></div></div>`;
    gunsEl.classList.add("open");
    gunsAt = Date.now();
    gunsEl.querySelector(".g-close").addEventListener("click", closeGunShop);
    gunsEl.querySelector(".g-close").focus();
    gunsEl.querySelector(".g-foot").textContent = who
      ? `Click something to buy it. It goes in ${who.name}'s inventory, to hold, wear or sell back for half.`
      : active && !watching
        ? `Only the browser ${active.name} was made in can buy things for them.`
        : "To buy something, play as a character first.";
    const list = gunsEl.querySelector(".g-list");
    try {
      if (!gunStock) {
        const res = await fetch(`${apiBase}/api/gun-shop`);
        if (!res.ok) throw new Error("no stock");
        gunStock = (await res.json()).stock || [];
      }
      list.__html = "";
      paintGuns();
    } catch {
      list.textContent = "Can't make out the prices just now. Try again in a moment.";
    }
  }
  // Everything for sale, with what they can still afford and what they've got already.
  function paintGuns() {
    if (!gunsEl.classList.contains("open") || !gunStock) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gold = Number((c && c.gold) || 0);
    const out = !!(c && c.bar && c.bar.passed_out);
    const own = (c && c.shop && c.shop.owned) || [];
    if (c) {
      const bits = [`${c.name} has ${fmt(gold)} coin${gold === 1 ? "" : "s"}`];
      if (c.shop && c.shop.weapon_attack) bits.push(`+${fmt(c.shop.weapon_attack)} attack in hand`);
      if (c.shop && c.shop.armour_pct) bits.push(`+${fmt(c.shop.armour_pct)}% defence worn`);
      gunsEl.querySelector("#g-purse").textContent = bits.join(" · ");
    }
    const card = (g) => {
      const has = own.find((o) => o.name === g.name);
      const name = escapeHtml(g.name), rar = `style="--rar:${RARITY_COLOR[g.rarity] || RARITY_COLOR.common}"`;
      const what = `${drinkIcon(g)}<span class="g-what"><b>${name}</b><span>${escapeHtml(g.does)} · <span class="rl" style="display:inline">${escapeHtml(g.rarity_label)}</span></span></span>`;
      if (has) return `<div class="g-item got" ${rar} title="${escapeHtml(g.note)}">${what}<span class="g-does">${useBtn(has, out, `g-use${has.on ? " on" : ""}`, useWord(has))}<button class="g-use g-sell" data-gear="sell" data-item="${name}" data-for="${Number(has.sells_for)}" aria-disabled="${out}" aria-label="Sell ${name} for ${fmt(has.sells_for)} coins">Sell ${ICON_COIN(13)}${fmt(has.sells_for)}</button></span></div>`;
      const price = `<span class="g-price">${ICON_COIN(16)}${fmt(g.price)}</span>`;
      if (!c) return `<div class="g-item" ${rar} title="${escapeHtml(g.note)}">${what}${price}</div>`;
      return `<button class="g-item" ${rar} data-gear="buy" data-item="${name}" aria-disabled="${out || g.price > gold}" title="${escapeHtml(g.note)}" aria-label="Buy ${name}, ${escapeHtml(g.does)}, ${fmt(g.price)} coins">${what}${price}</button>`;
    };
    const list = gunsEl.querySelector(".g-list");
    const key = JSON.stringify([!!c, gold, out, own]);
    if (list.__html === key) return;
    list.__html = key;
    const at = list.contains(document.activeElement) ? document.activeElement.dataset.item : null, top = list.scrollTop;
    list.innerHTML = [...new Set(gunStock.map((g) => g.kind))]
      .map((k) => `<h3>${escapeHtml(k)}</h3><div class="g-grid">${gunStock.filter((g) => g.kind === k).map(card).join("")}</div>`).join("");
    list.scrollTop = top;
    const same = at && [...list.querySelectorAll("button")].find((b) => b.dataset.item === at);
    if (at && !same) gunsEl.querySelector(".g-close").focus();
    if (same) same.focus({ preventScroll: true });
  }
  function gunsSay(text, how) {
    const foot = gunsEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  // The weapons and armour in their inventory, each a button to use it or put it away.
  function ownGear(c) {
    const has = (c && c.shop && c.shop.owned) || [];
    if (!has.length || !menuBuyer()) return "";
    const inv = c.inventory || {};
    const pic = (name) => drinkIcon([...(gunStock || []), ...(inv.pack || []), ...(inv.gear || [])].find((d) => d && d.icon && (d.name === name || String(d.name).endsWith(` ${name}`))));
    return `<div class="wb-own"><span>Weapons and armour:</span>${has.map((g) => useBtn(g, !!(c.bar && c.bar.passed_out), "", `${pic(g.name)}${useWord(g)} ${escapeHtml(g.name)}`)).join("")}</div>`;
  }
  // Buys, holds, wears or puts away what this button is for: from the board or the notebook.
  async function doGear(btn, says) {
    const who = menuBuyer();
    if (!who || menuBusy) return;
    const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
    if (btn.getAttribute("aria-disabled") === "true") {
      says(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough coins for that.`, "no");
      return;
    }
    // Selling takes a second click, as what Harry gives is half what he'll want for it again.
    if (btn.dataset.gear === "sell" && !btn.classList.contains("sure")) {
      btn.classList.add("sure");
      btn.textContent = "Sure?";
      says(`Harry gives ${fmt(btn.dataset.for)} coins for the ${btn.dataset.item}. Click again to sell it.`);
      setTimeout(() => {
        if (!btn.isConnected || !btn.classList.contains("sure")) return;
        btn.classList.remove("sure");
        btn.innerHTML = `Sell ${ICON_COIN(13)}${fmt(btn.dataset.for)}`;
      }, 5000);
      return;
    }
    const board = gunsEl.querySelector(".g-board");
    menuBusy = true;
    if (board) board.classList.add("busy");
    try {
      const res = await fetch(`${who.at}/shop`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify({ do: btn.dataset.gear, item: btn.dataset.item }),
      });
      if (!res.ok) { says((await res.text()).slice(0, 200) || "That didn't work just now.", "no"); return; }
      const got = await res.json();
      barChanged(who, got);
      paintGuns();
      if (notebook.classList.contains("open")) renderNotebook();
      says(got.text, "ok");
    } catch {
      says("Can't reach the game. Try again in a moment.", "no");
    } finally {
      menuBusy = false;
      if (board) board.classList.remove("busy");
    }
  }
  function closeGunShop() { gunsEl.classList.remove("open"); }
  gunsEl.addEventListener("click", (e) => {
    if (Date.now() - gunsAt <= 400) return;
    if (e.target === gunsEl) { closeGunShop(); return; }
    const b = e.target.closest("[data-gear]");
    if (b) doGear(b, gunsSay);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && gunsEl.classList.contains("open")) { e.stopPropagation(); closeGunShop(); }
  }, true);
  window.__wbOpenGunShop = openGunShop;

  // ── The Car Dealership: Dave's price board ──
  // The same again: clicked in the showroom, asked for in the talk window, or put up by the
  // character's AI (SHOW_CARS). A car that's bought stays at the dealership until it's driven, and
  // it can be kept in the garage at home.
  let carStock = null, carsAt = 0, carsTypedAt = 0;
  const carsAskedSeen = {};
  function carsAsked(id, at) {
    if (!at || carsAskedSeen[id] === at) return;
    carsAskedSeen[id] = at;
    if (Date.now() - carsTypedAt < 45000) { carsTypedAt = 0; return; }
    openCars();
  }
  const driveBtn = (o, off, cls, inner) => `<button class="${cls}" data-car="${o.out ? "park" : "drive"}" data-item="${escapeHtml(o.name)}" aria-disabled="${off}" aria-label="${o.out ? "Park" : "Drive"} the ${escapeHtml(o.name)}">${inner}</button>`;
  async function openCars() {
    if (carsEl.classList.contains("open")) return;
    closeBarMenu();
    closeGunShop();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
    const who = menuBuyer();
    carsEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="The Car Dealership's price board"><button class="g-close" aria-label="Close the price board">&times;</button>
      <div class="g-head"><b>DAVE'S CARS</b><span id="k-purse">Cars and trucks, in coins</span></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-foot" role="status"></div></div>`;
    carsEl.classList.add("open");
    carsAt = Date.now();
    carsEl.querySelector(".g-close").addEventListener("click", closeCars);
    carsEl.querySelector(".g-close").focus();
    carsEl.querySelector(".g-foot").textContent = who
      ? `Click a car to buy it for ${who.name}. It's kept here at the dealership, or in the garage of a house of theirs.`
      : active && !watching
        ? `Only the browser ${active.name} was made in can buy things for them.`
        : "To buy a car, play as a character first.";
    const list = carsEl.querySelector(".g-list");
    try {
      if (!carStock) {
        const res = await fetch(`${apiBase}/api/cars`);
        if (!res.ok) throw new Error("no stock");
        carStock = (await res.json()).stock || [];
      }
      list.__html = "";
      paintCars();
    } catch {
      list.textContent = "Can't make out the prices just now. Try again in a moment.";
    }
  }
  function paintCars() {
    if (!carsEl.classList.contains("open") || !carStock) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gold = Number((c && c.gold) || 0), out = !!(c && c.bar && c.bar.passed_out);
    const own = (c && c.cars && c.cars.owned) || [];
    if (c) carsEl.querySelector("#k-purse").textContent = `${c.name} has ${fmt(gold)} coin${gold === 1 ? "" : "s"}${own.length ? ` · ${own.length} car${own.length === 1 ? "" : "s"}` : ""}`;
    const card = (g) => {
      const has = own.find((o) => o.name === g.name), name = escapeHtml(g.name);
      const what = `${drinkIcon(g)}<span class="g-what"><b>${name}</b><span>${escapeHtml(g.does)}</span>${has ? `<span>${has.out ? "out on the road" : `kept at ${escapeHtml(has.lot === null || has.lot === undefined ? "the dealership" : has.at)}`}</span>` : ""}</span>`;
      if (has) return `<div class="g-item got" title="${escapeHtml(g.note)}">${what}<span class="g-does">${driveBtn(has, out, `g-use${has.out ? " on" : ""}`, has.out ? "Park" : "Drive")}<button class="g-use g-sell" data-car="sell" data-item="${name}" data-for="${Number(has.sells_for)}" aria-disabled="${out}" aria-label="Sell the ${name} for ${fmt(has.sells_for)} coins">Sell ${ICON_COIN(13)}${fmt(has.sells_for)}</button></span></div>`;
      const price = `<span class="g-price">${ICON_COIN(16)}${fmt(g.price)}</span>`;
      if (!c) return `<div class="g-item" title="${escapeHtml(g.note)}">${what}${price}</div>`;
      return `<button class="g-item" data-car="buy" data-item="${name}" aria-disabled="${out || g.price > gold}" title="${escapeHtml(g.note)}" aria-label="Buy the ${name}, ${escapeHtml(g.does)}, ${fmt(g.price)} coins">${what}${price}</button>`;
    };
    const list = carsEl.querySelector(".g-list");
    const key = JSON.stringify([!!c, gold, out, own]);
    if (list.__html === key) return;
    list.__html = key;
    const at = list.contains(document.activeElement) ? document.activeElement.dataset.item : null, top = list.scrollTop;
    list.innerHTML = [...new Set(carStock.map((g) => g.kind))]
      .map((k) => `<h3>${escapeHtml(k)}</h3><div class="g-grid">${carStock.filter((g) => g.kind === k).map(card).join("")}</div>`).join("");
    list.scrollTop = top;
    const same = at && [...list.querySelectorAll("button")].find((b) => b.dataset.item === at);
    if (at) (same || carsEl.querySelector(".g-close")).focus({ preventScroll: true });
  }
  function carsSay(text, how) {
    const foot = carsEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  // The cars they have, in the notebook: each a button to take it out or put it back.
  function ownCars(c) {
    const has = (c && c.cars && c.cars.owned) || [];
    if (!has.length || !menuBuyer()) return "";
    return `<div class="wb-own"><span>Cars:</span>${has.map((o) => driveBtn(o, !!(c.bar && c.bar.passed_out), "", `${o.out ? "Park" : "Drive"} ${escapeHtml(o.name)}${o.out ? "" : ` (at ${escapeHtml(o.at)})`}`)).join("")}</div>`;
  }
  async function doCar(btn, says) {
    const who = menuBuyer();
    if (!who || menuBusy) return;
    const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {}, what = btn.dataset.car, item = btn.dataset.item;
    if (btn.getAttribute("aria-disabled") === "true") {
      says(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough coins for that.`, "no");
      return;
    }
    // (As at the gun shop, selling takes a second click.)
    if (what === "sell" && !btn.classList.contains("sure")) {
      btn.classList.add("sure");
      btn.textContent = "Sure?";
      says(`Dave gives ${fmt(btn.dataset.for)} coins for the ${item}. Click again to sell it.`);
      setTimeout(() => {
        if (!btn.isConnected || !btn.classList.contains("sure")) return;
        btn.classList.remove("sure");
        btn.innerHTML = `Sell ${ICON_COIN(13)}${fmt(btn.dataset.for)}`;
      }, 5000);
      return;
    }
    const board = carsEl.querySelector(".g-board");
    menuBusy = true;
    if (board) board.classList.add("busy");
    try {
      const res = await fetch(`${who.at}/car`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify({ do: what, item, to: "" }),
      });
      if (!res.ok) { says((await res.text()).slice(0, 200) || "That didn't work just now.", "no"); return; }
      const got = await res.json();
      barChanged(who, got);
      paintCars();
      // (Out of the way of the drive.)
      if (what === "drive") { closeCars(); closeNotebook(); toast(got.text); return; }
      if (notebook.classList.contains("open")) renderNotebook();
      says(got.text, "ok");
    } catch {
      says("Can't reach the game. Try again in a moment.", "no");
    } finally {
      menuBusy = false;
      if (board) board.classList.remove("busy");
    }
  }
  function closeCars() { carsEl.classList.remove("open"); }
  carsEl.addEventListener("click", (e) => {
    if (Date.now() - carsAt <= 400) return;
    if (e.target === carsEl) { closeCars(); return; }
    const b = e.target.closest("[data-car]");
    if (b) doCar(b, carsSay);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && carsEl.classList.contains("open")) { e.stopPropagation(); closeCars(); }
  }, true);
  window.__wbOpenCars = openCars;

  // ── The General Store: Gwen's price list ──
  // The same again: clicked in the store (the list on the counter, or the shelves), asked for in the
  // talk window, or put up by the character's AI (SHOW_GROCERIES). Food goes in the inventory.
  // Linda's menu at Redwood Coffee is the same board in her colors, with what's hers on it
  // (clicked on her chalkboards or the pastry case, or SHOW_CAFE_MENU).
  let grocerStock = null, grocerAt = 0, grocerTypedAt = 0, atCafe = false;
  const grocerAskedSeen = {};
  function grocerAsked(id, at) {
    if (!at || grocerAskedSeen[id] === at) return;
    grocerAskedSeen[id] = at;
    if (Date.now() - grocerTypedAt < 45000) { grocerTypedAt = 0; return; }
    openGrocer();
  }
  const cafeAskedSeen = {};
  function cafeAsked(id, at) {
    if (!at || cafeAskedSeen[id] === at) return;
    cafeAskedSeen[id] = at;
    if (Date.now() - grocerTypedAt < 45000) { grocerTypedAt = 0; return; }
    openGrocer(true);
  }
  async function openGrocer(cafe) {
    if (grocerEl.classList.contains("open") && atCafe === !!cafe) return;
    atCafe = !!cafe;
    grocerEl.classList.toggle("cafe", atCafe);
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
    const who = menuBuyer();
    grocerEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="${atCafe ? "Redwood Coffee's menu" : "The General Store's price list"}"><button class="g-close" aria-label="Close the ${atCafe ? "menu" : "price list"}">&times;</button>
      <div class="g-head"><b>${atCafe ? "REDWOOD COFFEE" : "GWEN'S GROCERIES"}</b><span id="f-purse">${atCafe ? "Linda's menu, in coins" : "Fresh food, in coins"}</span></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-own"></div>
      <div class="g-foot" role="status"></div></div>`;
    grocerEl.classList.add("open");
    grocerAt = Date.now();
    grocerEl.querySelector(".g-close").addEventListener("click", closeGrocer);
    grocerEl.querySelector(".g-close").focus();
    grocerEl.querySelector(".g-foot").textContent = who
      ? `Click something to buy it. It goes in ${who.name}'s inventory, to have whenever you like.`
      : active && !watching
        ? `Only the browser ${active.name} was made in can buy things for them.`
        : "To buy something, play as a character first.";
    const list = grocerEl.querySelector(".g-list");
    try {
      if (!grocerStock) {
        const res = await fetch(`${apiBase}/api/groceries`);
        if (!res.ok) throw new Error("no stock");
        grocerStock = (await res.json()).stock || [];
      }
      list.__html = "";
      paintGrocer();
    } catch {
      list.textContent = "Can't make out the prices just now. Try again in a moment.";
    }
  }
  // The food in their inventory, each a button that has them eat one.
  function ownFood(c, smokes) {
    const has = ((c && c.grocer && c.grocer.carrying) || []).filter((d) => !!d.smoked === !!smokes);
    if (!has.length || !menuBuyer()) return "";
    const pic = (name) => drinkIcon([...(grocerStock || []), ...((c.inventory && c.inventory.pack) || [])].find((d) => d.name === name && d.icon));
    return `<div class="wb-own"><span>${smokes ? "Smokes:" : "In the inventory:"}</span>${has.map((d) => `<button data-food="${smokes ? "smoke" : "eat"}" data-item="${escapeHtml(d.name)}" aria-disabled="${!!(c.bar && c.bar.passed_out)}">${pic(d.name)}${d.smoked ? "Smoke one:" : d.drunk ? "Drink" : "Eat"} ${escapeHtml(d.name)}${d.qty > 1 ? ` (${fmt(d.qty)})` : ""}</button>`).join("")}</div>`;
  }
  function paintGrocer() {
    if (!grocerEl.classList.contains("open") || !grocerStock) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gold = Number((c && c.gold) || 0), out = !!(c && c.bar && c.bar.passed_out), f = (c && c.grocer) || {};
    if (c) grocerEl.querySelector("#f-purse").textContent = `${c.name} has ${fmt(gold)} coin${gold === 1 ? "" : "s"}${f.full_health ? ` · health ${fmt(f.health)} of ${fmt(f.full_health)}` : ""}`;
    const own = grocerEl.querySelector(".g-own"), html = ownFood(c) + (atCafe ? "" : ownFood(c, true));
    if (own.__html !== html) {
      const at = own.contains(document.activeElement) ? document.activeElement.dataset.item : null;
      own.innerHTML = own.__html = html;
      if (at) ([...own.querySelectorAll("button")].find((b) => b.dataset.item === at) || grocerEl.querySelector(".g-close")).focus();
    }
    const list = grocerEl.querySelector(".g-list"), key = JSON.stringify([!!c, gold, out]);
    if (list.__html === key) return;
    list.__html = key;
    const theirs = grocerStock.filter((g) => !!g.cafe === atCafe);
    const card = (g) => {
      const name = escapeHtml(g.name), does = g.plays ? "to play" : g.smoked ? `${fmt(g.comes)} in a pack, each costs a little health` : `+${fmt(g.heals)} health`;
      const inner = `${drinkIcon(g)}<span class="g-what"><b>${name}</b><span>${does}</span></span><span class="g-price">${ICON_COIN(16)}${fmt(g.price)}</span>`;
      if (!c) return `<div class="g-item" title="${escapeHtml(g.note)}">${inner}</div>`;
      return `<button class="g-item" data-food="buy" data-item="${name}" aria-disabled="${out || g.price > gold}" title="${escapeHtml(g.note)}" aria-label="Buy ${name}, ${does}, ${fmt(g.price)} coins">${inner}</button>`;
    };
    const at = list.contains(document.activeElement) ? document.activeElement.dataset.item : null, top = list.scrollTop;
    list.innerHTML = [...new Set(theirs.map((g) => g.kind))]
      .map((k) => `<h3>${escapeHtml(k)}</h3><div class="g-grid">${theirs.filter((g) => g.kind === k).map(card).join("")}</div>`).join("");
    list.scrollTop = top;
    const same = at && [...list.querySelectorAll("button")].find((b) => b.dataset.item === at);
    if (at) (same || grocerEl.querySelector(".g-close")).focus({ preventScroll: true });
  }
  function grocerSays(text, how) {
    const foot = grocerEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  // Buys a thing to eat, or eats one: from the list or the notebook.
  async function doFood(btn, says) {
    const who = menuBuyer();
    if (!who || menuBusy) return;
    if (btn.getAttribute("aria-disabled") === "true") {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      says(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough coins for that.`, "no");
      return;
    }
    await atTheShop(who, "grocer", { do: btn.dataset.food, item: btn.dataset.item, qty: 1 }, grocerEl, says);
  }
  // Asks the game for something at the store or the Auction House, and says what came of it.
  async function atTheShop(who, where, body, el, says) {
    const board = el.querySelector(".g-board");
    menuBusy = true;
    if (board) board.classList.add("busy");
    try {
      const res = await fetch(`${who.at}/${where}`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify(body),
      });
      if (!res.ok) { says((await res.text()).slice(0, 240) || "That didn't work just now.", "no"); return null; }
      const got = await res.json();
      barChanged(who, got);
      paintGrocer();
      if (notebook.classList.contains("open")) renderNotebook();
      says(got.text, "ok");
      return got;
    } catch {
      says("Can't reach the game. Try again in a moment.", "no");
      return null;
    } finally {
      menuBusy = false;
      if (board) board.classList.remove("busy");
    }
  }
  function closeGrocer() { grocerEl.classList.remove("open"); }
  grocerEl.addEventListener("click", (e) => {
    if (Date.now() - grocerAt <= 400) return;
    if (e.target === grocerEl) { closeGrocer(); return; }
    const b = e.target.closest("[data-food]");
    if (b) doFood(b, grocerSays);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && grocerEl.classList.contains("open")) { e.stopPropagation(); closeGrocer(); }
  }, true);
  window.__wbOpenGrocer = openGrocer;

  // ── The Auction House: Auctioneer Abe's board ──
  // Three pages: what's up, with a box to bid in; putting something of theirs up (what, how many,
  // what the bidding starts at, and for how long); and what's theirs. It's clicked in the Auction
  // House, asked for in the talk window, or put up by the character's AI (SHOW_AUCTION).
  let house = null, houseOff = 0, auctionAt = 0, auctionTypedAt = 0, auctionTab = "up", auctionPick = "", auctionTimer = 0;
  let auctionForm = { qty: 1, start: "", long: 1, unit: 3600, gems: false };
  const bidsTyped = {}, auctionAskedSeen = {}, auctionWordSeen = {}, journeyWordSeen = {};
  function auctionAsked(id, at) {
    if (!at || auctionAskedSeen[id] === at) return;
    auctionAskedSeen[id] = at;
    if (Date.now() - auctionTypedAt < 45000) { auctionTypedAt = 0; return; }
    openAuction({});
  }
  // They've got where they were going, or done what they went for (it's in the talk window as well).
  function journeyWord(c) {
    const w = c.journey_word;
    if (!w || journeyWordSeen[c.id] === w.at) return;
    journeyWordSeen[c.id] = w.at;
    if (Date.now() - w.at >= 60000 || !w.text) return;
    // (They've been taken somewhere: the hospital, with no health left. The view goes too.)
    if (w.look && !watching && c.at) lookAt(c.name, c.at.world, 300);
    if (!sceneEl.classList.contains("open")) toast(w.text);
    // (A shop's board left open has been saying they're on their way to do it.)
    for (const foot of document.querySelectorAll(".open > .g-board > .g-foot.ok")) if (/once they're there|on the way to/.test(foot.textContent)) foot.textContent = w.text;
  }
  // Something of theirs has sold, or they've won or been outbid, or it's about the rent on their
  // locker (it's in the talk window as well).
  function auctionWord(c) {
    const w = c.auction_word;
    if (!w || auctionWordSeen[c.id] === w.at) return;
    auctionWordSeen[c.id] = w.at;
    if (Date.now() - w.at < 60000) toast(w.text);
  }
  const UNITS = [[60, "minutes"], [3600, "hours"], [86400, "days"]];
  const CHIPS = [[5, 60, "5 min"], [30, 60, "30 min"], [1, 3600, "1 hour"], [6, 3600, "6 hours"], [1, 86400, "1 day"], [7, 86400, "7 days"]];
  function lasting(secs) {
    const s = Math.max(0, Math.round(secs));
    const parts = [[Math.floor(s / 86400), "day"], [Math.floor((s % 86400) / 3600), "hour"], [Math.floor((s % 3600) / 60), "minute"], [s % 60, "second"]];
    return parts.filter(([n]) => n > 0).slice(0, 2).map(([n, w]) => `${n} ${w}${n === 1 ? "" : "s"}`).join(" ") || "a moment";
  }
  const houseNow = () => (Date.now() + houseOff) / 1000;
  const coins = (n) => `${fmt(n)} coin${Number(n) === 1 ? "" : "s"}`;
  // A price at the Auction House, which is in gems for land and houses.
  const sumOf = (n, inGems) => (inGems ? gemsOf(n) : coins(n));
  const houseFee = (n) => Math.ceil((Number(n) * ((house && house.fee_percent) || 15)) / 100);
  async function openAuction(ask) {
    const sell = ask && typeof ask.sell === "string" ? ask : null;
    if (sell) {
      auctionTab = "sell";
      const has = ((activeSheet && activeSheet.auction && activeSheet.auction.to_sell) || []), want = sell.sell.toLowerCase().split(" ").filter((w) => w && w !== "in");
      // ("My house" and "my land" are whichever they have.)
      const lands = has.filter((h) => h.land !== undefined), about = /\b(house|home|place)\b/i.test(sell.sell), ground = /\b(land|lot|plot|property)\b/i.test(sell.sell);
      const it = (sell.id && has.find((h) => String(h.id) === sell.id))
        || (want.length ? has.find((h) => want.every((w) => h.name.toLowerCase().includes(w.replace(/s$/, "")))) : null)
        || (about ? lands.find((h) => h.house) : null) || (ground ? lands.find((h) => !h.house) || lands[0] : null);
      auctionPick = it ? String(it.id) : "";
      const unit = sell.secs ? [...UNITS].reverse().find(([u]) => sell.secs % u === 0) : null;
      auctionForm = { qty: it ? Math.min(sell.qty || it.qty, it.qty) : 1, start: sell.start || (it ? firstPrice(it) : ""), gems: !!it && sellsForGems(it), long: unit ? sell.secs / unit[0] : 1, unit: unit ? unit[0] : 3600 };
    } else if (!auctionEl.classList.contains("open")) auctionTab = "up";
    if (auctionEl.classList.contains("open")) { paintAuction(true); return; }
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
    const who = menuBuyer();
    auctionEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="The Auction House"><button class="g-close" aria-label="Close the auction board">&times;</button>
      <div class="g-head"><b>THE AUCTION HOUSE</b><span id="a-purse">The house keeps 15% of every sale</span></div>
      <div class="a-tabs" role="tablist"></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-foot" role="status"></div></div>`;
    auctionEl.classList.add("open");
    auctionAt = Date.now();
    auctionEl.querySelector(".g-close").addEventListener("click", closeAuction);
    auctionEl.querySelector(".g-close").focus();
    auctionEl.querySelector(".g-foot").textContent = who
      ? "Bids are paid when they're made, and come straight back if somebody goes higher."
      : active && !watching
        ? `Only the browser ${active.name} was made in can bid for them.`
        : "To bid or sell, play as a character first.";
    auctionTimer = setInterval(auctionTick, 1000);
    await loadAuction();
  }
  let auctionLoads = 0;
  async function loadAuction() {
    const n = ++auctionLoads;
    try {
      const who = menuBuyer();
      const res = await fetch(`${apiBase}/api/worlds/${encodeURIComponent(who ? active.world : townOf(onScreen()))}/auction${who ? `?for=${encodeURIComponent(who.id)}` : ""}`);
      if (!res.ok) throw new Error("no board");
      const got = await res.json();
      if (n !== auctionLoads) return;
      house = got;
      houseOff = house.now * 1000 - Date.now();
      paintAuction();
    } catch {
      const list = auctionEl.querySelector(".g-list");
      if (list && !list.__html) list.textContent = "Can't make out the board just now. Try again in a moment.";
    }
  }
  // The clocks on the lots go down by the second; the board's looked at again every few.
  let auctionTicks = 0;
  function auctionTick() {
    auctionEl.querySelectorAll("[data-ends]").forEach((el) => { el.textContent = lasting(Number(el.dataset.ends) - houseNow()); });
    if (++auctionTicks % 4 === 0 && !menuBusy) loadAuction();
  }
  // Things are sold for whatever they're bought with: gems for land and houses, coins for the rest.
  const sellsForGems = (it) => it.land !== undefined;
  const firstPrice = (it) => Math.max(2, Math.floor((it.worth || 20) / 2));
  function paintAuction(anew) {
    if (!auctionEl.classList.contains("open") || !house) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gold = Number((c && c.gold) || 0), gems = Number((c && c.gems) || 0), out = !!(c && c.bar && c.bar.passed_out);
    const lots = (house.lots || []).filter((l) => l.ends > houseNow()), has = (c && c.auction && c.auction.to_sell) || [];
    const mine = lots.filter((l) => l.yours), winning = lots.filter((l) => l.winning);
    if (!c && auctionTab !== "up") auctionTab = "up";
    if (c) auctionEl.querySelector("#a-purse").textContent = `${c.name} has ${coins(gold)} and ${gemsOf(gems)} · the house keeps ${house.fee_percent}% of every sale`;
    const tabs = [["up", `Up for auction (${lots.length})`], ...(c ? [["sell", "Sell something"], ["mine", `Yours (${mine.length + winning.length})`]] : [])];
    const tabsHtml = tabs.map(([k, w]) => `<button role="tab" data-atab="${k}" aria-selected="${auctionTab === k}">${w}</button>`).join("");
    const tabsEl = auctionEl.querySelector(".a-tabs");
    if (tabsEl.__html !== tabsHtml) {
      const at = tabsEl.contains(document.activeElement) ? document.activeElement.dataset.atab : null;
      tabsEl.innerHTML = tabsEl.__html = tabsHtml;
      if (at) tabsEl.querySelector(`[data-atab="${at}"]`)?.focus();
    }
    const list = auctionEl.querySelector(".g-list");
    const key = JSON.stringify([auctionTab, !!c, gold, gems, out, lots.map((l) => [l.id, l.top, l.bids, l.bidder]), auctionTab === "sell" ? [has.map((h) => [h.id, h.qty]), auctionPick, auctionForm.gems] : 0, (house.sold || []).length, ((house.sold || [])[0] || {}).what]);
    if (!anew && list.__html === key) return;
    list.__html = key;
    const focus = list.contains(document.activeElement) ? document.activeElement.id || (document.activeElement.dataset.pick && `pick${document.activeElement.dataset.pick}`) : "", top = list.scrollTop;
    list.innerHTML = auctionTab === "sell" ? sellPage(has, out) : auctionTab === "mine" ? minePage(mine, winning, out) : upPage(lots, c, gold, gems, out);
    list.scrollTop = top;
    if (focus) (document.getElementById(focus) || auctionEl.querySelector(".g-close")).focus({ preventScroll: true });
    if (auctionTab === "sell") sellSum();
  }
  const rarOf = (it) => `style="--rar:${RARITY_COLOR[it.rarity] || RARITY_COLOR.common}"`;
  function lotCard(l, tail) {
    const price = l.bids ? `${l.bids} bid${l.bids === 1 ? "" : "s"}, top ${escapeHtml(l.bidder)}` : "starting bid";
    return `<div class="g-item" ${rarOf(l)} title="${escapeHtml(l.description || "")}">${drinkIcon(l.house ? { ...l, icon: l.house } : l)}<span class="g-what"><b>${escapeHtml(l.what)}</b><span>from ${escapeHtml(l.seller)} · ${typeof l.land === "number" ? (l.house ? "house and land" : "land to build on") : `<span class="rl" style="display:inline">${escapeHtml(l.rarity_label)}</span>`}</span><span><b style="display:inline" data-ends="${Number(l.ends)}">${lasting(l.ends - houseNow())}</b> left</span></span>
      <span class="g-what" style="flex:0 1 auto;text-align:right"><span class="g-price">${(l.gems ? ICON_GEM : ICON_COIN)(16)}${fmt(l.bids ? l.top : l.start)}</span><span>${price}</span></span>${tail}</div>`;
  }
  function upPage(lots, c, gold, gems, out) {
    const tail = (l) => {
      if (!c) return "";
      if (l.yours) return `<span class="a-bid"><span class="a-how">${escapeHtml(c.name)}'s own</span></span>`;
      const typed = Number(bidsTyped[l.id]) >= l.next ? Number(bidsTyped[l.id]) : l.next;
      return `<span class="a-bid"><span class="a-how">${l.winning ? "You have the top bid" : `Next bid: ${l.gems ? gemsOf(l.next) : fmt(l.next)} or more`}</span><input id="bid${Number(l.id)}" data-lot="${Number(l.id)}" type="number" inputmode="numeric" min="${Number(l.next)}" step="1" value="${typed}" aria-label="How many ${l.gems ? "gems" : "coins"} to bid on the ${escapeHtml(l.what)}"><button class="g-use g-sell" data-bid="${Number(l.id)}" aria-disabled="${out || l.next - (l.winning ? l.top : 0) > (l.gems ? gems : gold)}" aria-label="Bid on the ${escapeHtml(l.what)}">${l.winning ? "Raise" : "Bid"}</button></span>`;
    };
    const sold = (house.sold || []).slice(0, 6);
    return (lots.length ? `<div class="g-grid">${lots.map((l) => lotCard(l, tail(l))).join("")}</div>` : `<div class="a-note">Nothing's up just now. ${c ? "Put something up yourself, or look in again soon." : "Look in again soon."}</div>`)
      + (sold.length ? `<h3>Lately sold</h3><div class="a-note">${sold.map((s) => `${escapeHtml(s.what)}, ${escapeHtml(s.seller)} to ${escapeHtml(s.buyer)}, ${sumOf(s.price, s.gems)}`).join("<br>")}</div>` : "");
  }
  function minePage(mine, winning, out) {
    const down = (l) => (l.bids ? `<span class="a-bid"><span class="a-how">You'd get ${sumOf(l.top - houseFee(l.top), l.gems)} after the fee</span></span>` : `<span class="a-bid"><span class="a-how">No bids yet</span><button class="g-use" data-down="${Number(l.id)}" aria-disabled="${out}" aria-label="Take the ${escapeHtml(l.what)} down">Take it down</button></span>`);
    return `<h3>You're selling</h3>${mine.length ? `<div class="g-grid">${mine.map((l) => lotCard(l, down(l))).join("")}</div>` : `<div class="a-note">Nothing up at the moment.</div>`}
      <h3>You have the top bid on</h3>${winning.length ? `<div class="g-grid">${winning.map((l) => lotCard(l, "")).join("")}</div>` : `<div class="a-note">Nothing just now.</div>`}`;
  }
  function sellPage(has, out) {
    if (!has.length) return `<div class="a-note">There's nothing in the inventory to sell. Harry, Gwen and Larry all sell things that can be auctioned, and so can anything your AI makes, and land and houses from the Construction Company.</div>`;
    const it = has.find((h) => String(h.id) === auctionPick), f = auctionForm;
    const pick = has.map((h) => `<button class="g-item${String(h.id) === auctionPick ? " on" : ""}" id="pick${escapeHtml(h.id)}" ${rarOf(h)} data-pick="${escapeHtml(h.id)}" aria-pressed="${String(h.id) === auctionPick}">${drinkIcon(h.house ? { ...h, icon: h.house } : h)}<span class="g-what"><b>${escapeHtml(h.name)}${h.qty > 1 ? ` (${fmt(h.qty)})` : ""}</b><span>${h.worth ? `Worth about ${sumOf(h.worth, sellsForGems(h))}${h.qty > 1 ? " each" : ""}` : "One of a kind"}</span></span></button>`).join("");
    const form = !it ? "" : `<div class="a-form">
      ${it.qty > 1 ? `<div class="a-row"><label for="a-qty">How many</label><input id="a-qty" type="number" inputmode="numeric" min="1" max="${Number(it.qty)}" step="1" value="${Number(f.qty) || 1}"><span>of ${fmt(it.qty)}</span></div>` : ""}
      <div class="a-row"><label for="a-start">Bidding starts at</label><input id="a-start" type="number" inputmode="numeric" min="2" step="1" value="${Number(f.start) || ""}"><span>${f.gems ? "gems" : "coins"}</span></div>
      <div class="a-row"><label for="a-long">Up for</label><input id="a-long" type="number" inputmode="numeric" min="1" step="1" value="${Number(f.long) || ""}"><select id="a-unit" aria-label="Minutes, hours or days">${UNITS.map(([u, w]) => `<option value="${u}"${u === Number(f.unit) ? " selected" : ""}>${w}</option>`).join("")}</select>
        <span class="a-chips">${CHIPS.map(([n, u, w]) => `<button data-long="${n}" data-unit="${u}" aria-pressed="false">${w}</button>`).join("")}</span></div>
      <div class="a-sum"></div>
      <button class="a-go" id="a-go" aria-disabled="${out}">Put it up for auction</button></div>`;
    return `<h3>What are you selling?</h3><div class="g-grid">${pick}</div>${form}`;
  }
  // What it all comes to, kept up with what's typed.
  function sellSum() {
    const sum = auctionEl.querySelector(".a-sum"), f = auctionForm;
    if (!sum) return;
    const secs = Number(f.long) * Number(f.unit), start = Number(f.start);
    auctionEl.querySelectorAll("[data-long]").forEach((b) => b.setAttribute("aria-pressed", String(Number(b.dataset.long) * Number(b.dataset.unit) === secs)));
    const it = ((activeSheet && activeSheet.auction && activeSheet.auction.to_sell) || []).find((h) => String(h.id) === auctionPick);
    const when = secs >= 60 && secs <= 7 * 86400 ? `It's up until ${new Date(Date.now() + secs * 1000).toLocaleString([], { weekday: "short", hour: "numeric", minute: "2-digit" })}.` : "It can be up for anything from 1 minute to 7 days.";
    const fee = start >= 2 ? ` If it sells for ${sumOf(start, f.gems)}, the house keeps ${fmt(houseFee(start))} (${(house && house.fee_percent) || 15}%) and you get ${fmt(start - houseFee(start))}. No sale, no fee.` : ` Bidding has to start at 2 ${f.gems ? "gems" : "coins"} or more.`;
    sum.textContent = when + fee + (it && !it.worth ? " It's one of a kind, so only other players will bid on it." : "") + (it && it.land !== undefined ? (it.house ? " Houses are bought with gems, so they're sold for gems. The land goes with it, furniture and all. Take your things out of the safe and the chest first." : " Land is bought with gems, so it's sold for gems. The buyer can build on it.") : "");
  }
  function auctionSays(text, how) {
    const foot = auctionEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  async function doAuction(body, off) {
    const who = menuBuyer();
    if (!who || menuBusy) return false;
    if (off) {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      auctionSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough ${off === "gems" ? "gems" : "coins"} for that.`, "no");
      return false;
    }
    const got = await atTheShop(who, "auction", body, auctionEl, auctionSays);
    await loadAuction();
    return !!got;
  }
  function closeAuction() { auctionEl.classList.remove("open"); clearInterval(auctionTimer); }
  auctionEl.addEventListener("input", (e) => {
    const el = e.target;
    if (el.dataset.lot) bidsTyped[el.dataset.lot] = el.value;
    const k = { "a-qty": "qty", "a-start": "start", "a-long": "long", "a-unit": "unit" }[el.id];
    if (k) { auctionForm[k] = el.value; sellSum(); }
  });
  auctionEl.addEventListener("click", async (e) => {
    if (Date.now() - auctionAt <= 400) return;
    if (e.target === auctionEl) { closeAuction(); return; }
    const b = e.target.closest("button");
    if (!b) return;
    const off = b.getAttribute("aria-disabled") === "true", d = b.dataset;
    if (d.atab) { auctionTab = d.atab; paintAuction(); }
    else if (d.pick) {
      auctionPick = d.pick;
      const it = ((activeSheet.auction && activeSheet.auction.to_sell) || []).find((h) => String(h.id) === auctionPick);
      auctionForm = { ...auctionForm, qty: 1, start: it ? firstPrice(it) : "", gems: !!it && sellsForGems(it) };
      paintAuction();
      auctionEl.querySelector(".a-form")?.scrollIntoView({ block: "nearest" });
    } else if (d.long) {
      Object.assign(auctionForm, { long: Number(d.long), unit: Number(d.unit) });
      auctionEl.querySelector("#a-long").value = d.long;
      auctionEl.querySelector("#a-unit").value = d.unit;
      sellSum();
    } else if (d.bid) {
      const lot = ((house && house.lots) || []).find((l) => String(l.id) === d.bid);
      const amount = Number(auctionEl.querySelector(`#bid${d.bid}`).value);
      if (!(amount > 0) || amount % 1) { auctionSays(`Say how many ${lot && lot.gems ? "gems" : "coins"} to bid.`, "no"); return; }
      if (await doAuction({ do: "bid", item: d.bid, amount }, off && (lot && lot.gems ? "gems" : "coins"))) delete bidsTyped[d.bid];
    } else if (d.down) doAuction({ do: "cancel", item: d.down }, off);
    else if (b.id === "a-go") {
      const f = auctionForm, secs = Math.round(Number(f.long) * Number(f.unit)), start = Number(f.start), qty = Number(f.qty) || 1;
      if (!(start >= 2) || start % 1) { auctionSays(`Bidding has to start at 2 ${f.gems ? "gems" : "coins"} or more.`, "no"); return; }
      if (!(secs >= 60 && secs <= 7 * 86400)) { auctionSays("It can be up for anything from 1 minute to 7 days.", "no"); return; }
      if (await doAuction({ do: "list", item: auctionPick, qty, start, secs, currency: f.gems ? "gems" : "coins" }, off)) { auctionPick = ""; auctionTab = "mine"; paintAuction(); }
    }
  });
  auctionEl.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && e.target.dataset && e.target.dataset.lot) auctionEl.querySelector(`[data-bid="${e.target.dataset.lot}"]`)?.click();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && auctionEl.classList.contains("open")) { e.stopPropagation(); closeAuction(); }
  }, true);
  window.__wbOpenAuction = () => openAuction({});

  // ── The Construction Company: Foreman Walt's board ──
  // Three pages: the land for sale, on a little map of the country round the town; the houses, to be
  // put on a lot of theirs in whatever colours they like; and what's theirs already. It's opened on
  // the counter, by the sign on a lot, asked for in the talk window, or by the character's AI
  // (SHOW_LAND).
  let ground = null, landAt = 0, landTypedAt = 0, landTab = "land", landSpot = "", landLot = -1, landSize = "", landTimer = 0, landSure = "";
  let homeForm = { lot: "", plan: 0, wall: 0, roof: 0, name: "" };
  const landAskedSeen = {}, homePictures = {};
  function landAsked(id, at) {
    if (!at || landAskedSeen[id] === at) return;
    landAskedSeen[id] = at;
    if (Date.now() - landTypedAt < 45000) { landTypedAt = 0; return; }
    openLand({});
  }
  const gemsOf = (n) => `${fmt(n)} gem${Number(n) === 1 ? "" : "s"}`;
  const spotKey = (o) => `${Number(o.col)},${Number(o.row)}`;
  const myLand = () => { const who = menuBuyer(); return (who && activeSheet && activeSheet.id === who.id && activeSheet.land && activeSheet.land.owned) || []; };
  function buildOn(code) {
    const own = myLand().find((o) => String(o.code) === String(code));
    const h = own && own.house;
    homeForm = { lot: own ? String(own.code) : "", plan: h ? h.plan : homeForm.plan, wall: h ? h.wall : homeForm.wall, roof: h ? h.roof : homeForm.roof, name: h ? h.name : "" };
    landTab = "build";
    landSure = "";
  }
  async function openLand(ask) {
    const code = ask && typeof ask.code === "number" && ask.code >= 0 ? ask.code : null;
    const mine = code !== null && myLand().find((o) => o.code === code);
    if (code !== null) { landTab = "land"; landSpot = ""; landSize = ""; landLot = code; }
    if (mine) landTab = "mine";
    else if (ask && ask.build) { const bare = myLand().find((o) => !o.house && !o.up); if (bare) buildOn(bare.code); landTab = "build"; }
    else if (!landEl.classList.contains("open") && code === null) landTab = "land";
    if (code === null && !landEl.classList.contains("open")) { landSpot = ""; landLot = -1; }
    if (landEl.classList.contains("open")) { if (code !== null) landSpot = spotOf(code); paintLand(true); return; }
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeHome();
    closeBank();
    closeCasino();
    const who = menuBuyer();
    landEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="The Construction Company"><button class="g-close" aria-label="Close Walt's board">&times;</button>
      <div class="g-head"><b>CONSTRUCTION COMPANY</b><span id="l-purse">Open land and houses, for gems</span></div>
      <div class="l-tabs" role="tablist"></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-foot" role="status"></div></div>`;
    landEl.classList.add("open");
    landAt = Date.now();
    landEl.querySelector(".g-close").addEventListener("click", closeLand);
    landEl.querySelector(".g-close").focus();
    landEl.querySelector(".g-foot").textContent = who
      ? "Land and houses are paid for in gems, and sell for gems at the Auction House, which keeps 15%."
      : active && !watching
        ? `Only the browser ${active.name} was made in can buy for them.`
        : "To buy land, play as a character first.";
    landTimer = setInterval(() => { if (!menuBusy) loadLand(); }, 5000);
    if (!landWays) fetch(`${apiBase}/api/ways`).then((r) => (r.ok ? r.json() : null)).then((w) => { if (w) { landWays = w; paintLand(true); } }).catch(() => {});
    await loadLand(code);
  }
  const spotOf = (code) => { const l = ((ground && ground.lots) || []).find((x) => x.code === code); return l ? spotKey(l) : ""; };
  let landLoads = 0;
  async function loadLand(code) {
    const n = ++landLoads;
    try {
      const who = menuBuyer();
      const res = await fetch(`${apiBase}/api/worlds/${encodeURIComponent(who ? active.world : townOf(onScreen()))}/land${who ? `?for=${encodeURIComponent(who.id)}` : ""}`);
      if (!res.ok) throw new Error("no board");
      const got = await res.json();
      if (n !== landLoads) return;
      ground = got;
      if (typeof code === "number") landSpot = spotOf(code);
      paintLand();
    } catch {
      const list = landEl.querySelector(".g-list");
      if (list && !list.__html) list.textContent = "Can't make out the board just now. Try again in a moment.";
    }
  }
  function paintLand(anew) {
    if (!landEl.classList.contains("open") || !ground) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gold = Number((c && c.gold) || 0), gems = Number((c && c.gems) || 0), out = !!(c && c.bar && c.bar.passed_out);
    const own = myLand();
    if (!c && landTab === "mine") landTab = "land";
    if (c) landEl.querySelector("#l-purse").textContent = `${c.name} has ${gemsOf(gems)} and ${coins(gold)}`;
    const open = (ground.lots || []).filter((l) => l.state === "sale");
    const tabs = [["land", `Land for sale (${open.length})`], ["build", "Houses"], ...(c ? [["mine", `Yours (${own.length})`]] : [])];
    const tabsHtml = tabs.map(([k, w]) => `<button role="tab" data-ltab="${k}" aria-selected="${landTab === k}">${w}</button>`).join("");
    const tabsEl = landEl.querySelector(".l-tabs");
    if (tabsEl.__html !== tabsHtml) {
      const at = tabsEl.contains(document.activeElement) ? document.activeElement.dataset.ltab : null;
      tabsEl.innerHTML = tabsEl.__html = tabsHtml;
      if (at) tabsEl.querySelector(`[data-ltab="${at}"]`)?.focus();
    }
    if (landTab === "build" && !own.some((o) => String(o.code) === homeForm.lot && !o.up)) {
      const o = own.find((x) => !x.up && !x.house);
      homeForm.lot = o ? String(o.code) : "";
    }
    const list = landEl.querySelector(".g-list");
    const now = Date.now() / 1000;
    const key = JSON.stringify([landTab, !!c, gold, gems, out, landSpot, landSize, c && c.at && c.at.world, landSure, homeForm.lot, homeForm.plan, homeForm.wall, homeForm.roof, ground.lots.map((l) => [l.code, l.state, l.house, l.owner]), own.map((o) => [o.code, o.up, o.locked, o.house && [o.house.name, o.house.building && o.house.ready > now]])]);
    if (!anew && list.__html === key) return;
    list.__html = key;
    const focus = list.contains(document.activeElement) ? document.activeElement.id : "", top = list.scrollTop, was = list.querySelector(".l-world"), side = was ? [was.scrollLeft, was.scrollTop] : null;
    landEl.querySelector(".g-board").classList.toggle("wide", landTab === "land");
    list.innerHTML = landTab === "build" ? housesPage(c, own, gems, out) : landTab === "mine" ? ownPage(own, now, out) : landPage(c, gems, out);
    list.scrollTop = top;
    if (focus) (document.getElementById(focus) || landEl.querySelector(".g-close")).focus({ preventScroll: true });
    if (landTab === "build") homePicture();
    if (landTab !== "land") return;
    const world = list.querySelector(".l-world");
    if (world && side) [world.scrollLeft, world.scrollTop] = side;
    markLot();
    // (Those with land for sale first; one that's close to is looked at afresh.)
    if (landSpot) wantPic(areaId(ground.areas.find((a) => spotKey(a) === landSpot) || {}), 8000);
    else for (const a of [...ground.areas].sort((p, q) => Number(!ground.lots.some((l) => spotKey(l) === spotKey(p))) - Number(!ground.lots.some((l) => spotKey(l) === spotKey(q))))) wantPic(areaId(a), 600000);
  }
  // The map: first the whole country, every area in its place with its roads and the lots marked
  // where they are; then, clicked, one area close to, with each lot as big as it is on the ground.
  const LAND_W = 240, LAND_H = 150, LAND_GAP = 40;
  const LAND_STATES = { sale: ["For sale", "#8df07f"], yours: ["Yours", "#ffce3a"], auction: ["Up for auction", "#f09bff"], sold: ["Sold", "#ff9a7d"] };
  const landTown = () => { const who = menuBuyer(); return who ? active.world : townOf(onScreen()); };
  const areaId = (a) => (a.slug ? `${landTown().slice(0, 48 - 2 - a.slug.length)}__${a.slug}` : landTown());
  const fitsSize = (l) => !landSize || l.large === (landSize === "large");
  // The pictures of the areas, kept while the board's open. Loaded a few at a time.
  const areaPics = {}, picQueue = [];
  let picsGoing = 0, landWays = null;
  function wantPic(id, age) {
    const has = areaPics[id];
    if (has && (has.busy || Date.now() - has.at < age)) return;
    areaPics[id] = { url: has ? has.url : "", at: Date.now(), busy: true };
    picQueue.push(id);
    while (picsGoing < (STANDALONE ? 1 : 6) && picQueue.length) nextPic();
  }
  async function nextPic() {
    const id = picQueue.shift(), pic = areaPics[id];
    if (!pic) return;
    picsGoing += 1;
    try {
      if (STANDALONE) pic.url = (window.__wbLocalMap && (await window.__wbLocalMap(id))) || "";
      else {
        const res = await fetch(`${apiBase}/api/worlds/${encodeURIComponent(id)}/map.png`);
        if (!res.ok) throw new Error("no picture");
        const old = pic.url;
        pic.url = URL.createObjectURL(await res.blob());
        if (old) setTimeout(() => URL.revokeObjectURL(old), 2000);
      }
    } catch { pic.at = 0; }
    pic.busy = false;
    picsGoing -= 1;
    if (landEl.classList.contains("open")) for (const im of landEl.querySelectorAll("[data-pic]")) if (im.dataset.pic === id && pic.url) im.setAttribute("href", pic.url);
    if (picQueue.length && landEl.classList.contains("open")) nextPic(); else picQueue.length = 0;
  }
  function forgetPics() {
    for (const id of Object.keys(areaPics)) { if (/^blob:/.test(areaPics[id].url)) URL.revokeObjectURL(areaPics[id].url); delete areaPics[id]; }
  }
  const areaImage = (a, x, y) => { const id = areaId(a); return `<image data-pic="${escapeHtml(id)}" x="${x}" y="${y}" width="${LAND_W}" height="${LAND_H}" ${areaPics[id] && areaPics[id].url ? `href="${escapeHtml(areaPics[id].url)}"` : ""}/>`; };
  const theyAreIn = (a, c) => !!(c && c.at && c.at.world === areaId(a));
  function landPage(c, gems, out) {
    const at = {};
    for (const l of ground.lots) (at[spotKey(l)] = at[spotKey(l)] || []).push(l);
    const here = landSpot && ground.areas.find((a) => spotKey(a) === landSpot);
    const keys = `<span class="l-keys">${Object.values(LAND_STATES).map(([w, col]) => `<span><i style="background:${col}"></i>${w}</span>`).join("")}</span>`;
    const sizes = `<span class="l-chips" role="group" aria-label="Which lots to show">${[["", "Any size"], ["large", "Large lots"], ["small", "Small lots"]].map(([k, w]) => `<button id="size${k}" data-size="${k}" aria-pressed="${landSize === k}">${w}</button>`).join("")}</span>`;
    return here ? areaPage(here, at, c, gems, out, sizes, keys) : countryPage(at, c, sizes, keys);
  }
  function countryPage(at, c, sizes, keys) {
    const ox = (col) => col * (LAND_W + LAND_GAP), oy = (row) => row * (LAND_H + LAND_GAP);
    const n = Math.round(Math.sqrt(ground.areas.length)), wide = ox(n) - LAND_GAP, tall = oy(n) - LAND_GAP;
    const spots = (landWays && landWays.spots) || [], round = (key, fill, line) => {
      const of = spots.filter((s) => s[key]);
      if (!of.length) return "";
      const cols = of.map((s) => s.col), rows = of.map((s) => s.row), x = ox(Math.min(...cols)) - 10, y = oy(Math.min(...rows)) - 33;
      return `<rect x="${x}" y="${y}" width="${ox(Math.max(...cols)) + LAND_W + 10 - x}" height="${oy(Math.max(...rows)) + LAND_H + 8 - y}" rx="6" fill="${fill}" stroke="${line}" stroke-width="2"/>`;
    };
    // (The sea along the foot of it, up to where it comes in on the coast.)
    const coast = spots.filter((s) => s.sea).sort((p, q) => p.col - q.col);
    const sea = coast.length ? `<path fill="#20527a" d="M -2000 ${oy(coast[0].row) + coast[0].sea[0]} ${coast.map((s) => `L ${ox(s.col)} ${oy(s.row) + s.sea[0]} L ${ox(s.col) + LAND_W} ${oy(s.row) + s.sea[1]}`).join(" ")} L ${wide + 2000} ${oy(coast[coast.length - 1].row) + coast[coast.length - 1].sea[1]} V ${tall + 400} H -2000 Z"/>` : "";
    const roads = ((landWays && landWays.ways) || []).map((w) => {
      const [ac, ar] = w.a, d = w.east_west ? `M ${ox(ac) + LAND_W - 1} ${oy(ar) + w.along + 1} h ${LAND_GAP + 2}` : `M ${ox(ac) + w.along + 1} ${oy(ar) + LAND_H - 1} v ${LAND_GAP + 2}`;
      return `<path d="${d}" stroke="#15161a" stroke-width="5"/><path d="${d}" stroke="${w.road ? "#6a6a70" : "#c9b083"}" stroke-width="3.4"/>`;
    }).join("");
    const areas = ground.areas.map((a) => {
      const x = ox(a.col), y = oy(a.row), lots = (at[spotKey(a)] || []).filter(fitsSize), sale = lots.filter((l) => l.state === "sale").length;
      const said = !at[spotKey(a)] ? "Not for sale" : sale ? `${sale} for sale` : landSize ? `No ${landSize} lots` : "All sold";
      const wide = said.length * 13.5 + 20, mine = theyAreIn(a, c);
      return `<g class="l-area${sale ? "" : " none"}${mine ? " me" : ""}" id="ar${a.col}-${a.row}" data-spot="${spotKey(a)}" role="button" tabindex="0" aria-label="${escapeHtml(a.name)}: ${said}${a.far ? `, ${escapeHtml(a.far)} from town` : ""}${mine ? `. ${escapeHtml(c.name)} is here` : ""}">
        <title>${escapeHtml(a.name)}: ${said}. ${escapeHtml(a.about[0].toUpperCase() + a.about.slice(1))}${a.far ? `, ${escapeHtml(a.far)} from town` : ""}.</title>
        <rect x="${x}" y="${y}" width="${LAND_W}" height="${LAND_H}" fill="#3d5f3c"/>${areaImage(a, x, y)}<rect class="l-dim" x="${x}" y="${y}" width="${LAND_W}" height="${LAND_H}"/>
        ${lots.map((l) => { const [x0, y0, x1, y1] = l.rect, w = x1 - x0 + 1, h = y1 - y0 + 1; return `<rect x="${x + x0 - 1.5}" y="${y + y0 - 1.5}" width="${w + 3}" height="${h + 3}" rx="2" fill="${LAND_STATES[l.state][1]}" stroke="#10202f" stroke-width="2.4"/>`; }).join("")}
        <rect class="l-frame" x="${x}" y="${y}" width="${LAND_W}" height="${LAND_H}" rx="2"/>
        <text class="l-name" x="${x + 2}" y="${y - 7}">${escapeHtml(a.name)}</text>
        ${at[spotKey(a)] ? `<rect class="l-pill" x="${x + LAND_W - wide - 5}" y="${y + LAND_H - 36}" width="${wide}" height="31" rx="15"/><text class="l-said" x="${x + LAND_W - wide / 2 - 5}" y="${y + LAND_H - 12}" text-anchor="middle">${said}</text>` : ""}
        ${mine ? `<circle cx="${x + 17}" cy="${y + LAND_H - 18}" r="8" fill="#ffffff" stroke="#c0322b" stroke-width="5"/><text class="l-said" x="${x + 32}" y="${y + LAND_H - 11}" style="fill:#fff;paint-order:stroke;stroke:#10202f;stroke-width:5px">${escapeHtml(c.name)}</text>` : ""}</g>`;
    }).join("");
    return `<div class="l-bar">${sizes}<span class="l-tip">Click an area to look closer. The dark ones have no land for sale.</span>${keys}</div>
      <div class="l-world"><svg viewBox="-16 -40 ${wide + 32} ${tall + 56}" role="group" aria-label="The whole country, with the land for sale">${sea}${round("forest", "#16301f", "#6fae7c")}${round("resort", "#22344d", "#a9cdf2")}<g fill="none">${roads}</g>${areas}</svg></div>`;
  }
  function areaPage(a, at, c, gems, out, sizes, keys) {
    const all = at[spotKey(a)] || [], lots = all.filter(fitsSize);
    const plots = lots.map((l) => {
      const [x0, y0, x1, y1] = l.rect, w = x1 - x0 + 1, h = y1 - y0 + 1, col = LAND_STATES[l.state][1];
      return `<g class="l-lot" id="lot${Number(l.code)}" data-lot="${Number(l.code)}" role="button" tabindex="0" aria-label="Lot ${Number(l.n)}, ${l.large ? "large" : "small"}, ${l.state === "sale" ? gemsOf(l.gems) : LAND_STATES[l.state][0]}">
        <rect class="l-plot" x="${x0}" y="${y0}" width="${w}" height="${h}" rx="1" stroke="${col}" fill="${col}"/>
        <rect x="${x0 + w / 2 - 8.5}" y="${y0 - 8}" width="17" height="7.4" rx="2" fill="#10202f"/><text x="${x0 + w / 2}" y="${y0 - 2.4}" text-anchor="middle" fill="${col}">Lot ${Number(l.n)}</text></g>`;
    }).join("");
    const ways = (landWays && landWays.ways) || [];
    const next = (a.next || []).map((n) => {
      const link = ways.find((w) => [w.a, w.b].every(([p, q]) => (p === a.col && q === a.row) || (p === n.col && q === n.row)));
      const along = link ? link.along + 1 : 0, up = n.way === "north" || n.way === "south", len = n.name.length * 4.1 + 16;
      const m = Math.min((up ? LAND_W : LAND_H) - len / 2, Math.max(len / 2, along || (up ? LAND_W : LAND_H) / 2));
      const x = up ? m : n.way === "west" ? -7 : LAND_W + 7, y = up ? (n.way === "north" ? -7 : LAND_H + 7) : m;
      const said = { north: `\u2191 ${n.name}`, south: `\u2193 ${n.name}`, west: `\u2191 ${n.name}`, east: `\u2191 ${n.name}` }[n.way];
      return `<g class="l-next" id="nx${n.way}" data-spot="${spotKey(n)}" role="button" tabindex="0" aria-label="${escapeHtml(n.name)}, to the ${n.way}" transform="translate(${x} ${y})${up ? "" : ` rotate(${n.way === "west" ? -90 : 90})`}"><title>${escapeHtml(n.name)}, to the ${n.way} by ${n.road ? "road" : "trail"}</title><rect x="${-len / 2}" y="-5.5" width="${len}" height="11" rx="3"/><text y="2.6" text-anchor="middle">${escapeHtml(said)}</text></g>`;
    }).join("");
    const cards = lots.map((l) => {
      const does = l.state === "sale"
        ? `<span class="l-does"><span class="g-price">${ICON_GEM(16)}${fmt(l.gems)}</span>${c ? `<button class="g-use g-sell" id="buy${Number(l.code)}" data-buy="${Number(l.code)}" aria-disabled="${out || l.gems > gems}" aria-label="Buy ${escapeHtml(l.address)} for ${gemsOf(l.gems)}">Buy</button>` : ""}</span>`
        : `<span class="l-does">${l.state === "yours" ? `<button class="g-use" id="own${Number(l.code)}" data-ltab="mine">See yours</button>` : l.state === "auction" ? `<button class="g-use" id="see${Number(l.code)}" data-bids="1">See the bids</button>` : ""}</span>`;
      const state = l.state === "sold" ? `Sold to ${escapeHtml(l.owner)}` : LAND_STATES[l.state][0];
      return `<div class="g-item l-card" data-lot="${Number(l.code)}" style="border-left-color:${LAND_STATES[l.state][1]}"><span class="g-what"><b>Lot ${Number(l.n)} <small style="color:${LAND_STATES[l.state][1]}">${state}</small></b><span>${l.large ? "Large" : "Small"}, ${escapeHtml(l.size)} steps · ${l.large ? "any house fits" : "takes a cabin, cottage or farmhouse"}</span>${a.town ? "" : `<span>${escapeHtml(l.far[0].toUpperCase() + l.far.slice(1))} from town</span>`}${l.house ? `<span>${escapeHtml(l.house)} stands on it</span>` : ""}</span>${does}</div>`;
    }).join("");
    const n = Math.round(Math.sqrt(ground.areas.length));
    const mini = ground.areas.map((o) => { const sale = (at[spotKey(o)] || []).some((l) => l.state === "sale"), on = spotKey(o) === landSpot; return `<rect data-spot="${spotKey(o)}" x="${o.col * 12}" y="${o.row * 8}" width="11" height="7" rx="1" fill="${on ? "#ffce3a" : o.town ? "#e7d3a0" : sale ? "#6fae63" : "#33505f"}"${on ? ' stroke="#fff"' : ""}><title>${escapeHtml(o.name)}</title></rect>`; }).join("");
    const none = !all.length ? "Walt sells no land here: he only sells open ground with nothing on it, well away from the Nephilim." : !lots.length ? `There are no ${landSize} lots here.` : "";
    return `<div class="l-bar"><button class="g-use l-back" id="l-back" data-spot="">\u2190 Whole map</button>${sizes}${keys}</div>
      <div class="l-close"><div><svg class="l-big" viewBox="-14 -14 ${LAND_W + 28} ${LAND_H + 28}" role="group" aria-label="${escapeHtml(a.name)} from above"><rect width="${LAND_W}" height="${LAND_H}" fill="#3d5f3c"/>${areaImage(a, 0, 0)}<rect width="${LAND_W}" height="${LAND_H}" fill="none" stroke="#10202f"/>${plots}${next}</svg></div>
      <div class="l-side"><div class="l-where"><svg viewBox="-1 -1 ${n * 12 + 1} ${n * 8 + 1}" role="img" aria-label="Where ${escapeHtml(a.name)} is on the whole map">${mini}</svg><div><h3>${escapeHtml(a.name)}</h3><div class="l-note">${escapeHtml(a.about[0].toUpperCase() + a.about.slice(1))}.${a.far ? ` ${escapeHtml(a.far[0].toUpperCase() + a.far.slice(1))} from town.` : ""}${theyAreIn(a, c) ? ` <b>${escapeHtml(c.name)} is here.</b>` : ""}</div></div></div>
      ${none ? `<div class="l-note">${none}</div>` : ""}<div class="l-lots">${cards}</div></div></div>`;
  }
  // Shows which lot's picked, on the picture and in the list.
  function markLot(bring) {
    landEl.querySelectorAll("[data-lot]").forEach((el) => {
      const on = Number(el.dataset.lot) === landLot;
      el.classList.toggle("on", on);
      if (on && bring && el.classList.contains("l-card")) el.scrollIntoView({ block: "nearest" });
    });
  }
  function housesPage(c, own, gems, out) {
    const free = own.filter((o) => !o.up), at = free.find((o) => String(o.code) === homeForm.lot), f = homeForm;
    const plans = ground.plans.map((p) => `<button class="g-item${p.id === f.plan ? " on" : ""}" id="plan${Number(p.id)}" data-plan="${Number(p.id)}" aria-pressed="${p.id === f.plan}"><img src="${escapeHtml(p.picture)}" alt=""><span class="g-what"><b>${escapeHtml(p.name)}</b><span>${escapeHtml(p.note)}</span><span>${p.large ? "Needs a large lot" : "Fits any lot"} · a safe, a chest for ${fmt(p.keeps)} things and a garage for ${p.garage === 1 ? "a car" : `${Number(p.garage)} cars`}</span></span><span class="g-price">${ICON_GEM(16)}${fmt(p.price)}</span></button>`).join("");
    const plan = ground.plans[f.plan] || ground.plans[0];
    const swatches = (of, kind, on) => of.map((w, i) => `<button class="l-swatch" id="${kind}${i}" data-${kind}="${i}" style="background:${escapeHtml(w.colour)}" aria-pressed="${i === on}" aria-label="${escapeHtml(w.name)}" title="${escapeHtml(w.name)}"></button>`).join("");
    const lots = free.map((o) => `<button id="on${Number(o.code)}" data-on="${Number(o.code)}" aria-pressed="${String(o.code) === f.lot}">${escapeHtml(o.what)}</button>`).join("");
    const busy = at && at.house && at.house.building && at.house.ready > Date.now() / 1000;
    const why = !c ? "To build, play as a character first." : !free.length ? "Buy a lot of land first: then the house goes on it." : !at ? "Pick which lot it goes on." : plan.large && !at.large ? `A ${plan.name} needs a large lot.` : busy ? "The crew is still busy there." : plan.price > gems ? `A ${plan.name} is ${gemsOf(plan.price)}, and ${c.name} has ${fmt(gems)}.` : "";
    const over = at && at.house;
    const go = over && !why ? (landSure === "build" ? `Yes, pull ${escapeHtml(over.name)} down` : `Replace ${escapeHtml(over.name)}`) : `Build it for ${gemsOf(plan.price)}`;
    return `<h3>Which house?</h3><div class="g-grid">${plans}</div>
      <div class="l-build"><img id="l-look" src="${escapeHtml(plan.picture)}" alt="What it will look like"><div class="l-rows">
        ${free.length ? `<div class="l-row"><span class="l-label">On</span><span class="l-chips">${lots}</span></div>` : ""}
        <div class="l-row"><span class="l-label">Walls</span><span class="l-chips">${swatches(ground.walls, "wall", f.wall)}</span></div>
        <div class="l-row"><span class="l-label">Roof</span><span class="l-chips">${swatches(ground.roofs, "roof", f.roof)}</span></div>
        <div class="l-row"><label for="l-name">Name</label><input id="l-name" maxlength="30" value="${escapeHtml(f.name)}" placeholder="${escapeHtml(c ? `${c.name}'s ${plan.name.split(" ").pop()}` : plan.name)}"></div>
        <div class="l-note" style="margin:0">${why || (over ? `It takes the place of ${escapeHtml(over.name)}, and costs ${gemsOf(plan.price)}. There's nothing back for the old one, and cars in its garage go back to the dealership.` : "It takes about a minute to go up.")}</div>
        <button class="l-go${landSure === "build" ? " sure" : ""}" id="l-go" aria-disabled="${!!why || out}">${go}</button></div></div>`;
  }
  function ownPage(own, now, out) {
    if (!own.length) return `<div class="l-note">No land yet. Buy a lot, have Walt build on it, and it's all listed here.</div>`;
    return `<div class="g-grid">${own.map((o) => {
      const h = o.house, busy = h && h.building && h.ready > now;
      const state = o.up ? "Up for auction" : busy ? "Going up now: it takes about a minute" : h ? `${h.plan_name}, ${o.locked ? "locked" : "unlocked"}` : "Nothing built on it yet";
      return `<div class="g-item l-own"><img src="${escapeHtml(h ? h.picture : o.deed)}" alt=""><span class="g-what"><b>${escapeHtml(h ? h.name : o.address)}</b>${h ? `<span>${escapeHtml(o.address)}</span>` : ""}<span>${o.large ? "Large lot" : "Small lot"} · ${escapeHtml(state)}</span></span>
        <span class="l-does"><button class="g-use" id="go${Number(o.code)}" data-go="${Number(o.code)}" aria-disabled="${out}">Go there</button>${h && !busy && !o.up ? `<button class="g-use" id="sf${Number(o.code)}" data-home="${Number(o.code)}">Safe, chest, garage</button>` : ""}${h && !busy ? `<button class="g-use" id="lk${Number(o.code)}" data-key="${o.locked ? "unlock" : "lock"}" data-of="${Number(o.code)}" aria-disabled="${out}" aria-label="${o.locked ? "Unlock" : "Lock"} ${escapeHtml(h.name)}">${o.locked ? "Unlock it" : "Lock it"}</button>` : ""}${o.up ? "" : `<button class="g-use" id="bo${Number(o.code)}" data-build="${Number(o.code)}">${h ? "Rebuild" : "Build on it"}</button><button class="g-use g-sell" id="au${Number(o.code)}" data-auction="${Number(o.code)}">Auction it</button>`}</span></div>`;
    }).join("")}</div>`;
  }
  // The house as it'd look, in the colours picked.
  async function homePicture() {
    const { plan, wall, roof } = homeForm, key = `plan=${plan}&wall=${wall}&roof=${roof}`;
    try {
      homePictures[key] = homePictures[key] || (await (await fetch(`${apiBase}/api/land/house?${key}`)).json()).picture;
    } catch { return; }
    const img = landEl.querySelector("#l-look");
    if (img && homePictures[key] && key === `plan=${homeForm.plan}&wall=${homeForm.wall}&roof=${homeForm.roof}`) img.src = homePictures[key];
  }
  function landSays(text, how) {
    const foot = landEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  async function doLand(body, off, why, where) {
    const who = menuBuyer();
    if (!who || menuBusy) return false;
    if (off) {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      landSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : why, "no");
      return false;
    }
    const got = await atTheShop(who, where || "land", body, landEl, landSays);
    await loadLand();
    return !!got;
  }
  function closeLand() {
    if (!landEl.classList.contains("open")) return;
    landEl.classList.remove("open");
    clearInterval(landTimer);
    if (!STANDALONE) forgetPics();
  }
  landEl.addEventListener("input", (e) => { if (e.target.id === "l-name") homeForm.name = e.target.value; });
  landEl.addEventListener("click", async (e) => {
    if (Date.now() - landAt <= 400) return;
    if (e.target === landEl) { closeLand(); return; }
    const b = e.target.closest("button, [data-spot], [data-lot]");
    if (!b) return;
    const off = b.getAttribute("aria-disabled") === "true", d = b.dataset;
    const sure = landSure;
    landSure = "";
    if (d.ltab) { landTab = d.ltab; paintLand(); }
    else if (d.spot !== undefined) {
      landSpot = d.spot;
      landLot = -1;
      paintLand();
      landEl.querySelector(".g-list").scrollTop = 0;
      if (b.id !== "l-back" && landSpot) landEl.querySelector("#l-back")?.focus({ preventScroll: true });
    } else if (d.lot) { landLot = Number(d.lot); markLot(true); }
    else if (d.size !== undefined) { landSize = d.size; paintLand(); }
    else if (d.bids) openAuction({});
    else if (d.buy) doLand({ do: "buy", lot: `#${d.buy}` }, off, `${active.name} doesn't have enough gems for that.`);
    else if (d.plan) { homeForm.plan = Number(d.plan); paintLand(); }
    else if (d.wall) { homeForm.wall = Number(d.wall); paintLand(); }
    else if (d.roof) { homeForm.roof = Number(d.roof); paintLand(); }
    else if (d.on) { buildOn(d.on); paintLand(); }
    else if (d.build) { buildOn(d.build); paintLand(); landEl.querySelector(".g-list").scrollTop = 0; }
    else if (d.go) { if (await doLand({ do: "visit", lot: `#${d.go}` }, off, "")) { const said = landEl.querySelector(".g-foot").textContent; closeLand(); toast(said); } }
    else if (d.home) openHome("chest", `#${d.home}`);
    else if (d.key) doLand({ do: d.key, house: `#${d.of}` }, off, "", "home");
    else if (d.auction) openAuction({ sell: "", id: `land:#${d.auction}` });
    else if (b.id === "l-go") {
      const f = homeForm, own = myLand().find((o) => String(o.code) === f.lot), note = landEl.querySelector(".l-build .l-note");
      if (!off && own && own.house && sure !== "build") { landSure = "build"; paintLand(); return; }
      if (await doLand({ do: "build", lot: `#${f.lot}`, plan: f.plan, walls: f.wall, roof: f.roof, called: own && own.house && own.house.name === f.name.trim() ? "" : f.name.trim() }, off, note ? note.textContent : "")) homeForm.name = "";
    }
    if (sure && !landSure) paintLand();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && landEl.classList.contains("open")) { e.stopPropagation(); closeLand(); }
  }, true);
  // (The map's areas and lots are pressed from the keyboard as buttons are.)
  landEl.addEventListener("keydown", (e) => {
    if ((e.key === "Enter" || e.key === " ") && e.target instanceof SVGElement && e.target.matches("[data-spot], [data-lot]")) { e.preventDefault(); e.target.dispatchEvent(new MouseEvent("click", { bubbles: true })); }
  });
  window.__wbOpenLand = (code) => openLand({ code: Number(code) });

  // ── At home: the chest, the safe and the furniture ──
  // In a house they've had built, along with its garage and the key to the front door. It's opened by
  // clicking the safe, the chest or a bay of the garage in there (clicking
  // the rest of the furniture just uses it), from "Yours" on Walt's board, by asking in the talk
  // window, or by the character's AI (SHOW_HOME). What's in it is only ever shown to whoever's it is.
  let homeAt = 0, homeTypedAt = 0, homeTab = "chest", homeCode = -1, homeWall = "";
  const homeAskedSeen = {}, homeTyped = {};
  function homeAsked(id, at) {
    if (!at || homeAskedSeen[id] === at) return;
    homeAskedSeen[id] = at;
    if (Date.now() - homeTypedAt < 45000) { homeTypedAt = 0; return; }
    openHome("chest");
  }
  const atHome = () => { const who = menuBuyer(); return (who && activeSheet && activeSheet.id === who.id && activeSheet.home) || null; };
  function openHome(tab, which) {
    const h = atHome(), own = (h && h.houses) || [];
    homeTab = ["chest", "safe", "walls", "garage", "do"].includes(tab) ? tab : "chest";
    if (!carStock) fetch(`${apiBase}/api/cars`).then((r) => (r.ok ? r.json() : null)).then((g) => { if (g) { carStock = g.stock || []; paintHome(true); } }).catch(() => {});
    const want = which && own.find((o) => `#${o.code}` === which || o.name === which);
    const it = want || own.find((o) => o.inside) || own.find((o) => o.code === homeCode) || own[0];
    homeCode = it ? it.code : -1;
    if (homeEl.classList.contains("open")) { paintHome(true); return; }
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeBank();
    closeCasino();
    homeEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="At home"><button class="g-close" aria-label="Close">&times;</button>
      <div class="g-head"><b id="h-name">AT HOME</b><span id="h-purse"></span></div>
      <div class="l-tabs" role="tablist"></div>
      <div class="g-list" tabindex="0"></div>
      <div class="g-foot" role="status"></div></div>`;
    homeEl.classList.add("open");
    homeAt = Date.now();
    homeEl.querySelector(".g-close").addEventListener("click", closeHome);
    homeEl.querySelector(".g-close").focus();
    const who = menuBuyer();
    homeSays(!who ? "To use a house, play as a character first." : own.length ? `Only ${who.name} can open the safe and the chest. If they're out, they go home first.` : "");
    paintHome(true);
  }
  function paintHome(anew) {
    if (!homeEl.classList.contains("open")) return;
    const h = atHome(), c = h && activeSheet, own = (h && h.houses) || [], here = h && h.here;
    const it = own.find((o) => o.code === homeCode) || own[0];
    if (!it) homeTab = "do";
    const gold = Number((c && c.gold) || 0), gems = Number((c && c.gems) || 0), out = !!(c && c.bar && c.bar.passed_out);
    homeEl.querySelector("#h-name").textContent = (homeTab === "do" && here && !(it && it.inside) ? here.name : it ? it.name : "At home").toUpperCase();
    homeEl.querySelector("#h-purse").textContent = c ? `${c.name} has ${coins(gold)} and ${gemsOf(gems)}` : "";
    const tabs = [...(it ? [["chest", `Storage (${it.used} of ${it.slots})`], ["walls", `Walls (${it.walls.length} of ${it.pegs})`], ["safe", "Safe"], ["garage", `Garage (${it.cars.length} of ${it.garage})`]] : []), ["do", "Things to do"]];
    const tabsHtml = tabs.map(([k, w]) => `<button role="tab" data-htab="${k}" aria-selected="${homeTab === k}">${w}</button>`).join("");
    const tabsEl = homeEl.querySelector(".l-tabs");
    if (tabsEl.__html !== tabsHtml) {
      const at = tabsEl.contains(document.activeElement) ? document.activeElement.dataset.htab : null;
      tabsEl.innerHTML = tabsEl.__html = tabsHtml;
      if (at) tabsEl.querySelector(`[data-htab="${at}"]`)?.focus();
    }
    const list = homeEl.querySelector(".g-list");
    const cars = (c && c.cars && c.cars.owned) || [];
    const key = JSON.stringify([homeTab, homeCode, gold, gems, out, h, cars, homeWall]);
    if (!anew && list.__html === key) return;
    list.__html = key;
    const focus = list.contains(document.activeElement) ? document.activeElement.id : "", top = list.scrollTop;
    const pick = own.length > 1 && homeTab !== "do" ? `<div class="l-chips h-pick" role="group" aria-label="Which house">${own.map((o) => `<button id="hh${Number(o.code)}" data-house="${Number(o.code)}" aria-pressed="${o.code === it.code}">${escapeHtml(o.name)}</button>`).join("")}</div>` : "";
    list.innerHTML = pick + (it && (homeTab !== "do" || it.inside || !here) ? doorBar(it, out) : "") + (homeTab === "garage" ? garagePage(it, cars, out) : homeTab === "chest" ? chestPage(h, it, out) : homeTab === "walls" ? wallsPage(h, it, out) : homeTab === "safe" ? safePage(it, gold, gems, out) : doPage(c, h, it, out));
    list.scrollTop = top;
    if (focus) (document.getElementById(focus) || homeEl.querySelector(".g-close")).focus({ preventScroll: true });
  }
  function chestPage(h, it, out) {
    const row = (t, what, word, off) => `<div class="g-item" ${rarOf(t)} title="${escapeHtml(t.description || "")}">${drinkIcon(t)}<span class="g-what"><b>${escapeHtml(t.name)}${t.qty > 1 ? ` (${fmt(t.qty)})` : ""}</b><span class="rl">${escapeHtml(t.rarity_label)}${t.in_use ? " · in use" : ""}</span></span>
      <span class="g-does">${t.qty > 1 ? `<button class="g-use" id="${what}1-${Number(t.id)}" data-move="${what}" data-thing="${Number(t.id)}" data-qty="1" aria-disabled="${out || off}" aria-label="${word} one ${escapeHtml(t.name)}">${word} 1</button>` : ""}<button class="g-use g-sell" id="${what}-${Number(t.id)}" data-move="${what}" data-thing="${Number(t.id)}" aria-disabled="${out || off}" aria-label="${word} ${t.qty > 1 ? "all the" : "the"} ${escapeHtml(t.name)}">${word}${t.qty > 1 ? " all" : ""}</button></span></div>`;
    const bag = h.carrying || [];
    return `<div class="h-two"><section><h3>In the chest</h3><div class="g-grid">${it.things.map((t) => row(t, "fetch", "Take", false)).join("") || `<div class="l-note">Nothing yet. There's room for ${fmt(it.slots)} things.</div>`}</div></section>
      <section><h3>Carrying</h3><div class="g-grid">${bag.map((t) => row(t, "store", "Store", false)).join("") || `<div class="l-note">Nothing in the inventory.</div>`}</div></section></div>`;
  }
  // What's hung up, by the room it's in, and what they've got to hang: on the wall that's picked.
  function wallsPage(h, it, out) {
    if (!it.rooms.includes(homeWall)) homeWall = "";
    const row = (t, says, btn) => `<div class="g-item" ${rarOf(t)} title="${escapeHtml(t.description || "")}">${drinkIcon(t)}<span class="g-what"><b>${escapeHtml(t.name)}${t.qty > 1 ? ` (${fmt(t.qty)})` : ""}</b><span>${says}</span></span><span class="g-does">${btn}</span></div>`;
    const up = [...it.walls].sort((a, b) => it.rooms.indexOf(a.room) - it.rooms.indexOf(b.room)), full = up.length >= it.pegs, bag = h.carrying || [];
    const down = (t) => `<button class="g-use" id="w-down-${Number(t.peg)}" data-wall="unhang" data-thing="#${Number(t.peg)}" aria-disabled="${out}" aria-label="Take the ${escapeHtml(t.name)} down">Take down</button>`;
    const hang = (t) => `<button class="g-use g-sell" id="w-up-${Number(t.id)}" data-wall="hang" data-thing="${Number(t.id)}" aria-disabled="${out || full}" aria-label="Hang up the ${escapeHtml(t.name)}">Hang up</button>`;
    return `<div class="h-two"><section><h3>On the walls</h3><div class="g-grid">${up.map((t) => row(t, escapeHtml(t.room), down(t))).join("") || `<div class="l-note">Nothing yet. There's room for ${fmt(it.pegs)} things, and anybody who comes in can see them.</div>`}</div></section>
      <section><h3>Carrying</h3><div class="l-chips h-where" role="group" aria-label="Where to hang it"><span>Hang it in</span>${["", ...it.rooms].map((r, i) => `<button id="hw${i}" data-where="${escapeHtml(r)}" aria-pressed="${homeWall === r}">${r ? escapeHtml(r) : "Anywhere"}</button>`).join("")}</div>
      <div class="g-grid">${bag.map((t) => row(t, `<span class="rl">${escapeHtml(t.rarity_label)}</span>${t.in_use ? " · in use" : ""}`, hang(t))).join("") || `<div class="l-note">Nothing in the inventory.</div>`}</div></section></div>`;
  }
  // The front door: locked, nobody else gets in or sees in.
  function doorBar(it, out) {
    return `<div class="h-door${it.locked ? " shut" : ""}"><span><b>${it.locked ? "Locked" : "Unlocked"}</b> ${it.locked ? "Only you can go in or look inside." : "Anybody can come in."}</span><button class="g-use g-sell" id="h-key" data-key="${it.locked ? "unlock" : "lock"}" aria-disabled="${out}">${it.locked ? "Unlock the door" : "Lock the door"}</button></div>`;
  }
  function garagePage(it, cars, out) {
    const full = it.cars.length >= it.garage;
    const row = (o, says, btn) => `<div class="g-item">${drinkIcon((carStock || []).find((g) => g.name === o.name))}<span class="g-what"><b>${escapeHtml(o.name)}</b><span>${says}</span></span><span class="g-does">${btn}</span></div>`;
    const here = cars.filter((o) => it.cars.includes(o.name)), away = cars.filter((o) => !it.cars.includes(o.name));
    const drive = (o) => `<button class="g-use g-sell" id="h-out-${escapeHtml(o.name)}" data-garage="drive" data-item="${escapeHtml(o.name)}" aria-disabled="${out}" aria-label="Drive the ${escapeHtml(o.name)}">Drive</button>`;
    const keep = (o) => `<button class="g-use g-sell" id="h-in-${escapeHtml(o.name)}" data-garage="park" data-item="${escapeHtml(o.name)}" aria-disabled="${out || full}" aria-label="Keep the ${escapeHtml(o.name)} here">Keep it here</button>`;
    return `<div class="h-two"><section><h3>In the garage</h3><div class="g-grid">${here.map((o) => row(o, "ready to drive", drive(o))).join("") || `<div class="l-note">Empty. There's room for ${it.garage === 1 ? "one car" : `${fmt(it.garage)} cars`}.</div>`}</div></section>
      <section><h3>Kept somewhere else</h3><div class="g-grid">${away.map((o) => row(o, o.out ? "out on the road" : `at ${escapeHtml(o.at)}`, keep(o))).join("") || `<div class="l-note">${cars.length ? "They're all here." : "No cars yet. Dave sells them at the Car Dealership."}</div>`}</div>${full && away.length ? `<div class="l-note">The garage is full. Drive one out to make room.</div>` : ""}</section></div>`;
  }
  function safePage(it, gold, gems, out) {
    const card = (kind, icon, inside, hand) => `<section class="h-safe"><h3>${kind === "gems" ? "Gems" : "Coins"}</h3><div class="h-sum">${icon(26)}<b>${fmt(inside)}</b> in the safe</div><div class="l-note">${fmt(hand)} in hand</div>
      <input id="h-${kind}" type="number" inputmode="numeric" min="1" step="1" value="${escapeHtml(homeTyped[kind] || "")}" placeholder="How many?" aria-label="How many ${kind} to put in or take out">
      <div class="h-btns">${[["put", "Put in", hand, ""], ["take", "Take out", inside, ""], ["put", "Put in all", hand, "all"], ["take", "Take out all", inside, "all"]].map(([what, word, has, all]) => `<button class="g-use${all ? "" : " g-sell"}" id="h-${what}${all}-${kind}" data-money="${kind}" data-safe="${what}" data-all="${all}" aria-disabled="${out || has < 1}">${word}</button>`).join("")}</div></section>`;
    return `<div class="h-two">${card("coins", ICON_COIN, it.coins, gold)}${card("gems", ICON_GEM, it.gems, gems)}</div>
      <div class="l-note">What's in the safe can't be spent or lost, and earns nothing: the bank pays interest on coins.${it.up ? " The house is up for auction, so nothing more can go in." : ""}</div>`;
  }
  function doPage(c, h, it, out) {
    const here = h && h.here;
    if (!c) return `<div class="l-note">To use a house, play as a character first.</div>`;
    if (!here) return it ? `<div class="l-note">${escapeHtml(c.name)} isn't at home just now.</div><button class="l-go" id="h-go" aria-disabled="${out}">Go to ${escapeHtml(it.name)}</button>` : `<div class="l-note">${escapeHtml(c.name)} has no house yet. Foreman Walt sells land and builds on it, at the Construction Company.</div>`;
    return `<div class="g-grid">${here.to_do.map((w, i) => `<button class="g-item h-do" id="do${i}" data-use="${escapeHtml(w.with)}" aria-disabled="${out}"><span class="g-what"><b>${escapeHtml(w.label)}</b></span></button>`).join("")}</div>`;
  }
  function homeSays(text, how) {
    const foot = homeEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  async function doHome(body, off, why, where) {
    const who = menuBuyer();
    if (!who || menuBusy) return null;
    if (off) {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      homeSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : why, "no");
      return null;
    }
    const got = await atTheShop(who, where || (body.do === "visit" ? "land" : "home"), body, homeEl, homeSays);
    paintHome();
    return got;
  }
  function closeHome() { homeEl.classList.remove("open"); }
  homeEl.addEventListener("input", (e) => { const k = { "h-coins": "coins", "h-gems": "gems" }[e.target.id]; if (k) homeTyped[k] = e.target.value; });
  homeEl.addEventListener("keydown", (e) => { const k = { "h-coins": "coins", "h-gems": "gems" }[e.target.id]; if (k && e.key === "Enter") homeEl.querySelector(`#h-put-${k}`).click(); });
  homeEl.addEventListener("click", async (e) => {
    if (Date.now() - homeAt <= 400) return;
    if (e.target === homeEl) { closeHome(); return; }
    const b = e.target.closest("button");
    if (!b) return;
    const off = b.getAttribute("aria-disabled") === "true", d = b.dataset, at = `#${homeCode}`;
    if (d.htab) { homeTab = d.htab; paintHome(); }
    else if (d.house) { homeCode = Number(d.house); paintHome(); }
    else if (d.key) doHome({ do: d.key, house: at }, off, "");
    else if (d.garage) {
      const got = await doHome({ do: d.garage, item: d.item, to: d.garage === "park" ? at : "" }, off, "The garage is full.", "car");
      if (got) { closeHome(); toast(got.text); }
    }
    else if (d.move) doHome({ do: d.move, item: d.thing, qty: d.qty ? Number(d.qty) : "all", house: at }, off, "");
    else if (d.where !== undefined) { homeWall = d.where; paintHome(); }
    else if (d.wall) doHome({ do: d.wall, item: d.thing, place: d.wall === "hang" ? homeWall : "", house: at }, off, `The walls are full. There's room for ${fmt(((atHome() || {}).houses || []).find((o) => o.code === homeCode)?.pegs || 0)} things.`);
    else if (d.safe) {
      const n = Number(homeTyped[d.money]);
      if (!off && !d.all && !(Number.isInteger(n) && n > 0)) { homeSays(`Type how many ${d.money} first, as a whole number.`, "no"); homeEl.querySelector(`#h-${d.money}`).focus(); return; }
      if (await doHome({ do: d.safe, amount: d.all ? "all" : n, currency: d.money, house: at }, off, d.safe === "put" ? `${active.name} has no ${d.money} in hand.` : `There are no ${d.money} in the safe.`)) { homeTyped[d.money] = ""; paintHome(true); }
    } else if (d.use) {
      const got = await doHome({ do: "use", item: d.use }, off, "");
      if (got) { closeHome(); toast(got.text); }
    } else if (b.id === "h-go") {
      const got = await doHome({ do: "visit", lot: at }, off, "");
      if (got) { closeHome(); toast(got.text); }
    }
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && homeEl.classList.contains("open")) { e.stopPropagation(); closeHome(); }
  }, true);
  // Clicked in the house that's open on the screen, by what it is and the house's name.
  window.__wbOpenHome = async (what, house) => {
    const who = menuBuyer(), h = atHome();
    if (!who || !h) { toast("To use what's in a house, play as a character first."); return; }
    const own = h.houses.find((o) => o.name === house);
    if (what === "safe" || what === "chest" || what === "garage" || what === "walls") {
      if (own) openHome(what, house); else toast(`That ${what} isn't ${who.name}'s to ${what === "garage" ? "use" : "open"}.`);
      return;
    }
    if (menuBusy) return;
    if (!own && !(h.here && h.here.name === house)) { toast(`${who.name} would have to be in ${house} for that.`); return; }
    const got = await atTheShop(who, "home", Object.assign({ do: "use", item: what }, own ? { house: `#${own.code}` } : {}), homeEl, (text) => toast(text));
    if (got) paintHome();
  };

  // ── Playing an instrument ──
  // The songs they know, to have them play one, and the keys, to play it by hand. It's opened by
  // clicking a piano, from the instruments in the notebook, by asking in the talk window ("let me
  // play the guitar"), or by the character's AI (SHOW_MUSIC). What's played by hand goes to the game
  // a couple of seconds at a time, so whoever else is about hears it from them (`music.js` makes the sound).
  let musicAt = 0, musicTypedAt = 0, musicOn = "", musicLow = 60, jamming = [], jamDown = new Map(), jamTimer = 0, jamTold = 0, jamSending = false;
  const musicAskedSeen = {};
  function musicAsked(id, at) {
    if (!at || musicAskedSeen[id] === at) return;
    musicAskedSeen[id] = at;
    if (Date.now() - musicTypedAt < 45000) { musicTypedAt = 0; return; }
    openMusic();
  }
  const musicOf = () => { const who = menuBuyer(); return (who && activeSheet && activeSheet.id === who.id && activeSheet.grocer && activeSheet.grocer.music) || null; };
  // What there is to play on: each instrument they're carrying, by its number, and the piano if there's one here.
  const toPlayOn = (m) => (m ? [...(m.piano ? [{ key: "piano", name: "Piano", voice: "piano" }] : []), ...m.instruments.map((i) => ({ key: `#${i.id}`, name: i.name, voice: i.voice, icon: i.icon, held: i.held }))] : []);
  const playingOn = () => { const all = toPlayOn(musicOf()); return all.find((i) => i.key === musicOn) || null; };
  function ownMusic(c) {
    const m = c && c.grocer && c.grocer.music;
    if (!m || !menuBuyer() || !m.instruments.length) return "";
    return `<div class="wb-own"><span>Instruments:</span>${m.instruments.map((i) => `<button data-music="#${Number(i.id)}">${drinkIcon(i)}Play ${escapeHtml(i.name)}</button>`).join("")}</div>`;
  }
  const JAM_KEYS = "awsedftgyhujkolp;'";
  const BLACK = [1, 3, 6, 8, 10];
  const noteName = (midi) => `${["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][midi % 12]}${Math.floor(midi / 12) - 1}`;
  function openMusic(on) {
    for (const shut of [closeBarMenu, closeGunShop, closeCars, closeGrocer, closeStorage, closePets, closeAuction, closeLand, closeHome, closeBank, closeCasino]) shut();
    const all = toPlayOn(musicOf());
    musicOn = (all.find((i) => i.key === on || on && i.voice === on) || all.find((i) => i.key === musicOn) || all.find((i) => i.held) || all[0] || { key: "" }).key;
    if (musicEl.classList.contains("open")) { paintMusic(true); return; }
    musicEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="Playing music"><button class="g-close" aria-label="Close">&times;</button>
      <div class="g-head"><b id="mu-name"></b><span id="mu-who"></span></div>
      <div class="l-chips" id="mu-with" role="group" aria-label="What to play"></div>
      <div class="g-list" tabindex="0"></div>
      <div id="mu-keys"></div>
      <div class="mu-foot"><label>Volume <input id="mu-vol" type="range" min="0" max="100" value="${Math.round(((window.__wbSound || {}).volume ?? 0.6) * 100)}"></label><button class="g-use g-sell" id="mu-stop" hidden>Stop playing</button></div>
      <div class="g-foot" role="status"></div></div>`;
    musicEl.classList.add("open");
    musicAt = Date.now();
    musicEl.querySelector(".g-close").addEventListener("click", closeMusic);
    musicEl.querySelector(".g-close").focus();
    musicEl.querySelector("#mu-vol").addEventListener("input", (e) => { if (window.__wbSound) window.__wbSound.volume = e.target.value / 100; });
    const keys = musicEl.querySelector("#mu-keys");
    keys.addEventListener("pointerdown", jamPointer);
    keys.addEventListener("pointermove", jamPointer);
    for (const ev of ["pointerup", "pointercancel"]) keys.addEventListener(ev, (e) => jamUp(`p${e.pointerId}`));
    keys.addEventListener("contextmenu", (e) => e.preventDefault());
    const who = menuBuyer();
    musicSays(!who ? "To play something, play as a character first." : all.length ? matchMedia("(pointer: coarse)").matches ? "Pick a song, or play it yourself on the keys." : "Pick a song, or play it yourself: click the keys, or use the letters on your keyboard." : "");
    paintMusic(true);
  }
  function paintMusic(anew) {
    if (!musicEl.classList.contains("open")) return;
    const m = musicOf(), all = toPlayOn(m);
    if (!all.some((i) => i.key === musicOn)) musicOn = (all.find((i) => i.held) || all[0] || { key: "" }).key;
    const it = playingOn(), out = !!(activeSheet && activeSheet.bar && activeSheet.bar.passed_out);
    const now = m && m.playing && m.playing.until * 1000 > Date.now() ? m.playing : null;
    const key = JSON.stringify([musicOn, musicLow, all, out, now && now.title, now && now.on]);
    if (!anew && musicEl.__html === key) return;
    musicEl.__html = key;
    const focus = musicEl.contains(document.activeElement) ? document.activeElement.id : "";
    musicEl.querySelector("#mu-name").textContent = (it ? it.name : "Music").toUpperCase();
    musicEl.querySelector("#mu-who").textContent = now ? `${activeSheet.name} is playing ${now.title ? now.title : `the ${now.on}`}` : it ? `${activeSheet.name} is ready to play` : "";
    musicEl.querySelector("#mu-stop").hidden = !(now && now.title);
    musicEl.querySelector("#mu-with").innerHTML = all.length > 1 ? all.map((i, n) => `<button id="mw${n}" data-with="${escapeHtml(i.key)}" aria-pressed="${i.key === musicOn}">${i.icon ? drinkIcon(i) : ""}${escapeHtml(i.name)}</button>`).join("") : "";
    const list = musicEl.querySelector(".g-list"), top = list.scrollTop;
    list.innerHTML = !it
      ? `<div class="l-note">${activeSheet && menuBuyer() ? `${escapeHtml(activeSheet.name)} has nothing to play. Gwen sells instruments at the General Store, and there's a piano in every Stone Manor and at the Community Church.` : "Nobody's being played."}</div>${menuBuyer() ? `<button class="l-go" id="mu-gwen">See what Gwen has</button>` : ""}`
      : `<h3>Have ${escapeHtml(activeSheet.name)} play</h3><div class="mu-songs">${[...m.songs, "Something made up"].map((s, i) => `<button class="g-item" id="mu-s${i}" data-song="${escapeHtml(s === "Something made up" ? "make something up" : s)}" aria-disabled="${out}" aria-pressed="${!!(now && now.title === s)}"><span class="g-what"><b>${escapeHtml(s)}</b></span></button>`).join("")}</div>`;
    list.scrollTop = top;
    paintKeys(!!it && !out);
    if (focus) (document.getElementById(focus) || musicEl.querySelector(".g-close")).focus({ preventScroll: true });
  }
  // The keys: an octave and a half where there's room, an octave on a phone.
  const jamSpan = () => (musicEl.clientWidth < 620 ? 12 : 17);
  function paintKeys(on) {
    const el = musicEl.querySelector("#mu-keys");
    if (!on) { el.innerHTML = ""; return; }
    const span = jamSpan(), white = [], black = [];
    for (let i = 0; i <= span; i++) (BLACK.includes((musicLow + i) % 12) ? black : white).push(i);
    const w = 100 / white.length;
    const word = (i) => (JAM_KEYS[i] ? `<i>${escapeHtml(JAM_KEYS[i].toUpperCase())}</i>` : "");
    const key = (i, cls, style) => `<div class="mu-k ${cls}" data-key="${i}" style="${style}">${word(i)}<b>${cls === "white" ? noteName(musicLow + i) : ""}</b></div>`;
    el.innerHTML = `<button class="g-use" id="mu-down" aria-disabled="${musicLow <= 36}" aria-label="Lower notes">&lsaquo;<small>Lower</small></button>
      <div class="mu-board" aria-label="Keys to play by hand">${white.map((i, n) => key(i, "white", `left:${n * w}%;width:${w}%`)).join("")}${black.map((i) => key(i, "black", `left:${(white.filter((x) => x < i).length - 0.32) * w}%;width:${w * 0.64}%`)).join("")}</div>
      <button class="g-use" id="mu-up" aria-disabled="${musicLow >= 72}" aria-label="Higher notes">&rsaquo;<small>Higher</small></button>`;
  }
  function musicSays(text, how) {
    const foot = musicEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  // A key goes down: `by` is whatever's holding it (a finger, or a key on the keyboard).
  function jamPress(by, i) {
    const it = playingOn();
    if (!it || i < 0 || i > 24 || !window.__wbSound) return;
    const was = jamDown.get(by);
    if (was && was.i === i) return;
    if (was) jamUp(by);
    const midi = Math.min(96, musicLow + i), at = performance.now();
    const mark = { midi, at, until: 0 };
    jamDown.set(by, { i, mark, stop: window.__wbSound.press(it.voice, midi) });
    jamming.push(mark);
    musicEl.querySelector(`[data-key="${i}"]`)?.classList.add("down");
    // (They take the thing up at the first note; after that it goes off every couple of seconds.)
    if (!jamTimer) jamTimer = setTimeout(jamSend, at - jamTold < 6000 ? 2000 : 500);
  }
  function jamUp(by) {
    const was = jamDown.get(by);
    if (!was) return;
    jamDown.delete(by);
    was.stop();
    was.mark.until = performance.now();
    if (![...jamDown.values()].some((d) => d.i === was.i)) musicEl.querySelector(`[data-key="${was.i}"]`)?.classList.remove("down");
  }
  function jamPointer(e) {
    const by = `p${e.pointerId}`;
    if (e.type === "pointerdown") { e.preventDefault(); try { e.target.releasePointerCapture(e.pointerId); } catch {} }
    else if (!jamDown.has(by) && !(e.pointerType === "mouse" && e.buttons === 1)) return;
    const k = document.elementFromPoint(e.clientX, e.clientY)?.closest?.("#mu-keys [data-key]");
    if (k) jamPress(by, Number(k.dataset.key)); else jamUp(by);
  }
  // What's been played since the last time, in the game's way of writing it: beats are a second long.
  function jamNotes(played, end) {
    const all = [];
    for (const n of played) {
      const last = all[all.length - 1];
      if (last && n.at - last.at < 45) { if (last.midi.length < 6 && !last.midi.includes(n.midi)) last.midi.push(n.midi); last.until = Math.max(last.until, n.until || end); }
      else all.push({ at: n.at, midi: [n.midi], until: n.until || end });
    }
    const beats = (ms) => Math.max(0.07, Math.round(ms / 10) / 100);
    return `t60 ${all.map((n, i) => {
      const next = i + 1 < all.length ? all[i + 1].at : Math.max(end, n.at + 120), long = Math.min(next, Math.max(n.until, n.at + 90)) - n.at, rest = next - n.at - long;
      return `${n.midi.map(noteName).join("+")}:${beats(long)}${rest > 70 && i + 1 < all.length ? ` -:${beats(rest)}` : ""}`;
    }).join(" ")}`;
  }
  async function jamSend() {
    jamTimer = 0;
    if (jamSending) { jamTimer = setTimeout(jamSend, 400); return; }
    const who = menuBuyer(), it = playingOn(), end = performance.now(), played = jamming;
    jamming = [];
    if (!who || !it || !played.length) return;
    jamSending = true;
    jamTold = end;
    try {
      const res = await fetch(`${who.at}/grocer`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify({ do: "jam", on: it.key, notes: jamNotes(played, end) }),
      });
      if (!res.ok) { musicSays((await res.text()).slice(0, 240), "no"); return; }
      const got = await res.json();
      if (activeSheet && activeSheet.id === who.id && got.grocer) { activeSheet.grocer = got.grocer; paintMusic(); }
      musicSays(got.text, "ok");
    } catch { musicSays("Can't reach the game, so nobody else can hear that.", "no"); }
    finally { jamSending = false; }
  }
  async function doMusic(body) {
    const who = menuBuyer(), bar = (activeSheet && activeSheet.bar) || {};
    if (!who || menuBusy) return;
    if (bar.passed_out) { musicSays(`${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.`, "no"); return; }
    await atTheShop(who, "grocer", body, musicEl, musicSays);
    paintMusic();
  }
  function closeMusic() {
    for (const by of [...jamDown.keys()]) jamUp(by);
    musicEl.classList.remove("open");
  }
  musicEl.addEventListener("click", (e) => {
    if (Date.now() - musicAt <= 400) return;
    if (e.target === musicEl) { closeMusic(); return; }
    const b = e.target.closest("button");
    if (!b || b.getAttribute("aria-disabled") === "true" && !b.dataset.song) return;
    if (b.dataset.with) { musicOn = b.dataset.with; paintMusic(); }
    else if (b.dataset.song) doMusic({ do: "play", on: musicOn, item: b.dataset.song });
    else if (b.id === "mu-stop") doMusic({ do: "stop" });
    else if (b.id === "mu-down" || b.id === "mu-up") { musicLow = Math.min(72, Math.max(36, musicLow + (b.id === "mu-up" ? 12 : -12))); paintMusic(); }
    else if (b.id === "mu-gwen") { closeMusic(); openGrocer(); }
  });
  // The letters play while it's open, whatever's been clicked on, and don't get to the game.
  window.addEventListener("keydown", (e) => {
    if (!musicEl.classList.contains("open")) return;
    if (e.key === "Escape") { e.stopPropagation(); closeMusic(); return; }
    if (e.ctrlKey || e.metaKey || e.altKey || /^(TEXTAREA|SELECT)$/.test(e.target.tagName) || e.target.tagName === "INPUT" && e.target.type !== "range") return;
    const i = JAM_KEYS.indexOf(e.key.toLowerCase());
    if (e.key.length !== 1 || i < 0) return;
    e.preventDefault();
    e.stopPropagation();
    if (!e.repeat) jamPress(`k${e.code}`, i);
  }, true);
  window.addEventListener("keyup", (e) => jamUp(`k${e.code}`), true);
  window.addEventListener("blur", () => { for (const by of [...jamDown.keys()]) jamUp(by); });
  window.addEventListener("resize", () => paintMusic(true));
  window.__wbOpenMusic = openMusic;

  // ── Stowaway Storage: Locker Lou's board ──
  // What a locker costs a month, to rent one; or, for somebody with a locker, what's paid and what's
  // in it, beside what they're carrying. It's opened by clicking the rents on the wall (or a locker)
  // in there, by asking in the talk window, or by the character's AI (SHOW_LOCKER).
  let storageAt = 0, storageTypedAt = 0, storageSure = 0;
  const storageAskedSeen = {};
  function storageAsked(id, at) {
    if (!at || storageAskedSeen[id] === at) return;
    storageAskedSeen[id] = at;
    if (Date.now() - storageTypedAt < 45000) { storageTypedAt = 0; return; }
    openStorage();
  }
  // What it is for everybody, for when there's no character to show it for.
  const STORAGE_TERMS = { month_days: 30, sizes: [{ name: "Small", holds: 8, rent: 15 }, { name: "Medium", holds: 20, rent: 35 }, { name: "Large", holds: 50, rent: 80 }], locker: null };
  function openStorage() {
    if (storageEl.classList.contains("open")) { paintStorage(true); return; }
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
    storageEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="Stowaway Storage"><button class="g-close" aria-label="Close the storage board">&times;</button>
      <div class="g-head"><b>STOWAWAY STORAGE</b><span id="s-purse">Lockers by the month</span></div>
      <div class="g-list" tabindex="0"></div>
      <div class="g-foot" role="status"></div></div>`;
    storageEl.classList.add("open");
    storageAt = Date.now();
    storageSure = 0;
    storageEl.querySelector(".g-close").addEventListener("click", closeStorage);
    storageEl.querySelector(".g-close").focus();
    const who = menuBuyer();
    storageSays(!who ? "To rent a locker, play as a character first." : `If ${who.name} isn't at the counter, they go there first.`);
    paintStorage(true);
  }
  function paintStorage(anew) {
    if (!storageEl.classList.contains("open")) return;
    const who = menuBuyer(), c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const st = (c && c.storage) || STORAGE_TERMS, l = st.locker, gold = Number((c && c.gold) || 0), out = !c || !!(c.bar && c.bar.passed_out);
    storageEl.querySelector("#s-purse").textContent = c ? `${c.name} has ${coins(gold)}` : "Lockers by the month";
    const list = storageEl.querySelector(".g-list"), key = JSON.stringify([gold, out, st, storageSure]);
    if (!anew && list.__html === key) return;
    list.__html = key;
    const focus = list.contains(document.activeElement) ? document.activeElement.id : "", top = list.scrollTop;
    const terms = `<div class="l-note">A month is ${fmt(st.month_days)} town days (about ${fmt(Math.round((st.month_secs || 43200) / 3600))} hours), and only counts while the town is running. The rent comes out of your coins by itself, or your savings at the bank if you're short. If neither will cover it, what's in the locker goes up at the Auction House: Abe keeps 15%, Lou takes the rent you owe, and you get the rest.</div>`;
    list.innerHTML = l ? lockerPage(st, l, gold, out) + terms : `<div class="s-sizes">${st.sizes.map((z) => `<section class="s-size"><div class="s-in"><b>${escapeHtml(z.name)}</b><div class="s-price">${ICON_COIN(16)} ${fmt(z.rent)} a month</div><small>Holds ${fmt(z.holds)} things</small>${z.note ? `<small>${escapeHtml(z.note)}</small>` : ""}</div><button class="g-use g-sell" id="s-rent-${escapeHtml(z.name)}" data-rent="${escapeHtml(z.name)}" data-short="${gold < z.rent}" aria-disabled="${out || gold < z.rent}">Rent ${escapeHtml(z.name.toLowerCase())}</button></section>`).join("")}</div>
      <div class="l-note">The first month is paid when you rent it.</div>${terms}`;
    list.scrollTop = top;
    if (focus) (document.getElementById(focus) || storageEl.querySelector(".g-close")).focus({ preventScroll: true });
  }
  function lockerPage(st, l, gold, out) {
    const row = (t, what, word, off) => `<div class="g-item" ${rarOf(t)} title="${escapeHtml(t.description || "")}">${drinkIcon(t)}<span class="g-what"><b>${escapeHtml(t.name)}${t.qty > 1 ? ` (${fmt(t.qty)})` : ""}</b><span class="rl">${escapeHtml(t.rarity_label)}${t.in_use ? " · in use" : ""}</span></span>
      <span class="g-does">${t.qty > 1 ? `<button class="g-use" id="s-${what}1-${Number(t.id)}" data-move="${what}" data-thing="${Number(t.id)}" data-qty="1" aria-disabled="${out || off}" aria-label="${word} one ${escapeHtml(t.name)}">${word} 1</button>` : ""}<button class="g-use g-sell" id="s-${what}-${Number(t.id)}" data-move="${what}" data-thing="${Number(t.id)}" aria-disabled="${out || off}" aria-label="${word} ${t.qty > 1 ? "all the" : "the"} ${escapeHtml(t.name)}">${word}${t.qty > 1 ? " all" : ""}</button></span></div>`;
    const bag = st.carrying || [], full = l.used >= l.holds, soon = Number(l.until) * 1000 - Date.now() < 3 * 1440 * 1000;
    const move = (z, i) => (z.name === l.size ? "" : `<button class="g-use" id="s-rent-${escapeHtml(z.name)}" data-rent="${escapeHtml(z.name)}" data-short="${gold < st.moves[i]}" data-small="${l.used > z.holds}" aria-disabled="${out || gold < st.moves[i] || l.used > z.holds}">Move to ${escapeHtml(z.name.toLowerCase())} (holds ${fmt(z.holds)}, ${fmt(z.rent)} a month${st.moves[i] ? `; ${coins(st.moves[i])} now` : ""})</button>`);
    return `<div class="s-mine${soon ? " soon" : ""}"><div class="s-no">${Number(l.no)}</div><div><b>${escapeHtml(l.size)} locker, ${coins(l.rent)} a month</b><div>Paid for ${escapeHtml(l.left)} more. Then the next month's rent is taken.</div></div>
      <div class="s-btns"><button class="g-use g-sell" id="s-pay" data-pay="1" data-short="${gold < l.rent}" aria-disabled="${out || gold < l.rent || l.can_pay < 1}">Pay another month (${fmt(l.rent)})</button>${st.sizes.map(move).join("")}<button class="g-use${storageSure ? " sure" : ""}" id="s-quit" data-quit="1" aria-disabled="${out || l.used > 0}">${storageSure ? "Sure? Give it up" : "Give up the locker"}</button></div></div>
      <div class="h-two"><section><h3>In the locker (${fmt(l.used)} of ${fmt(l.holds)})</h3><div class="g-grid">${l.things.map((t) => row(t, "fetch", "Take", false)).join("") || `<div class="l-note">Nothing yet.</div>`}</div></section>
      <section><h3>Carrying</h3><div class="g-grid">${bag.map((t) => row(t, "store", "Store", full && !l.things.some((x) => x.name === t.name))).join("") || `<div class="l-note">Nothing in the inventory.</div>`}</div></section></div>`;
  }
  function storageSays(text, how) {
    const foot = storageEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  function closeStorage() { storageEl.classList.remove("open"); }
  storageEl.addEventListener("click", async (e) => {
    if (Date.now() - storageAt <= 400) return;
    if (e.target === storageEl) { closeStorage(); return; }
    const b = e.target.closest("button[id^='s-']");
    const sure = storageSure;
    storageSure = 0;
    if (!b) { if (sure) paintStorage(); return; }
    const who = menuBuyer(), d = b.dataset;
    if (!who) { storageSays("To rent a locker, play as a character first.", "no"); return; }
    if (menuBusy) return;
    if (b.getAttribute("aria-disabled") === "true") {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      paintStorage();
      storageSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.`
        : d.small === "true" ? "There's too much in the locker to fit in that one. Take some out first."
        : d.quit ? "Take everything out of the locker first."
        : d.short === "true" ? `${who.name} hasn't the coins in hand for that.`
        : d.pay ? "It's paid as far ahead as Lou takes." : "The locker is full.", "no");
      return;
    }
    if (d.quit && !sure) {
      storageSure = 1;
      paintStorage();
      storageSays("Months already paid for aren't given back.");
      return;
    }
    const body = d.rent ? { do: "rent", size: d.rent } : d.pay ? { do: "pay", months: 1 } : d.quit ? { do: "give_up" } : { do: d.move, item: d.thing, quantity: d.qty ? Number(d.qty) : "all" };
    await atTheShop(who, "storage", body, storageEl, storageSays);
    paintStorage();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && storageEl.classList.contains("open")) { e.stopPropagation(); closeStorage(); }
  }, true);
  window.__wbOpenStorage = openStorage;

  // ── The Muddy Paw: Critter Kit's price board ──
  // Every animal there is, what it costs in gems, and, for whoever has some, their own pets and
  // what there is to do with them. Clicking one asks what to call it, and takes it home. It's
  // opened by clicking the board on the counter (or a pen) in there, by asking in the talk window,
  // or by the character's AI (SHOW_PETS).
  let petStock = null, petsAt = 0, petsTypedAt = 0, petSure = "", petCall = null;
  const petsAskedSeen = {};
  function petsAsked(id, at) {
    if (!at || petsAskedSeen[id] === at) return;
    petsAskedSeen[id] = at;
    if (Date.now() - petsTypedAt < 45000) { petsTypedAt = 0; return; }
    openPets();
  }
  async function getPetStock() {
    if (petStock) return;
    const res = await fetch(`${apiBase}/api/pets`);
    if (!res.ok) throw new Error("no stock");
    petStock = (await res.json()).stock || [];
  }
  async function openPets() {
    if (petsEl.classList.contains("open")) return;
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    closeCasino();
    petsEl.innerHTML = `<div class="g-board" role="dialog" aria-modal="true" aria-label="The pet shop's price board"><button class="g-close" aria-label="Close the price board">&times;</button>
      <div class="g-head"><b>THE MUDDY PAW</b><span id="p-purse">Pets, in gems</span></div>
      <div class="g-list" tabindex="0">One moment...</div>
      <div class="g-foot" role="status"></div></div>`;
    petsEl.classList.add("open");
    petsAt = Date.now();
    petSure = "";
    petCall = null;
    petsEl.querySelector(".g-close").addEventListener("click", closePets);
    petsEl.querySelector(".g-close").focus();
    const who = menuBuyer();
    petsSay(who ? `Click an animal to take it home. It goes wherever ${who.name} goes.`
      : active && !watching ? `Only the browser ${active.name} was made in can buy things for them.` : "To buy a pet, play as a character first.");
    const list = petsEl.querySelector(".g-list");
    try {
      await getPetStock();
      list.__html = "";
      paintPets();
    } catch {
      list.textContent = "Can't make out the prices just now. Try again in a moment.";
    }
  }
  function paintPets() {
    if (!petsEl.classList.contains("open") || !petStock) return;
    const who = menuBuyer(), c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const gems = Number((c && c.gems) || 0), out = !!(c && c.bar && c.bar.passed_out), pets = (c && c.pets) || {}, own = pets.owned || [];
    if (c) petsEl.querySelector("#p-purse").textContent = `${c.name} has ${gemsOf(gems)}${own.length ? ` · ${own.length} pet${own.length === 1 ? "" : "s"}` : ""}`;
    if (petCall && petCall.pet && !own.some((o) => o.name === petCall.pet)) petCall = null;
    const list = petsEl.querySelector(".g-list"), key = JSON.stringify([!!c, gems, out, pets, petSure, petCall && [petCall.pet, petCall.breed]]);
    if (list.__html === key) return;
    list.__html = key;
    const was = list.contains(document.activeElement) ? document.activeElement.id : "", top = list.scrollTop;
    const pic = (breed) => drinkIcon(petStock.find((b) => b.name === breed) || {});
    // The box for what to call one: just bought, or by another name.
    const call = (breed, title, sub, word, cost) => `<div class="g-item p-call">${pic(breed)}<span class="g-what"><b>${title}</b><span>${sub}</span></span>
      <form id="p-form"><input id="p-name" maxlength="16" autocomplete="off" placeholder="What's it called?" aria-label="What to call it" value="${escapeHtml(petCall.name || "")}">
      <button class="g-use g-sell" id="p-ok" type="submit" aria-disabled="${out || cost > gems}">${word}</button><button class="g-use" id="p-no" type="button" data-pet="no">Never mind</button></form></div>`;
    const mine = (o, i) => {
      const name = escapeHtml(o.name), dis = `aria-disabled="${out}"`;
      if (petCall && petCall.pet === o.name) return call(o.breed, name, escapeHtml(o.breed), "Rename", 0);
      return `<div class="g-item got">${pic(o.breed)}<span class="g-what"><b>${name}</b><span>${escapeHtml(o.breed)}</span><span>${o.out ? `out ${escapeHtml(o.at)}` : `at ${escapeHtml(o.at)}`}</span></span>
        <span class="p-does"><button class="g-use${o.out ? " on" : ""}" id="p-go-${i}" data-pet="${o.out ? "send_back" : "bring"}" data-item="${name}" ${dis}>${o.out ? "Send back" : "Bring along"}</button>${o.out ? `<button class="g-use" id="p-fuss-${i}" data-pet="fuss" data-item="${name}" ${dis}>Make a fuss</button>` : ""}<button class="g-use" id="p-call-${i}" data-pet="call" data-item="${name}" ${dis}>Rename</button><button class="g-use g-sell${petSure === o.name ? " sure" : ""}" id="p-back-${i}" data-pet="rehome" data-item="${name}" data-for="${Number(o.gives)}" ${dis}>${petSure === o.name ? "Sure?" : `Give back${o.gives ? ` ${ICON_GEM(13)}${fmt(o.gives)}` : ""}`}</button></span></div>`;
    };
    const card = (b, i) => {
      const name = escapeHtml(b.name), price = `<span class="g-price">${ICON_GEM(16)}${fmt(b.price)}</span>`;
      if (petCall && petCall.breed === b.name) return call(b.name, `${name}, ${gemsOf(b.price)}`, "Leave it empty and Kit has a name ready.", "Take it home", b.price);
      const what = `${drinkIcon(b)}<span class="g-what"><b>${name}</b><span>${escapeHtml(b.note)}</span></span>${price}`;
      if (!c) return `<div class="g-item">${what}</div>`;
      return `<button class="g-item" id="p-buy-${i}" data-pet="pick" data-item="${name}" data-short="${b.price > gems}" aria-disabled="${out || b.price > gems}" aria-label="${name}, ${gemsOf(b.price)}. ${escapeHtml(b.note)}">${what}</button>`;
    };
    list.innerHTML = (own.length ? `<h3>${escapeHtml(c.name)}'s pets</h3><div class="g-grid p-mine">${own.map(mine).join("")}</div>` : "")
      + [...new Set(petStock.map((b) => b.kind))].map((k) => `<h3>${escapeHtml(k)}</h3><div class="g-grid">${petStock.map((b, i) => (b.kind === k ? card(b, i) : "")).join("")}</div>`).join("")
      + `<div class="l-note">One pet at a time goes about with its owner. The others wait at a house of theirs, or in the yard here if they haven't one. Kit gives back half of what one cost.</div>`;
    list.scrollTop = top;
    if (petCall && petCall.fresh) {
      petCall.fresh = false;
      const box = document.getElementById("p-name");
      box.focus();
      box.select();
    } else if (was) {
      const el = document.getElementById(was) || petsEl.querySelector(".g-close");
      el.focus({ preventScroll: true });
      if (el.id === "p-name") el.setSelectionRange(el.value.length, el.value.length);
    }
  }
  function petsSay(text, how) {
    const foot = petsEl.querySelector(".g-foot");
    if (foot) { foot.className = `g-foot ${how || ""}`; foot.textContent = text; }
  }
  // Their pets, in the notebook: each a button to bring it along, or make a fuss of it if it's there.
  function ownPets(c) {
    const has = (c && c.pets && c.pets.owned) || [];
    if (!has.length || !menuBuyer()) return "";
    const dis = !!(c.bar && c.bar.passed_out);
    return `<div class="wb-own"><span>Pets:</span>${has.map((o) => `<button data-pet="${o.out ? "fuss" : "bring"}" data-item="${escapeHtml(o.name)}" aria-disabled="${dis}">${o.out ? "Make a fuss of" : "Bring"} ${escapeHtml(o.name)}${o.out ? "" : ` (at ${escapeHtml(o.at)})`}</button>`).join("")}</div>`;
  }
  async function doPet(b, says) {
    const who = menuBuyer(), { pet: what, item } = b.dataset;
    if (!who || menuBusy) return;
    if (b.getAttribute("aria-disabled") === "true") {
      const bar = (activeSheet && activeSheet.id === who.id && activeSheet.bar) || {};
      says(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.` : `${who.name} doesn't have enough gems for that.`, "no");
      return;
    }
    if (what === "pick" || what === "call") {
      petCall = what === "pick" ? { breed: item, name: "", fresh: true } : { pet: item, name: item, fresh: true };
      paintPets();
      petsSay(what === "pick" ? "What's it going to be called?" : `What should ${item} be called?`);
      return;
    }
    if (what === "no") { petCall = null; paintPets(); petsSay(""); return; }
    // (As at the other shops, that takes a second click.)
    if (what === "rehome" && petSure !== item) {
      petSure = item;
      paintPets();
      says(`Kit finds ${item} another home${Number(b.dataset.for) ? `, and gives ${gemsOf(b.dataset.for)} back` : ""}. Click again if you're sure.`);
      return;
    }
    petSure = "";
    await atTheShop(who, "pets", { do: what, item }, petsEl, says);
    paintPets();
  }
  function closePets() { petsEl.classList.remove("open"); }
  petsEl.addEventListener("click", (e) => {
    if (Date.now() - petsAt <= 400) return;
    if (e.target === petsEl) { closePets(); return; }
    const b = e.target.closest("[data-pet]");
    if (petSure && !(b && b.dataset.pet === "rehome" && b.dataset.item === petSure)) petSure = "";
    if (b) doPet(b, petsSay); else paintPets();
  });
  petsEl.addEventListener("input", (e) => { if (e.target.id === "p-name" && petCall) petCall.name = e.target.value; });
  petsEl.addEventListener("submit", async (e) => {
    e.preventDefault();
    const who = menuBuyer(), at = petCall;
    if (!who || !at || menuBusy) return;
    if (document.getElementById("p-ok").getAttribute("aria-disabled") === "true") { petsSay(`${who.name} doesn't have enough gems for that.`, "no"); return; }
    const called = (at.name || "").trim();
    if (at.pet && (!called || called === at.pet)) { petCall = null; paintPets(); return; }
    const got = await atTheShop(who, "pets", at.pet ? { do: "rename", item: at.pet, called } : { do: "buy", item: at.breed, called }, petsEl, petsSay);
    if (got) { petCall = null; petsEl.querySelector(".g-list").scrollTop = 0; }
    paintPets();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && petsEl.classList.contains("open")) { e.stopPropagation(); closePets(); }
  }, true);
  window.__wbOpenPets = openPets;

  // ── The bank: Banker Bill's board ──
  // It opens the way the others do: clicked on the counter (or the vault), asked for in the talk
  // window, or put up by the character's AI (SHOW_BANK). Savings on one side and a loan on the
  // other, each with a box for how many coins, and the passbook underneath.
  let bankAt = 0, bankTypedAt = 0;
  const bankAskedSeen = {};
  function bankAsked(id, at) {
    if (!at || bankAskedSeen[id] === at) return;
    bankAskedSeen[id] = at;
    if (Date.now() - bankTypedAt < 45000) { bankTypedAt = 0; return; }
    openBank();
  }
  // "12 coins", "1 coin", "12.35 coins".
  function money(n) {
    const v = Number(n || 0);
    return `${v % 1 ? v.toFixed(2) : fmt(v)} coin${v === 1 ? "" : "s"}`;
  }
  // What it offers everybody, for when there's no character to show it for.
  const BANK_TERMS = { open: false, savings: 0, savings_pct: 3, earns_up_to: 500, owed: 0, to_clear: 0, limit: 50, most_lent: 250, loan_pct: 5, loan_days: 7, day_minutes: 24, book: [] };
  function openBank() {
    if (bankEl.classList.contains("open")) return;
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeCasino();
    const who = menuBuyer();
    const box = (id, label) => (who ? `<input id="${id}" type="number" inputmode="numeric" min="1" step="1" placeholder="How many coins?" aria-label="${label}">` : "");
    bankEl.innerHTML = `<div class="b-board" role="dialog" aria-modal="true" aria-label="Pioneer Bank"><button class="b-close" aria-label="Close the bank's board">&times;</button>
      <div class="b-head"><b>PIONEER BANK</b><span id="b-purse">Savings and loans</span></div>
      <div class="b-body">
        <div class="b-two">
          <section class="b-card"><h3>Savings</h3><div class="b-sum" id="b-saved"></div><p class="b-why" id="b-saved-why"></p>${box("b-in", "Coins to put in or take out")}<div class="b-btns" id="b-in-btns"></div></section>
          <section class="b-card"><h3>Loan</h3><div class="b-sum" id="b-owed"></div><p class="b-why" id="b-owed-why"></p>${box("b-loan", "Coins to borrow or pay back")}<div class="b-btns" id="b-loan-btns"></div></section>
        </div>
        <section class="b-book" id="b-book" hidden></section>
      </div>
      <div class="b-foot" role="status"></div></div>`;
    bankEl.classList.add("open");
    bankAt = Date.now();
    bankEl.querySelector(".b-close").addEventListener("click", closeBank);
    bankEl.querySelector(".b-close").focus();
    bankSays(who ? "Say how many coins, then what to do with them. Banker Bill sees to the rest."
      : active && !watching ? `Only the browser ${active.name} was made in can bank for them.` : "To open an account, play as a character first.");
    bankEl.querySelector("#b-in")?.addEventListener("keydown", (e) => { if (e.key === "Enter") doBank(bankEl.querySelector('[data-bank="deposit"]')); });
    bankEl.querySelector("#b-loan")?.addEventListener("keydown", (e) => { if (e.key === "Enter") doBank(bankEl.querySelector('#b-loan-btns button')); });
    paintBank();
  }
  function paintBank() {
    if (!bankEl.classList.contains("open")) return;
    const who = menuBuyer();
    const c = who && activeSheet && activeSheet.id === who.id ? activeSheet : null;
    const b = (c && c.bank) || BANK_TERMS;
    const gold = Number((c && c.gold) || 0);
    const out = !!(c && c.bar && c.bar.passed_out);
    const put = (id, html) => { const el = bankEl.querySelector(id); if (el.__html !== html) el.innerHTML = el.__html = html; return el; };
    const sum = (n) => { const v = Number(n || 0); return `${v % 1 ? v.toFixed(2) : fmt(v)} <small>coin${v === 1 ? "" : "s"}</small>`; };
    if (c) put("#b-purse", `${escapeHtml(c.name)} has ${money(gold)} in hand`);
    put("#b-saved", b.open ? sum(b.savings) : "No account yet");
    put("#b-saved-why", `Earns ${b.savings_pct}% a town day (${b.day_minutes} minutes) on up to ${fmt(b.earns_up_to)} coins.${b.open ? "" : " Opening one is free."}`);
    put("#b-owed", b.owed ? `${sum(b.owed)} <small>owed</small>` : `Up to ${fmt(b.limit)} <small>coins</small>`);
    put("#b-owed-why", b.overdue
      ? "Overdue! Bill takes it out of anything put in savings, and will lend less next time."
      : b.owed
        ? `Due ${escapeHtml(b.due)}. ${b.loan_pct}% of the loan is added each town day until it's paid.`
        : `${b.loan_pct}% is added each town day, and it's due in ${b.loan_days}. Pay on time and the limit goes up, to ${fmt(b.most_lent)}.`)
      .classList.toggle("late", !!b.overdue);
    if (!c) return;
    const btn = (what, label, off, cls = "", amount = "") => `<button data-bank="${what}" ${amount ? `data-amount="${amount}"` : ""} class="${cls}" aria-disabled="${!!(out || off)}">${label}</button>`;
    // (Painted again without losing the place of whoever's going through them by keyboard.)
    const at = bankEl.contains(document.activeElement) ? document.activeElement.textContent : "";
    put("#b-in-btns", btn("deposit", "Put in", gold < 1) + btn("withdraw", "Take out", b.savings < 1)
      + (b.open ? btn("deposit", "Put in all", gold < 1, "alt", "all") + btn("withdraw", "Take out all", b.savings < 1, "alt", "all") : btn("open", "Just open an account", false, "alt wide")));
    put("#b-loan-btns", b.owed
      ? btn("repay", "Pay back", gold < 1) + btn("repay", gold >= b.to_clear ? `Pay it all (${fmt(b.to_clear)})` : "Pay what I can", gold < 1, "alt", "all")
      : btn("borrow", "Borrow", false, "wide"));
    if (at && document.activeElement === document.body) ([...bankEl.querySelectorAll("button")].find((x) => x.textContent === at) || bankEl.querySelector(".b-close")).focus({ preventScroll: true });
    const rows = (b.book || []).slice(0, 8);
    put("#b-book", `<h3>Passbook</h3><table>${rows.map((e) => `<tr><td>${escapeHtml(e.what)}</td><td>${e.change ? `${e.change > 0 ? "+" : "\u2212"}${money(Math.abs(e.change))}` : ""}</td></tr>`).join("")}</table>`).hidden = !rows.length;
  }
  function bankSays(text, how) {
    const foot = bankEl.querySelector(".b-foot");
    if (foot) { foot.className = `b-foot ${how || ""}`; foot.textContent = text; }
  }
  async function doBank(btn) {
    const who = menuBuyer();
    if (!who || !btn || menuBusy) return;
    const c = (activeSheet && activeSheet.id === who.id && activeSheet) || {};
    const bar = c.bar || {}, what = btn.dataset.bank;
    if (btn.getAttribute("aria-disabled") === "true") {
      bankSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.`
        : what === "withdraw" ? `${who.name} has no coins in the bank to take out.` : `${who.name} has no coins in hand.`, "no");
      return;
    }
    const box = bankEl.querySelector(what === "borrow" || what === "repay" ? "#b-loan" : "#b-in");
    let amount = btn.dataset.amount || null;
    if (!amount && what !== "open") {
      amount = Number(box.value);
      if (!Number.isInteger(amount) || amount < 1) { bankSays("Type how many coins first, as a whole number.", "no"); box.focus(); return; }
    }
    const board = bankEl.querySelector(".b-board");
    menuBusy = true;
    board.classList.add("busy");
    try {
      const res = await fetch(`${who.at}/bank`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify({ do: what, amount }),
      });
      if (!res.ok) { bankSays((await res.text()).slice(0, 200) || "That didn't work just now.", "no"); return; }
      const got = await res.json();
      box.value = "";
      barChanged(who, got);
      paintBank();
      if (notebook.classList.contains("open")) renderNotebook();
      bankSays(got.text, "ok");
    } catch {
      bankSays("Can't reach the game. Try again in a moment.", "no");
    } finally {
      menuBusy = false;
      board.classList.remove("busy");
    }
  }
  function closeBank() { bankEl.classList.remove("open"); }
  bankEl.addEventListener("click", (e) => {
    if (Date.now() - bankAt <= 400) return;
    if (e.target === bankEl) { closeBank(); return; }
    const b = e.target.closest("[data-bank]");
    if (b) doBank(b);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && bankEl.classList.contains("open")) { e.stopPropagation(); closeBank(); }
  }, true);
  window.__wbOpenBank = openBank;

  // ── Lucky Bend's casinos: the games ──
  // It opens the way the others do: clicked on a machine, a table or the cage, asked for in the talk
  // window, or put up by the character's AI (SHOW_CASINO). One game at a time, picked along the top;
  // coins or gems go on it, and what comes up is dealt by the game itself, never by this page. A bet
  // made from town takes the character to Lucky Bend first, and the page goes along.
  let casinoGames = null, casinoAt = 0, casinoTypedAt = 0, casinoTab = "slots", casinoBusy = false, casinoGems = false;
  const casinoOn = { roulette: "red", craps: "pass", wheel: "1" };
  const casinoAskedSeen = {};
  function casinoAsked(id, at) {
    if (!at || casinoAskedSeen[id] === at) return;
    casinoAskedSeen[id] = at;
    if (Date.now() - casinoTypedAt < 45000) { casinoTypedAt = 0; return; }
    openCasino();
  }
  const REEL_ART = {
    bear: [["..bb....bb..", ".bttb..bttb.", ".btbbbbbbtb.", "..bbbbbbbb..", ".bbbbbbbbbb.", ".bbkbbbbkbb.", ".bbbbttbbbb.", ".bbbtkktbbb.", ".bbbttttbbb.", "..bbbttbbb..", "...bbbbbb...", "............"], { b: "#d9971e", t: "#f7d689", k: "#3a2208" }],
    seven: [["............", ".rrrrrrrrrr.", ".rwwwwwwwrr.", ".rrrrrrrrrr.", ".rr....rrr..", "......rrr...", ".....rrr....", "....rrr.....", "....rrr.....", "...rrr......", "...rrr......", "............"], { r: "#d42c2c", w: "#ff8d7a" }],
    bell: [["............", ".....yy.....", "....yyyy....", "...ywyyyy...", "...ywyyyy...", "...ywyyyy...", "...ywyyyy...", "..yywyyyyy..", ".yyyyyyyyyy.", ".oooooooooo.", ".....oo.....", "............"], { y: "#f2c12e", w: "#fff0a8", o: "#a8720c" }],
    clover: [["............", "...gg..gg...", "..gggggggg..", "..ggggggggg.", "...ggllgg...", ".ggggllgggg.", ".gggggggggg.", ".ggg.gg.ggg.", "..g..dd..g..", ".....dd.....", "......dd....", "............"], { g: "#35a24a", l: "#7edb82", d: "#1f6b30" }],
    plum: [["......g.....", ".....gg.....", "...ppgpp....", "..pppppppp..", ".pplpppppp..", ".plppppppp..", ".plpppppppp.", ".pppppppppp.", "..pppppppp..", "..pppppppp..", "....pppp....", "............"], { p: "#7a3fb0", l: "#c79bf0", g: "#3f8f45" }],
    cherry: [["......ggg...", ".....g.gg...", "....g..g....", "...g...g....", "..g....g....", ".rrr..rrr...", "rrwrrrrwrr..", "rwrrrrwrrr..", "rrrrrrrrrr..", ".rrr..rrr...", "............", "............"], { r: "#c8202f", w: "#ff9d9d", g: "#3b8a3f" }],
    blank: [["............", "............", "............", "............", "............", "..kkkkkkkk..", "..kkkkkkkk..", "............", "............", "............", "............", "............"], { k: "#b9ab8c" }],
  };
  const reelIcon = (name, s) => pix(REEL_ART[name][0], REEL_ART[name][1], s);
  const suits = ["\u2660", "\u2665", "\u2666", "\u2663"], ranks = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"];
  const cardHtml = (c) => (c === null ? `<span class="c-card back" role="img" aria-label="Face down"></span>`
    : `<span class="c-card ${c / 13 >= 1 && c / 13 < 3 ? "red" : ""}"><b>${ranks[c % 13]}</b><i>${suits[Math.floor(c / 13)]}</i></span>`);
  const cardsHtml = (label, cards) => `<div class="c-hand"><span>${label}</span><div>${cards.map(cardHtml).join("")}</div></div>`;
  function cardTotal(cards) {
    let sum = 0, ace = false;
    for (const c of cards) { const r = c % 13; if (r === 12) { ace = true; sum += 1; } else sum += Math.min(10, r + 2); }
    return ace && sum + 10 <= 21 ? sum + 10 : sum;
  }
  const REDS = [1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36];
  const pocketName = (n) => (n === 37 ? "00" : String(n));
  const pocketColor = (n) => (n === 0 || n === 37 ? "green" : REDS.includes(n) ? "red" : "black");
  const dieHtml = (n) => `<span class="c-die d${n}" role="img" aria-label="${n}">${"<i></i>".repeat(n)}</span>`;
  // The prize wheel's 54 places, its seven sorts spread round it.
  const WHEEL_COLORS = ["#e9d9ae", "#3f7fb5", "#3a9a57", "#8a4bb0", "#c2571f", "#f0b429", "#c8202f"];
  function wheelPlaces() {
    const w = casinoGames.wheel, all = w.reduce((n, x) => n + x.places, 0), owed = w.map(() => 0), out = [];
    for (let i = 0; i < all; i++) {
      w.forEach((x, k) => { owed[k] += x.places; });
      const k = owed.indexOf(Math.max(...owed));
      owed[k] -= all;
      out.push(k);
    }
    return out;
  }
  const cash = (n, gems) => `${fmt(n)} ${gems ? "gem" : "coin"}${Number(n) === 1 ? "" : "s"}`;
  const calm = () => window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  async function openCasino(game) {
    if (casinoEl.classList.contains("open")) { if (game && !casinoBusy) pickCasino(game); return; }
    closeBarMenu();
    closeGunShop();
    closeCars();
    closeGrocer();
    closeStorage();
    closePets();
    closeMusic();
    closeAuction();
    closeLand();
    closeHome();
    closeBank();
    const who = menuBuyer();
    casinoEl.innerHTML = `<div class="c-board" role="dialog" aria-modal="true" aria-label="The casinos at Lucky Bend"><button class="c-close" aria-label="Close the games">&times;</button>
      <div class="c-head"><b>LUCKY BEND CASINOS</b><span id="c-purse">Coins and gems</span></div>
      <div class="c-tabs" id="c-tabs"></div>
      <div class="c-body" id="c-body">One moment...</div>
      <div class="c-foot" role="status"></div></div>`;
    casinoEl.classList.add("open");
    casinoAt = Date.now();
    casinoEl.querySelector(".c-close").addEventListener("click", closeCasino);
    casinoEl.querySelector(".c-close").focus();
    casinoSays(who ? "Pick a game, and how much to put on it."
      : active && !watching ? `Only the browser ${active.name} was made in can bet for them.` : "To play, play as a character first.");
    try {
      if (!casinoGames) {
        const res = await fetch(`${apiBase}/api/casino`);
        if (!res.ok) throw new Error("no games");
        casinoGames = await res.json();
      }
      const hand = casinoSheet() && (casinoSheet().casino || {}).hand;
      pickCasino(game === "" ? "cage" : game || (hand ? hand.game : casinoTab));
    } catch {
      casinoEl.querySelector("#c-body").textContent = "Can't see the tables just now. Try again in a moment.";
    }
  }
  const casinoSheet = () => { const who = menuBuyer(); return who && activeSheet && activeSheet.id === who.id ? activeSheet : null; };
  function pickCasino(tab) {
    if (!casinoGames) return;
    casinoTab = tab === "cage" || casinoGames.games.some((g) => g.key === tab) ? tab : "slots";
    const who = menuBuyer();
    casinoEl.querySelector("#c-tabs").innerHTML = [...casinoGames.games.map((g) => [g.key, g.name]), ["cage", "Cashier"]]
      .map(([k, n]) => `<button data-tab="${k}" aria-pressed="${k === casinoTab}">${escapeHtml(n)}</button>`).join("");
    const stake = casinoTab === "cage"
      ? `<div class="c-stake"><label for="c-amount">Gems</label><input id="c-amount" type="number" inputmode="numeric" min="1" step="1" value="1"><div class="c-go" id="c-go"></div></div>`
      : `<div class="c-stake"><label for="c-amount">Bet</label><input id="c-amount" type="number" inputmode="numeric" min="1" step="1" value="1">
          <div class="c-money" role="group" aria-label="What to bet with"><button data-money="coins">${ICON_COIN(18)} Coins</button><button data-money="gems">${ICON_GEM(18)} Gems</button></div>
          <div class="c-chips" id="c-chips"></div><div class="c-go" id="c-go"></div></div>`;
    casinoEl.querySelector("#c-body").innerHTML = `<div class="c-stage" id="c-stage"></div><div id="c-picks"></div>${who ? stake : ""}<div class="c-odds" id="c-odds"></div>`;
    casinoEl.querySelector("#c-amount")?.addEventListener("input", paintCasino);
    casinoEl.querySelector("#c-amount")?.addEventListener("keydown", (e) => { if (e.key === "Enter") doCasino(casinoEl.querySelector("#c-go [data-play]")); });
    paintCasino();
    casinoEl.querySelector("#c-body").scrollTop = 0;
    if (casinoEl.querySelector("#c-tabs [aria-pressed=true]").scrollIntoView) casinoEl.querySelector("#c-tabs [aria-pressed=true]").scrollIntoView({ block: "nearest", inline: "center" });
  }

  // What's come up at this game: the hand being played, or the last thing that came of it.
  function casinoStage(tab, c) {
    const k = (c && c.casino) || {};
    const hand = k.hand && k.hand.game === tab ? k.hand : null, last = !hand && k.last && k.last.game === tab ? k.last : null;
    const came = last ? `<div class="c-came ${last.back > last.bet ? "up" : ""}">${last.back > last.bet ? `+${cash(last.back - last.bet, last.gems)}` : last.back === last.bet ? "Even" : `\u2212${cash(last.bet - last.back, last.gems)}`}</div>` : "";
    if (tab === "slots") {
      const reels = last ? last.shown : [0, 0, 0];
      return `<div class="c-reels">${reels.map((r) => `<span class="c-reel" role="img" aria-label="${casinoGames.reel[r].name}">${reelIcon(casinoGames.reel[r].name, 60)}</span>`).join("")}</div>${came}`;
    }
    if (tab === "roulette") {
      const n = last ? last.shown[0] : null;
      return `<div class="c-pocket ${n === null ? "" : pocketColor(n)}">${n === null ? "?" : pocketName(n)}</div>${came}`;
    }
    if (tab === "craps") {
      const d = last ? last.shown : [3, 4], throws = [];
      for (let i = 0; i + 1 < d.length; i += 2) throws.push([d[i], d[i + 1]]);
      const shown = throws.length > 6 ? [throws[0], null, ...throws.slice(-4)] : throws;
      return `<div class="c-throws">${shown.map((t) => (t ? `<span>${dieHtml(t[0])}${dieHtml(t[1])}${last ? `<em>${t[0] + t[1]}</em>` : ""}</span>` : `<span class="more">...</span>`)).join("")}</div>${came}`;
    }
    if (tab === "wheel") {
      const places = wheelPlaces(), n = places.length, deg = 360 / n;
      const spot = last ? places.indexOf(last.shown[0]) : 0;
      const cone = places.map((w, i) => `${WHEEL_COLORS[w]} ${i * deg}deg ${(i + 1) * deg}deg`).join(",");
      const at = last ? casinoGames.wheel[last.shown[0]].name : "";
      return `<div class="c-wheel"><div class="disc" style="background:conic-gradient(${cone});transform:rotate(${-(spot + 0.5) * deg}deg)"></div><b>${at ? escapeHtml(at === "bear" || at === "star" ? at.toUpperCase() : at) : ""}</b></div>${came}`;
    }
    if (tab === "blackjack") {
      const h = hand || last;
      if (!h) return `<div class="c-felt">Get closer to 21 than the dealer without going over. The dealer draws on 16, and on a 17 with an ace counted as eleven. A blackjack pays 6 to 5.</div>`;
      const yours = hand ? h.yours : h.shown, theirs = hand ? [...h.dealers, null] : h.dealers;
      return `<div class="c-felt">${cardsHtml(`Dealer (${hand ? `shows ${cardTotal(h.dealers)}` : cardTotal(h.dealers)})`, theirs)}${cardsHtml(`${escapeHtml(c.name)} (${cardTotal(yours)})`, yours)}</div>${came}`;
    }
    if (tab === "poker") {
      const h = hand || last;
      if (!h) return `<div class="c-felt">Three cards each. See yours, then play them for as much again, or fold. The dealer needs a queen or better. A straight, three of a kind or a straight flush pays extra.</div>`;
      const yours = hand ? h.yours : h.shown, theirs = hand || !h.dealers.length ? [null, null, null] : h.dealers;
      return `<div class="c-felt">${cardsHtml("Dealer", theirs)}${cardsHtml(escapeHtml(c.name), yours)}</div>${came}`;
    }
    return `<div class="c-felt">The cashier at the Golden Bear gives ${cash(casinoGames.gem_fetches)} for each gem. Gems can't be bought.</div>`;
  }
  const BET_WORDS = {
    red: "Red", black: "Black", odd: "Odd", even: "Even", low: "1 to 18", high: "19 to 36", "first dozen": "1 to 12", "second dozen": "13 to 24", "third dozen": "25 to 36",
    pass: "Pass line", "don't pass": "Don't pass", field: "Field", "any seven": "Any seven", bear: "Bear", star: "Star",
  };
  const PAYS = { pass: "Pays 1 to 1", "don't pass": "Pays 1 to 1", field: "Pays 1 to 1, or 2 to 1 on a 2 or 12", "any seven": "Pays 4 to 1" };
  function casinoPicks(tab) {
    const on = casinoOn[tab];
    const b = (v, label, cls = "", sub = "") => `<button data-on="${escapeHtml(v)}" class="${cls}" aria-pressed="${v === on}">${escapeHtml(label)}${sub ? `<small>${sub}</small>` : ""}</button>`;
    if (tab === "roulette") {
      const nums = Array.from({ length: 36 }, (_, i) => b(String(i + 1), String(i + 1), pocketColor(i + 1))).join("");
      return `<div class="c-sides">${["red", "black", "odd", "even", "low", "high"].map((v) => b(v, BET_WORDS[v], v === "red" || v === "black" ? v : "")).join("")}</div>
        <div class="c-sides three">${["first dozen", "second dozen", "third dozen"].map((v) => b(v, BET_WORDS[v])).join("")}</div>
        <div class="c-nums"><div class="z">${b("0", "0", "green")}${b("00", "00", "green")}</div><div class="n">${nums}</div></div>`;
    }
    if (tab === "craps") return `<div class="c-sides two">${casinoGames.craps.map((v) => b(v, BET_WORDS[v], "", PAYS[v])).join("")}</div>`;
    if (tab === "wheel") return `<div class="c-sides wheel">${casinoGames.wheel.map((w, i) => `<button data-on="${escapeHtml(w.name)}" aria-pressed="${w.name === on}"><i style="background:${WHEEL_COLORS[i]}"></i>${escapeHtml(BET_WORDS[w.name] || w.name)}<small>pays ${w.pays} to 1</small></button>`).join("")}</div>`;
    return "";
  }
  function casinoOdds(tab) {
    if (tab === "cage") return "Gems can go on any game, the same as coins.";
    const g = casinoGames.games.find((x) => x.key === tab);
    const best = tab === "craps" || tab === "wheel" ? " on the best bet there is" : tab === "blackjack" || tab === "poker" ? " from somebody who never plays a hand wrong" : "";
    const pays = tab === "slots"
      ? `<div class="c-pays">${casinoGames.reel.filter((r) => r.pays).sort((a, z) => z.pays - a.pays).map((r) => `<span>${reelIcon(r.name, 20)} x3 pays ${fmt(r.pays)}</span>`).join("")}<span>${reelIcon("cherry", 20)} first pays ${casinoGames.cherries[0]}, first two ${casinoGames.cherries[1]}</span></div>`
      : tab === "roulette" ? `<div>Halves pay 1 to 1, dozens 2 to 1, a number 35 to 1. On 0 and 00 the halves and dozens all lose.</div>`
      : tab === "craps" ? `<div>Pass wins on a first throw of 7 or 11, loses on 2, 3 or 12, and on anything else wins if that's thrown again before a 7. Don't pass is the other way round, but a 12 only gives the bet back.</div>` : "";
    return `${pays}<div class="edge">At the ${escapeHtml(g.house)}. The house keeps ${g.edge}% of what's bet${best}, over time.</div>`;
  }
  function paintCasino() {
    if (!casinoEl.classList.contains("open") || !casinoGames || casinoBusy) return;
    const c = casinoSheet(), tab = casinoTab, k = (c && c.casino) || {};
    const put = (id, html) => { const el = casinoEl.querySelector(id); if (el && el.__html !== html) { const at = el.contains(document.activeElement) ? document.activeElement.getAttribute("data-k") || document.activeElement.textContent : null; el.innerHTML = el.__html = html; if (at) [...el.querySelectorAll("button")].find((b) => (b.getAttribute("data-k") || b.textContent) === at)?.focus({ preventScroll: true }); } return el; };
    const gold = Number((c && c.gold) || 0), gems = Number((c && c.gems) || 0), out = !!(c && c.bar && c.bar.passed_out);
    if (c) put("#c-purse", `${escapeHtml(c.name)} has ${cash(gold)} and ${cash(gems, true)}`);
    put("#c-stage", casinoStage(tab, c));
    put("#c-picks", casinoPicks(tab));
    const up = k.up || {}, tally = [["coins", false], ["gems", true]].filter(([w]) => up[w]).map(([w, g]) => `${up[w] > 0 ? "up" : "down"} ${cash(Math.abs(up[w]), g)}`).join(" and ");
    put("#c-odds", casinoOdds(tab) + (k.rounds ? `<div class="tally">${fmt(k.rounds)} round${k.rounds === 1 ? "" : "s"} played so far${tally ? `, ${tally}` : ", and even"}.</div>` : "")
      + (c && c.at && c.at.away ? `<button class="c-home" data-k="home" data-do="home">Send ${escapeHtml(c.name)} back to town</button>` : ""));
    const box = casinoEl.querySelector("#c-amount");
    if (!c || !box) return;
    const n = Number(box.value) || 0, word = (x) => cash(x, casinoGems);
    const btn = (key, attrs, label, off, cls = "") => `<button data-k="${key}" ${attrs} class="${cls}" aria-disabled="${!!(out || off)}">${label}</button>`;
    if (tab === "cage") {
      put("#c-go", btn("sell", `data-play data-do="sell_gems"`, n > 0 ? `Sell for ${cash(n * casinoGames.gem_fetches)}` : "Sell", n > gems, "main"));
      return;
    }
    const hand = k.hand && k.hand.game === tab ? k.hand : null, has = casinoGems ? gems : gold;
    casinoEl.querySelectorAll("[data-money]").forEach((b) => b.setAttribute("aria-pressed", String((b.dataset.money === "gems") === casinoGems)));
    casinoEl.querySelector(".c-stake").classList.toggle("dealt", !!hand);
    // As many as they like: the chips go up with what they have.
    const chips = [1, 5, 25, 100, 1000, 10000, 100000, 1000000].filter((x) => x <= Math.max(100, has)).slice(-4);
    const chipWord = (x) => (x >= 1000000 ? `${x / 1000000}M` : x >= 1000 ? `${x / 1000}K` : x);
    put("#c-chips", chips.map((x) => `<button data-chip="${x}" aria-label="${fmt(x)}">${chipWord(x)}</button>`).join("") + (has > 0 ? `<button data-chip="${has}" aria-label="All ${fmt(has)}">All</button>` : ""));
    if (hand) {
      const mine = hand.gems ? gems : gold, more = cash(hand.bet, hand.gems);
      put("#c-go", tab === "poker"
        ? btn("play", `data-play data-do="play"`, `Play for ${more} more`, mine < hand.bet, "main") + btn("fold", `data-do="fold"`, "Fold")
        : btn("hit", `data-play data-do="hit"`, "Hit", false, "main") + btn("stand", `data-do="stand"`, "Stand", false, "main") + (hand.yours.length === 2 ? btn("double", `data-do="double"`, `Double (${more} more)`, mine < hand.bet) : ""));
      return;
    }
    const verb = { slots: "Pull the lever", roulette: "Spin", blackjack: "Deal", craps: "Roll", wheel: "Spin", poker: "Deal" }[tab];
    put("#c-go", btn("bet", `data-play data-do="bet"`, `${verb}${n > 0 ? ` for ${word(n)}` : ""}`, n > has, "main"));
  }
  function casinoSays(text, how) {
    const foot = casinoEl.querySelector(".c-foot");
    if (foot) { foot.className = `c-foot ${how || ""}`; foot.textContent = text; }
  }
  // Turning reels, tumbling dice and the like, until what came up is known.
  function casinoRolls(tab) {
    const stage = casinoEl.querySelector("#c-stage");
    if (calm()) return () => {};
    const any = (n) => Math.floor(Math.random() * n);
    stage.querySelector(".c-came")?.remove();
    stage.classList.add("rolling");
    const disc = stage.querySelector(".disc");
    let turn = 0;
    const t = setInterval(() => {
      if (tab === "slots") stage.querySelectorAll(".c-reel").forEach((r) => { r.innerHTML = reelIcon(casinoGames.reel[any(7)].name, 60); });
      else if (tab === "roulette") { const n = any(38), p = stage.querySelector(".c-pocket"); p.textContent = pocketName(n); p.className = `c-pocket ${pocketColor(n)}`; }
      else if (tab === "craps") stage.querySelector(".c-throws").innerHTML = `<span>${dieHtml(1 + any(6))}${dieHtml(1 + any(6))}</span>`;
      else if (disc) { disc.style.transform = `rotate(${(turn += 47)}deg)`; stage.querySelector("b").textContent = ""; }
    }, 80);
    return () => { clearInterval(t); stage.classList.remove("rolling"); stage.__html = ""; };
  }
  async function doCasino(btn) {
    const who = menuBuyer();
    if (!who || !btn || menuBusy || casinoBusy) return;
    const c = casinoSheet() || {}, bar = c.bar || {}, what = btn.dataset.do, tab = casinoTab;
    const amount = Number(casinoEl.querySelector("#c-amount")?.value), wants = ["bet", "sell_gems"].includes(what);
    if (wants && (!Number.isInteger(amount) || amount < 1)) {
      casinoSays(tab === "cage" ? "Say how many gems, as a whole number." : "Say how much to bet, as a whole number.", "no");
      casinoEl.querySelector("#c-amount").focus();
      return;
    }
    if (btn.getAttribute("aria-disabled") === "true") {
      casinoSays(bar.passed_out ? `${who.name} has passed out${bar.wakes_at ? ` and wakes at ${clock12(bar.wakes_at)}` : ""}.`
        : what === "sell_gems" ? `${who.name} only has ${cash(c.gems, true)}.`
          : what === "bet" && casinoGems && !c.gems ? `${who.name} has no gems.`
            : `${who.name} doesn't have enough for that.`, "no");
      return;
    }
    const board = casinoEl.querySelector(".c-board");
    casinoBusy = menuBusy = true;
    board.classList.add("busy");
    casinoSays("", "");
    const rolls = what === "bet" && casinoEl.querySelector("#c-stage .c-reels, #c-stage .c-pocket, #c-stage .c-throws, #c-stage .c-wheel") ? casinoRolls(tab) : null;
    let said = "Can't reach the game. Try again in a moment.", how = "no", got = null;
    try {
      const [res] = await Promise.all([
        fetch(`${who.at}/casino`, {
          method: "POST",
          headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
          body: JSON.stringify({ do: what, game: tab === "cage" ? "" : tab, on: casinoOn[tab] || "", amount: wants ? amount : null, gems: casinoGems }),
        }),
        rolls ? new Promise((r) => setTimeout(r, 900)) : null,
      ]);
      if (res.ok) { got = await res.json(); said = got.text; how = "ok"; }
      else said = (await res.text()).slice(0, 200) || "That didn't work just now.";
    } catch {}
    if (rolls) rolls();
    casinoBusy = menuBusy = false;
    board.classList.remove("busy");
    if (got) barChanged(who, got);
    paintCasino();
    if (notebook.classList.contains("open")) renderNotebook();
    casinoSays(said, how);
    if (what === "home" && got) closeCasino();
  }
  function closeCasino() { casinoEl.classList.remove("open"); }
  casinoEl.addEventListener("click", (e) => {
    if (Date.now() - casinoAt <= 400) return;
    if (e.target === casinoEl) { closeCasino(); return; }
    const b = e.target.closest("button");
    if (!b || casinoBusy) return;
    if (b.dataset.tab) { pickCasino(b.dataset.tab); casinoSays(""); }
    else if (b.dataset.on) { casinoOn[casinoTab] = b.dataset.on; paintCasino(); }
    else if (b.dataset.money) {
      casinoGems = b.dataset.money === "gems";
      casinoEl.querySelector("#c-amount").value = 1;
      paintCasino();
    }
    else if (b.dataset.chip) { casinoEl.querySelector("#c-amount").value = b.dataset.chip; paintCasino(); }
    else if (b.dataset.do) doCasino(b);
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && casinoEl.classList.contains("open")) { e.stopPropagation(); closeCasino(); }
  }, true);
  window.__wbOpenCasino = openCasino;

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
      <div class="pc-note">Until an AI is connected, ${escapeHtml(c.name)} only does what you say: click a building to go in, click the ground to walk there, or type in the chat.</div>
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
    // (Longer to read, longer up.)
    const secs = Math.min(10, Math.max(4.2, text.length / 18));
    t.style.animationDuration = `${secs}s`;
    document.body.appendChild(t);
    setTimeout(() => t.remove(), secs * 1000 + 200);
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
    const asked = active, began = performance.now();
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
            toast(`${questKind(q)} complete: ${q.title}${bits ? ` (${bits})` : ""}`);
          }
        }
        if (activeSheet && c.level > activeSheet.level) toast(`Level up! ${c.name} is now level ${c.level}`);
      }
      questsSeen = nowDone;
      if (casinoBusy) return; // (nothing given away while the reels are still turning)
      const changed = JSON.stringify(c) !== JSON.stringify(activeSheet);
      const was = activeSheet;
      activeSheet = c;
      if (!watching) sceneWord(c);
      // Only the place they're in can be looked at. If they've gone on into the next one on the map,
      // so does the view. (Not on news from before the last time it went somewhere.)
      if (!watching && c.at && began > wentAt && !startEl.classList.contains("open") && goWhereTheyAre(c.at)) lookAt(c.name, c.at.world);
      if (!watching) { casinoAsked(c.id, c.casino_asked); menuAsked(c.id, c.menu_asked); gunsAsked(c.id, c.shop_asked); carsAsked(c.id, c.cars_asked); grocerAsked(c.id, c.grocer_asked); cafeAsked(c.id, c.cafe_asked); auctionAsked(c.id, c.auction_asked); landAsked(c.id, c.land_asked); homeAsked(c.id, c.home_asked); storageAsked(c.id, c.storage_asked); musicAsked(c.id, c.music_asked); petsAsked(c.id, c.pets_asked); journalAsked(c.id, c.journal_asked); journalWord(was, c); friendsAsked(c.id, c.friends_asked); friendsWord(was, c); auctionWord(c); journeyWord(c); bankAsked(c.id, c.bank_asked); mapAsked(c.id, c.map_asked); }
      if (!changed) return;
      paintMenu();
      paintGuns();
      paintCars();
      paintGrocer();
      paintAuction();
      paintLand();
      paintHome();
      paintStorage();
      paintPets();
      paintBank();
      paintCasino();
      renderHud();
      if (!c.ai_online && !watching && !popShownFor.has(c.id) && !startEl.classList.contains("open")) {
        popShownFor.add(c.id);
        openConnectPop();
      }
      if (notebook.classList.contains("open")) renderNotebook();
    } catch {}
  }
  // (Oftener while they're on the way somewhere, so as to keep up with them.)
  let sinceRefresh = 0;
  setInterval(() => {
    sinceRefresh += 1;
    if (!active || document.visibilityState === "hidden" || sinceRefresh < (activeSheet && activeSheet.on_the_way ? 1 : 5)) return;
    sinceRefresh = 0;
    refreshActive();
  }, 1000);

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
    const st = e.target.closest && e.target.closest("[data-scene]");
    if (st) openScene((storyQuest(activeSheet)?.scenes || [])[Number(st.dataset.scene)]);
    const d = e.target.closest && e.target.closest("[data-drink]");
    if (d) doDrink(d, (text) => toast(text));
    const g = e.target.closest && e.target.closest("[data-gear]");
    if (g) doGear(g, (text) => toast(text));
    const pal = e.target.closest && e.target.closest("[data-friend]");
    if (pal) doFriend(pal);
    const k = e.target.closest && e.target.closest("[data-car]");
    if (k) doCar(k, (text) => toast(text));
    const f = e.target.closest && e.target.closest("[data-food]");
    if (f) doFood(f, (text) => toast(text));
    const tune = e.target.closest && e.target.closest("[data-music]");
    if (tune) { closeNotebook(); openMusic(tune.dataset.music); }
    const p = e.target.closest && e.target.closest("[data-pet]");
    if (p) doPet(p, (text) => toast(text));
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && notebook.classList.contains("open")) closeNotebook();
  }, true);

  const line = (k, v) => `<div class="line"><span class="k">${escapeHtml(k)}</span><span class="v">${v}</span></div>`;

  const GEAR_LABELS = { weapon: "Weapon", tool: "Tool", head: "Head", armor: "Armour", offhand: "Off hand", utility: "Utility", consumable: "Food" };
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
    const pack = all.filter((it) => it !== inHand && !it.worn);
    const n = Math.max(PACK_SLOTS, Math.ceil(pack.length / 5) * 5);
    const cells = [];
    for (let i = 0; i < n; i++) cells.push(invSlot(pack[i]));
    out += `<div class="sec">Pack <span class="muted">${fmt(pack.length)} / ${fmt(n)}</span></div><div class="slots pack">${cells.join("")}</div>`;
    out += ownGear(c) + ownDrinks(c).replace("In the inventory:", "Drinks:") + ownFood(c).replace("In the inventory:", "Food:") + ownFood(c, true) + ownMusic(c) + ownCars(c) + ownPets(c);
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
    if (c.bank && (c.bank.open || c.bank.owed)) out += line("At the bank", `${money(c.bank.savings)}${c.bank.owed ? ` <span class="muted">(owes ${money(c.bank.owed)}, due ${escapeHtml(c.bank.due)})</span>` : ""}`);
    if (c.casino && c.casino.rounds) out += line("At the casinos", `${fmt(c.casino.rounds)} round${c.casino.rounds === 1 ? "" : "s"} <span class="muted">(${[["coins", false], ["gems", true]].filter(([w]) => c.casino.up[w]).map(([w, g]) => `${c.casino.up[w] > 0 ? "up" : "down"} ${cash(Math.abs(c.casino.up[w]), g)}`).join(", ") || "even"})</span>`);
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

  // Everybody there is to say hello to: those they have, by name, and the rest by what they look like.
  function neighbors(j) {
    if (!j || !j.still) return "";
    return `<ul class="roll">${j.still.map((p) => `<li><i>□</i><span>${escapeHtml(p.looks)}, ${escapeHtml(p.home)}</span></li>`).join("")}${(j.met || []).map((m) => `<li class="met-one"><i>✓</i><span>${escapeHtml(m.name)}</span></li>`).join("")}</ul>`;
  }
  function questsPage(c) {
    const qs = c.quests || [];
    if (!qs.length) return `<div class="muted" style="margin-top:6px">No quests.</div>`;
    const one = (q) => {
      const r = q.reward || {};
      const pct = Math.round((100 * (q.have || 0)) / Math.max(1, q.need || 1));
      const reward = [
        r.xp ? `+${fmt(r.xp)} XP` : "",
        r.coins ? `${ICON_COIN(15)} ${fmt(r.coins)}` : "",
        r.gems ? `${ICON_GEM(15)} ${fmt(r.gems)}` : "",
      ].filter(Boolean).join(" &nbsp; ");
      const told = (q.scenes || []).map((s, i) => `<button class="again" data-scene="${i}">${escapeHtml(s.title)}</button>`).join("");
      return `<div class="quest ${q.done ? "done" : ""}">
        <span class="box">${q.done ? "✓" : ""}</span>
        <div class="qmain"><div class="t">${escapeHtml(q.title)}</div><div class="d">${escapeHtml(q.detail)}</div>
          <div class="r">${q.done ? "Done" : `<span class="qbar"><i style="width:${pct}%"></i></span> ${fmt(q.have)} / ${fmt(q.need)}`}<span>${reward}</span></div>
          ${q.id === "meet-the-neighbors" && !q.done ? neighbors(c.journal) : ""}
          ${told ? `<div class="told"><span>So far:</span>${told}</div>` : ""}
        </div>
      </div>`;
    };
    // The main ones, then the side ones, each with what's still to do first.
    const section = (title, all) => {
      const left = all.filter((q) => !q.done), done = all.filter((q) => q.done);
      return `<div class="sec qkind"><span>${title}</span>${all.length ? `<span class="n">${done.length} of ${all.length} done</span>` : ""}</div>`
        + (all.length ? left.concat(done).map(one).join("") : `<div class="muted">None yet.</div>`);
    };
    let out = section("Main quests", qs.filter((q) => q.main)) + section("Side quests", qs.filter((q) => !q.main));
    if (qs.some((q) => !q.done)) out += `<div class="muted" style="margin-top:10px">Tell ${escapeHtml(c.name)} what to do in the chat, in your own words.</div>`;
    return out;
  }

  // Everybody they've met, the newest first, and what they've found out about each. Nobody they
  // haven't met is named, only counted.
  function journalPage(c) {
    const j = c.journal || {}, met = j.met || [], of = j.of || 0;
    const name = escapeHtml(c.name);
    if (!met.length) return `<div style="margin-top:2px">Nobody in here yet.</div>
      <div class="muted">Everybody in town is a stranger to ${name}. Go inside somewhere, walk up to somebody, and they'll say who they are. Whatever ${name} finds out about them is written down here.</div>`;
    return `<div class="muted" style="margin-top:2px">${name} has met ${fmt(met.length)} of the ${fmt(of)} people in town.</div>${met.map((m) => `<div class="met">
        <div class="face"><span>${/^data:image\/png;base64,/.test(m.face || "") ? `<img src="${escapeHtml(m.face)}" alt="">` : ""}</span></div>
        <div class="who"><div class="nm">${escapeHtml(m.name)}<span class="at">${escapeHtml(m.home)}</span></div>
          <ul>${(m.notes || []).map((n) => `<li>${escapeHtml(n)}</li>`).join("")}${m.more ? `<li class="more">There's more to find out. Talk to them again.</li>` : ""}</ul></div>
      </div>`).join("")}`;
  }
  // Their AI opened it: once for each time it does.
  let journalTypedAt = 0;
  const journalAskedSeen = {};
  function journalAsked(id, at) {
    if (!at || journalAskedSeen[id] === at) return;
    journalAskedSeen[id] = at;
    if (Date.now() - journalTypedAt < 45000) { journalTypedAt = 0; return; }
    if (active && active.id === id) openNotebook("journal");
  }
  // Somebody they've only just met.
  function journalWord(was, c) {
    if (!was || was.id !== c.id || !was.journal || !c.journal) return;
    const knew = new Set((was.journal.met || []).map((m) => m.name));
    const names = (c.journal.met || []).map((m) => m.name).filter((n) => !knew.has(n));
    const q = (c.quests || []).find((x) => x.id === "meet-the-neighbors" && !x.done);
    if (names.length) toast(`New in the journal: ${names.join(", ")}${q ? ` (${fmt((c.journal.met || []).length)} of ${fmt(c.journal.of)})` : ""}`);
  }

  // Other players' characters: who they're friends with, who's asked to be, and who else there is.
  let friendSure = "", friendBusy = false;
  const friendFace = (f) => {
    const src = f.portrait_url && /^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(f.portrait_url) ? f.portrait_url
      : f.portrait_at && active ? `${apiBase}/api/worlds/${encodeURIComponent(active.world)}/my-characters/${encodeURIComponent(f.id)}/portrait.png?v=${encodeURIComponent(f.portrait_at)}` : "";
    return `<div class="face">${src ? `<img src="${escapeHtml(src)}" alt="">` : escapeHtml(String(f.name || "?").charAt(0).toUpperCase())}</div>`;
  };
  function friendsPage(c) {
    const all = c.friends, name = escapeHtml(c.name);
    if (!all) return `<div class="muted" style="margin-top:6px">Looking for them...</div>`;
    const b = (what, f, label, yes) => `<button data-friend="${what}" data-who="${escapeHtml(f.id)}"${yes ? ' class="yes"' : ""}>${label}</button>`;
    const row = (f, sub, acts) => `<div class="pal">${friendFace(f)}<div class="who"><div class="nm">${escapeHtml(f.name)}</div><div class="sub">${sub}</div></div><div class="acts">${acts}</div></div>`;
    const about = (f) => `${escapeHtml(f.race || "")}${f.ai_online ? `${f.race ? " · " : ""}AI connected` : ""}`;
    let out = "";
    if (all.asks.length) out += `<div class="sec">Want to be friends (${fmt(all.asks.length)})</div>` + all.asks.map((f) => row(f, about(f), b("accept", f, "Accept", true) + b("decline", f, "No thanks"))).join("");
    out += `<div class="sec">Friends${all.friends.length ? ` (${fmt(all.friends.length)})` : ""}</div>`;
    out += all.friends.length
      ? all.friends.map((f) => row(f, `${f.where ? `At ${escapeHtml(f.where)}`.replace(/^At Town$/, "Out in town") : ""}${f.ai_online ? " · AI connected" : ""}`, b("remove", f, friendSure === f.id ? "Click again to remove" : "Remove"))).join("")
      : `<div class="muted">${name} hasn't made any friends yet.</div>`;
    if (all.sent.length) out += `<div class="sec">Waiting for an answer</div>` + all.sent.map((f) => row(f, about(f), b("remove", f, "Take back"))).join("");
    out += `<div class="sec">Others in this world</div>`;
    out += all.others.length
      ? all.others.map((f) => row(f, about(f), b("add", f, "Add friend", true))).join("") + (all.more ? `<div class="muted">And ${fmt(all.more)} more. Say "add" and their name in the chat.</div>` : "")
      : `<div class="muted">${all.friends.length + all.asks.length + all.sent.length ? "Nobody else" : "Nobody else's character"} is here just now.${STANDALONE ? " This version of the game runs in your own browser, so only characters you make here can be in it." : ""}</div>`;
    return out + `<div class="muted" style="margin-top:10px">You can say it in the chat, too: "add Sam as a friend". People who live in town are in the Journal.</div>`;
  }
  async function doFriend(b) {
    const who = menuBuyer(), what = b.dataset.friend, id = b.dataset.who;
    if (!who) { toast("Only the browser they were made in can do that."); return; }
    if (friendBusy) return;
    // (Taking a friend off the list takes a second click.)
    if (what === "remove" && friendSure !== id && ((activeSheet.friends || {}).friends || []).some((f) => f.id === id)) { friendSure = id; renderNotebook(); return; }
    friendSure = "";
    friendBusy = true;
    try {
      const res = await fetch(`${who.at}/friends`, { method: "POST", headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` }, body: JSON.stringify({ do: what, who: id }) });
      if (!res.ok) { toast((await res.text()).slice(0, 200) || "That didn't work just now."); return; }
      const got = await res.json();
      if (activeSheet && activeSheet.id === who.id) activeSheet.friends = got.friends;
      toast(got.text);
    } catch {
      toast("Can't reach the game. Try again in a moment.");
    } finally {
      friendBusy = false;
      renderNotebook();
    }
  }
  // Their AI opened the page: once for each time it does.
  let friendsTypedAt = 0;
  const friendsAskedSeen = {};
  function friendsAsked(id, at) {
    if (!at || friendsAskedSeen[id] === at) return;
    friendsAskedSeen[id] = at;
    if (Date.now() - friendsTypedAt < 45000) { friendsTypedAt = 0; return; }
    if (active && active.id === id) openNotebook("friends");
  }
  // Somebody's asked to be friends, or has said yes.
  function friendsWord(was, c) {
    if (!was || was.id !== c.id || !was.friends || !c.friends) return;
    const had = (k) => new Set((was.friends[k] || []).map((f) => f.id));
    const asks = had("asks"), friends = had("friends"), sent = had("sent");
    for (const f of c.friends.asks) if (!asks.has(f.id)) toast(`${f.name} wants to be friends. Answer in the notebook, under Friends.`);
    for (const f of c.friends.friends) if (!friends.has(f.id) && sent.has(f.id)) toast(`${c.name} and ${f.name} are friends now`);
  }

  function mapPage() {
    const world = window.__wbCurrentServerId || getCurrentServerId() || "";
    const base = location.pathname.includes("/worldbox-rs/") ? "/worldbox-rs/" : "/";
    const src = `${base}map.html?embed=1&world=${encodeURIComponent(world)}${SAFE_API_PARAM ? `&api=${encodeURIComponent(SAFE_API_PARAM)}` : STANDALONE ? "&standalone" : ""}`;
    return `<iframe title="Map" src="${escapeHtml(src)}"></iframe>`;
  }
  // Their AI put the map up: once for each time it does.
  let mapTypedAt = 0, travelBusy = false;
  const mapAskedSeen = {};
  function mapAsked(id, at) {
    if (!at || mapAskedSeen[id] === at) return;
    mapAskedSeen[id] = at;
    if (Date.now() - mapTypedAt < 45000) { mapTypedAt = 0; return; }
    if (active && active.id === id) openNotebook("map");
  }
  // For the map page: who's playing, where they are, and taking them somewhere.
  window.__wbTraveller = () => {
    const who = menuBuyer();
    if (!who) return null;
    const c = activeSheet && activeSheet.id === who.id ? activeSheet : null;
    return { name: who.name, world: c && c.at ? c.at.world : active.world, town: active.world };
  };
  // A road or trail off the edge of the map, clicked: nobody goes down it without the character they
  // play as, and that's for them to be told.
  window.__wbToast = (text) => toast(text);
  window.__wbStayTogether = (place) => {
    if (!active || watching || townOf(onScreen()) !== active.world) return false;
    toast(`That way is ${place}. Tell ${active.name} to go there, or fast travel from the map.`);
    return true;
  };
  // Fast travel: a place clicked on the map, and there they are.
  window.__wbTravelTo = async (to) => {
    const who = menuBuyer();
    if (!who || travelBusy) return;
    travelBusy = true;
    closeNotebook();
    try {
      const res = await fetch(`${who.at}/travel`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
        body: JSON.stringify({ to, teleport: true }),
      });
      if (!res.ok) { toast((await res.text()).slice(0, 200) || "They couldn't go just now."); return; }
      const got = await res.json();
      barChanged(who, got);
      toast(got.text);
    } catch {
      toast("Can't reach the game. Try again in a moment.");
    } finally {
      travelBusy = false;
    }
  };
  // A building, the ground or the floor clicked on: the character walks there. (Clicking again before
  // they've been told sends them to the newest place, and nowhere in between.)
  let stepNext = null, stepping = false;
  window.__wbGo = (what, x, y) => {
    stepNext = { world: window.__wbCurrentServerId || onScreen(), do: what, x, y };
    if (!stepping) stepOn();
  };
  async function stepOn() {
    stepping = true;
    try {
      while (stepNext) {
        const step = stepNext, who = menuBuyer();
        stepNext = null;
        if (!who) return;
        const res = await fetch(`${who.at}/step`, {
          method: "POST",
          headers: { "Content-Type": "application/json", Authorization: `Bearer ${who.token}` },
          body: JSON.stringify(step),
        });
        if (!res.ok) { const why = (await res.text()).slice(0, 200); if (why) toast(why); continue; }
        const got = await res.json();
        barChanged(who, got);
        if (got.text && step.do !== "out") toast(got.text);
      }
    } catch {
      toast("Can't reach the game. Try again in a moment.");
    } finally {
      stepping = false;
    }
  }
  const NB_PAGES = { inventory: ["Inventory", inventoryPage], stats: ["Stats", statsPage], quests: ["Quests", questsPage], journal: ["Journal", journalPage], friends: ["Friends", friendsPage], map: ["Map", mapPage] };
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
    const waiting = c && c.friends ? c.friends.asks.length : 0, tab = notebook.querySelector(".tab[data-tab=friends]");
    if (tab && tab.__waiting !== waiting) { tab.__waiting = waiting; tab.innerHTML = `Friends${waiting ? `<span class="new">${fmt(waiting)}</span>` : ""}`; }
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
    showStartMenu();
  }
  async function enterGame(watch) {
    watching = !!watch;
    startEl.classList.remove("open");
    renderHud();
    syncChat();
    sendLock();
    canvas()?.focus?.();
    if (watching || !active) return;
    await refreshActive();
    // (They're somewhere else on the map: that's where to be.)
    if (activeSheet && activeSheet.at && goWhereTheyAre(activeSheet.at)) lookAt(activeSheet.name, activeSheet.at.world);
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
  syncChat();
  sendLock();
  refreshActive();
})();
