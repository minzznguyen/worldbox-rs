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

  const AUTH_SERVER_HTTP = (
    params.get("api") ||
    "https://worldbox-server-h2hh.onrender.com"
  ).replace(/\/$/, "");
  const AUTH_SERVER_WS = AUTH_SERVER_HTTP.replace(/^http/, "ws");
  let apiBase = AUTH_SERVER_HTTP;

  window.__wbRestoreQueue = window.__wbRestoreQueue || [];
  window.__wbAgentSyncQueue = window.__wbAgentSyncQueue || [];
  window.__wbAgentPersonalities = window.__wbAgentPersonalities || {};
  window.__wbFlushSnapshotRequested = false;
  window.__wbAuthoritativeMode = true;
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
      .replace(/"/g, "&quot;");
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
        const now = new Date();
        const minuteOfDay = now.getUTCHours() * 60 + now.getUTCMinutes();
        window.__wbAgentSyncQueue.push([String(minuteOfDay), ...lines].join("\n"));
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

  const pcListBtn = document.createElement("button");
  pcListBtn.id = "pc-list-btn";
  pcListBtn.className = "pc-top-btn";
  pcListBtn.textContent = "My characters";
  topRight.insertBefore(pcListBtn, spawnCta);
  const pcNewBtn = document.createElement("button");
  pcNewBtn.id = "pc-new-btn";
  pcNewBtn.className = "pc-top-btn";
  pcNewBtn.textContent = "+ New character";
  topRight.insertBefore(pcNewBtn, spawnCta);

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
    return `You control my character "${c.name}" in WorldBox (character_id ${c.id}). Using the WorldBox MCP tools: call wait_for_messages to hear me. For each message I send, call respond ONCE: it does the action (action_type + params), sends me your reply and then waits for my next message, all in one step, so you can answer fast. Keep calling respond until I tell you to stop. Keep replies short.`;
  }
  function connectHtml(token, c) {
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
        <div class="pc-tile"><div class="k">Gold</div><div class="v gold">${fmt(c.gold)}</div></div>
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
            <div class="sub">${escapeHtml(c.race)} &middot; Level ${fmt(c.level)} &middot; ${fmt(c.gold)} gold &middot; ${fmt(c.gems)} gems</div></span>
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
        <div class="t-note">Your AI isn't listening right now. What you send will wait here until it is.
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
      log.innerHTML = `<div class="t-empty">Tell ${escapeHtml(talkChar.name)} what to do: "walk to the coffee shop", "say hi to Larry", "go chop some wood"...</div>`;
      return;
    }
    const lastYou = [...msgs].reverse().find((m) => m.from === "you");
    log.innerHTML = msgs.map((m) => {
      const who = m.from === "you" ? "you" : "agent";
      const meta = who === "you"
        ? (m === lastYou ? (m.seen ? "Seen by your AI" : "Waiting for your AI") + " &middot; " : "") + timeOf(m.created_at)
        : `${escapeHtml(talkChar.name)}'s AI &middot; ${timeOf(m.created_at)}`;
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
    try {
      const res = await fetch(pcApi(`/${encodeURIComponent(talkChar.id)}/talk`), {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${talkToken()}` },
        body: JSON.stringify({ text }),
      });
      if (!res.ok) throw new Error(await res.text());
    } catch {
      input.value = text;
      const st = talk.querySelector("#t-stat");
      if (st) st.textContent = "Didn't send";
    }
  }

  pcNewBtn.addEventListener("click", renderNewCharacter);
  pcListBtn.addEventListener("click", renderList);

  try {
    const was = JSON.parse(localStorage.getItem("wb-talk-open") || "null");
    if (was && was.id) setTimeout(() => openTalk(was), 1500);
  } catch {}
})();
