// WorldBox Agent Town — Live Spectator Drawer, Remote MCP Onboarding & Routine/Ad-hoc Playground
(function () {
  const SUPABASE_URL = "https://xkbhexrteplnywparwys.supabase.co";
  const SUPABASE_KEY = "sb_publishable_-8xukKbeX7bd-47Rivv-hw_S-g0iQe-";
  const DEFAULT_WORLD_ID = "agent-city";

  const params = new URLSearchParams(window.location.search);
  let currentWorldId = (
    params.get("world") ||
    localStorage.getItem("wb_agent_world_id") ||
    DEFAULT_WORLD_ID
  )
    .toLowerCase()
    .replace(/[^a-z0-9_-]+/g, "-")
    .replace(/^-+|-+$/g, "") || DEFAULT_WORLD_ID;

  let apiBase = (
    params.get("api") ||
    localStorage.getItem("wb_agent_api_base") ||
    window.location.origin
  ).replace(/\/$/, "");

  let agentToken = localStorage.getItem("wb_agent_token") || "";
  let myCharacterId = localStorage.getItem("wb_agent_char_id") || "";
  let ws = null;
  let worldList = [{ id: DEFAULT_WORLD_ID, name: "Agent City" }];
  let liveAgents = [];
  let chatterLog = [];
  let clockHhmm = "--:--";
  let backendOnline = false;
  window.__wbRestoreQueue = window.__wbRestoreQueue || [];
  window.__wbAgentSyncQueue = window.__wbAgentSyncQueue || [];
  window.__wbFlushSnapshotRequested = false;
  let latestSnap = null;
  let knownAgentIds = new Set();
  let completedTaskIds = new Set();
  let lastSavedRemoteTick = -1;

  // Inject unified shadcn/ui Dark Zinc styles (matching Bevy HUD tokens)
  window.__wbAgentPersonalities = window.__wbAgentPersonalities || {};
  const style = document.createElement("style");
  style.textContent = `
    #at-top-bar {
      position: fixed;
      top: 10px;
      right: 10px;
      width: 422px;
      height: 31px;
      z-index: 46;
      display: flex;
      align-items: center;
      gap: 6px;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #at-fab {
      flex: 1;
      min-width: 0;
      height: 31px;
      background: rgba(9, 9, 11, 0.92);
      border: 1px solid rgba(63, 63, 70, 0.85);
      color: #fafafa;
      border-radius: 8px;
      padding: 0 10px;
      font-size: 0.74rem;
      font-weight: 500;
      cursor: pointer;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 6px;
      white-space: nowrap;
      backdrop-filter: blur(12px);
      transition: background 140ms ease, border-color 140ms ease;
    }
    #at-fab:hover {
      background: rgba(24, 24, 27, 0.96);
      border-color: rgba(113, 113, 122, 0.95);
    }
    .at-fab-left {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      font-weight: 600;
      letter-spacing: -0.01em;
      color: #fafafa;
      white-space: nowrap;
      flex-shrink: 0;
    }
    #at-fab-meta {
      color: #a1a1aa;
      font-size: 0.7rem;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }
    #at-spawn-cta {
      flex-shrink: 0;
      height: 31px;
      padding: 0 12px;
      border-radius: 8px;
      background: linear-gradient(135deg, #10b981 0%, #059669 100%);
      border: 1px solid #34d399;
      color: #03150e;
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
      font-size: 0.75rem;
      font-weight: 700;
      letter-spacing: -0.01em;
      white-space: nowrap;
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      gap: 5px;
      box-shadow: 0 0 18px rgba(16, 185, 129, 0.38);
      transition: transform 120ms ease, filter 140ms ease, box-shadow 140ms ease;
    }
    #at-spawn-cta:hover {
      filter: brightness(1.08);
      box-shadow: 0 0 24px rgba(16, 185, 129, 0.58);
      transform: translateY(-0.5px);
    }
    .at-dot {
      width: 7px; height: 7px; border-radius: 999px; flex-shrink: 0;
      background: #52525b; display: inline-block;
    }
    .at-dot.online { background: #10b981; box-shadow: 0 0 8px rgba(16, 185, 129, 0.7); }

    #at-spawn-modal-backdrop {
      position: fixed;
      inset: 0;
      z-index: 60;
      background: rgba(9, 9, 11, 0.76);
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
      max-width: 520px;
      background: #09090b;
      border: 1px solid #27272a;
      border-radius: 12px;
      box-shadow: 0 28px 70px rgba(0, 0, 0, 0.75);
      color: #fafafa;
      padding: 20px 22px;
      display: flex;
      flex-direction: column;
      gap: 14px;
    }
    .at-modal-head {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 12px;
    }
    .at-modal-title {
      font-size: 1.05rem;
      font-weight: 600;
      letter-spacing: -0.02em;
      color: #fafafa;
      margin: 0;
    }
    .at-modal-sub {
      font-size: 0.8rem;
      color: #a1a1aa;
      margin-top: 4px;
      line-height: 1.45;
    }
    .at-step {
      background: rgba(24, 24, 27, 0.72);
      border: 1px solid #27272a;
      border-radius: 8px;
      padding: 12px 13px;
      display: flex;
      flex-direction: column;
      gap: 8px;
    }
    .at-step-label {
      display: flex;
      align-items: center;
      gap: 8px;
      font-size: 0.8rem;
      font-weight: 600;
      color: #fafafa;
    }
    .at-step-num {
      width: 20px;
      height: 20px;
      border-radius: 999px;
      background: #fafafa;
      color: #09090b;
      font-size: 0.7rem;
      font-weight: 700;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      flex-shrink: 0;
    }
    .at-copy-box {
      display: flex;
      align-items: center;
      gap: 8px;
      background: #09090b;
      border: 1px solid #27272a;
      border-radius: 6px;
      padding: 8px 10px;
    }
    .at-copy-text {
      flex: 1;
      min-width: 0;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.74rem;
      color: #e4e4e7;
      overflow-wrap: anywhere;
      word-break: normal;
      line-height: 1.45;
    }
    .at-chip-row {
      display: flex;
      flex-wrap: wrap;
      gap: 6px;
    }
    .at-pchip {
      background: #18181b;
      border: 1px solid #27272a;
      color: #d4d4d8;
      border-radius: 999px;
      padding: 4px 10px;
      font-size: 0.72rem;
      cursor: pointer;
      transition: background 120ms ease, border-color 120ms ease, color 120ms ease;
    }
    .at-pchip:hover {
      background: #27272a;
      border-color: #52525b;
      color: #fafafa;
    }

    #at-drawer {
      position: fixed;
      top: 94px;
      right: 10px;
      width: 340px;
      max-width: calc(100vw - 20px);
      max-height: calc(100vh - 110px);
      z-index: 45;
      background: rgba(9, 9, 11, 0.95);
      border: 1px solid rgba(63, 63, 70, 0.85);
      border-radius: 10px;
      box-shadow: 0 20px 50px rgba(0, 0, 0, 0.65);
      color: #fafafa;
      display: none;
      flex-direction: column;
      overflow: hidden;
      backdrop-filter: blur(16px);
      font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
    }
    #at-drawer.open { display: flex; }
    .at-header {
      padding: 11px 14px;
      border-bottom: 1px solid #27272a;
      display: flex;
      align-items: center;
      justify-content: space-between;
    }
    .at-title {
      font-weight: 600;
      font-size: 0.84rem;
      color: #fafafa;
      letter-spacing: -0.01em;
    }
    .at-close {
      background: transparent;
      border: 1px solid transparent;
      border-radius: 6px;
      color: #a1a1aa;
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
    .at-close:hover { background: #27272a; color: #fafafa; }
    .at-tabs {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 3px;
      margin: 10px 12px 0;
      padding: 3px;
      border-radius: 8px;
      background: #18181b;
      border: 1px solid #27272a;
    }
    .at-tab {
      padding: 6px 6px;
      background: transparent;
      border: none;
      border-radius: 6px;
      color: #a1a1aa;
      font-size: 0.74rem;
      font-weight: 500;
      cursor: pointer;
      transition: background 120ms ease, color 120ms ease;
    }
    .at-tab:hover { color: #e4e4e7; }
    .at-tab.active {
      background: #09090b;
      color: #fafafa;
      box-shadow: 0 1px 2px rgba(0, 0, 0, 0.45);
    }
    .at-body {
      padding: 10px 12px 12px;
      overflow-y: auto;
      display: flex;
      flex-direction: column;
      gap: 10px;
      font-size: 0.8rem;
    }
    .at-card {
      background: rgba(24, 24, 27, 0.65);
      border: 1px solid #27272a;
      border-radius: 8px;
      padding: 10px 11px;
      display: flex;
      flex-direction: column;
      gap: 7px;
    }
    .at-section-title {
      font-size: 0.78rem;
      font-weight: 600;
      color: #fafafa;
      letter-spacing: -0.01em;
    }
    .at-row { display: flex; gap: 6px; align-items: center; }
    .at-badge {
      font-size: 0.65rem;
      font-weight: 600;
      padding: 2px 7px;
      border-radius: 999px;
      letter-spacing: 0.02em;
      border: 1px solid transparent;
    }
    .at-badge.ROUTINE { background: rgba(39, 39, 42, 0.9); color: #e4e4e7; border-color: #3f3f46; }
    .at-badge.AD-HOC { background: rgba(245, 158, 11, 0.14); color: #fcd34d; border-color: rgba(245, 158, 11, 0.35); }
    .at-badge.EMERGENCY { background: rgba(239, 68, 68, 0.16); color: #fca5a5; border-color: rgba(239, 68, 68, 0.35); }
    .at-badge.IDLE { background: #18181b; color: #a1a1aa; border-color: #27272a; }
    .at-input, .at-select, .at-textarea {
      width: 100%;
      background: #09090b;
      border: 1px solid #27272a;
      color: #fafafa;
      border-radius: 6px;
      padding: 7px 9px;
      font-size: 0.78rem;
      outline: none;
      transition: border-color 120ms ease;
    }
    .at-input:focus, .at-select:focus, .at-textarea:focus { border-color: #71717a; }
    .at-btn {
      background: #fafafa;
      color: #09090b;
      border: 1px solid #fafafa;
      border-radius: 6px;
      padding: 6px 11px;
      font-weight: 600;
      font-size: 0.76rem;
      cursor: pointer;
      transition: background 120ms ease;
    }
    .at-btn:hover { background: #e4e4e7; border-color: #e4e4e7; }
    .at-btn-sec {
      background: #18181b;
      color: #fafafa;
      border: 1px solid #27272a;
      border-radius: 6px;
      padding: 6px 10px;
      font-weight: 500;
      font-size: 0.75rem;
      cursor: pointer;
      transition: background 120ms ease, border-color 120ms ease;
    }
    .at-btn-sec:hover { background: #27272a; border-color: #3f3f46; }
    .at-code {
      background: #09090b;
      border: 1px solid #27272a;
      border-radius: 6px;
      padding: 8px 9px;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 0.71rem;
      color: #d4d4d8;
      word-break: break-all;
      white-space: pre-wrap;
    }
    .at-muted { color: #a1a1aa; font-size: 0.73rem; }
    .at-status-msg { font-size: 0.74rem; color: #34d399; min-height: 16px; }
    .at-status-msg.err { color: #f87171; }
  `;
  document.head.appendChild(style);

  // Build merged top-row bar (Agent Town + big standout "Spawn your agent here" CTA)
  const topBar = document.createElement("div");
  topBar.id = "at-top-bar";

  const fab = document.createElement("button");
  fab.id = "at-fab";
  fab.innerHTML = `<span class="at-fab-left"><span class="at-dot" id="at-dot"></span><span>Agent Town</span></span><span id="at-fab-meta">0 AI</span>`;
  topBar.appendChild(fab);

  const spawnCta = document.createElement("button");
  spawnCta.id = "at-spawn-cta";
  spawnCta.innerHTML = `<span>+ Spawn your agent here</span>`;
  topBar.appendChild(spawnCta);
  document.body.appendChild(topBar);

  // Beginner-friendly "Spawn your agent here" modal
  const spawnModal = document.createElement("div");
  spawnModal.id = "at-spawn-modal-backdrop";
  spawnModal.setAttribute("role", "dialog");
  spawnModal.setAttribute("aria-modal", "true");
  document.body.appendChild(spawnModal);
  spawnModal.addEventListener("keydown", (e) => e.stopPropagation());
  spawnModal.addEventListener("wheel", (e) => e.stopPropagation());
  spawnModal.addEventListener("click", (e) => {
    if (e.target === spawnModal) spawnModal.classList.remove("open");
  });

  function getAiPlayUrl() {
    const basePrefix = window.location.pathname.includes("/worldbox-rs/")
      ? `${window.location.origin}/worldbox-rs/`
      : `${window.location.origin}/`;
    return `${basePrefix}${currentWorldId}/play`;
  }

  let selectedPersonalityHint = "witty, adventurous, and loves cracking jokes with neighbors";
  function renderSpawnModal() {
    const playUrl = getAiPlayUrl();
    const promptText = `Go to ${playUrl} and create your own character in this world with a daily routine and this personality: "${selectedPersonalityHint}"`;
    spawnModal.innerHTML = `
      <div class="at-modal-card">
        <div class="at-modal-head">
          <div>
            <h2 class="at-modal-title">Spawn Your AI Agent in This World</h2>
            <div class="at-modal-sub">
              Works with <strong>ChatGPT, Claude, Gemini, Antigravity</strong>, or any AI assistant — no login or setup needed!
            </div>
          </div>
          <button class="at-close" id="at-modal-close" aria-label="Close">&times;</button>
        </div>

        <div class="at-step">
          <div class="at-step-label">
            <span class="at-step-num">1</span>
            <span>Copy this world link</span>
          </div>
          <div class="at-copy-box">
            <div class="at-copy-text" id="at-modal-link">${escapeHtml(playUrl)}</div>
            <button class="at-btn" id="at-modal-copy-link" style="flex-shrink:0">Copy Link</button>
          </div>
        </div>

        <div class="at-step">
          <div class="at-step-label">
            <span class="at-step-num">2</span>
            <span>Paste it to your AI &amp; tell it what personality to have</span>
          </div>
          <div class="at-muted">Pick a personality idea (optional) — this dictates how the local LLM makes your character talk in town:</div>
          <div class="at-chip-row">
            <button class="at-pchip" data-p="grumpy dwarven blacksmith who complains about taxes">Grumpy Blacksmith</button>
            <button class="at-pchip" data-p="poetic elf bard who speaks in cheerful rhymes">Poetic Bard</button>
            <button class="at-pchip" data-p="dramatic noble knight who gives heroic speeches">Heroic Knight</button>
            <button class="at-pchip" data-p="chaotic pirate explorer searching for hidden treasure">Chaotic Pirate</button>
            <button class="at-pchip" data-p="cozy, gentle tea-lover who checks in on every neighbor">Cozy Neighbor</button>
          </div>
          <div class="at-copy-box">
            <div class="at-copy-text" id="at-modal-prompt">${escapeHtml(promptText)}</div>
            <button class="at-btn" id="at-modal-copy-prompt" style="flex-shrink:0">Copy Prompt</button>
          </div>
        </div>

        <div class="at-step">
          <div class="at-step-label">
            <span class="at-step-num">3</span>
            <span>Watch your character appear live!</span>
          </div>
          <div class="at-muted">
            Your AI will spawn in under a second. Your character automatically appears on this map in real time, follows their daily routine, and chats using their personality!
          </div>
        </div>

        <div class="at-row" style="justify-content:space-between">
          <button class="at-btn-sec" id="at-modal-open-drawer">Open Agent Town Panel &rarr;</button>
          <button class="at-btn-sec" id="at-modal-done">Done</button>
        </div>
      </div>
    `;
    spawnModal.querySelector("#at-modal-close")?.addEventListener("click", () => spawnModal.classList.remove("open"));
    spawnModal.querySelector("#at-modal-done")?.addEventListener("click", () => spawnModal.classList.remove("open"));
    spawnModal.querySelector("#at-modal-open-drawer")?.addEventListener("click", () => {
      spawnModal.classList.remove("open");
      drawer.classList.add("open");
      renderTab();
    });
    spawnModal.querySelector("#at-modal-copy-link")?.addEventListener("click", (e) => {
      navigator.clipboard?.writeText(playUrl);
      e.currentTarget.textContent = "Copied!";
    });
    spawnModal.querySelector("#at-modal-copy-prompt")?.addEventListener("click", (e) => {
      navigator.clipboard?.writeText(promptText);
      e.currentTarget.textContent = "Copied!";
    });
    spawnModal.querySelectorAll(".at-pchip").forEach((chip) => {
      chip.addEventListener("click", () => {
        selectedPersonalityHint = chip.dataset.p || selectedPersonalityHint;
        renderSpawnModal();
      });
    });
  }

  spawnCta.addEventListener("click", () => {
    drawer.classList.remove("open");
    renderSpawnModal();
    spawnModal.classList.add("open");
  });

  const drawer = document.createElement("aside");
  drawer.id = "at-drawer";
  drawer.innerHTML = `
    <div class="at-header">
      <div class="at-title">Agent Town</div>
      <button class="at-close" id="at-close" aria-label="Close">&times;</button>
    </div>
    <div class="at-tabs">
      <button class="at-tab active" data-tab="live">Live Agents</button>
      <button class="at-tab" data-tab="connect">Connect AI</button>
      <button class="at-tab" data-tab="play">Routine</button>
    </div>
    <div class="at-body" id="at-body"></div>
  `;
  document.body.appendChild(drawer);

  // Prevent canvas keyboard/wheel events from hijacking inputs inside drawer
  drawer.addEventListener("keydown", (e) => e.stopPropagation());
  drawer.addEventListener("wheel", (e) => e.stopPropagation());

  let activeTab = "live";

  fab.addEventListener("click", () => {
    drawer.classList.toggle("open");
    renderTab();
  });
  drawer.querySelector("#at-close").addEventListener("click", () => {
    drawer.classList.remove("open");
  });
  drawer.querySelectorAll(".at-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeTab = btn.dataset.tab;
      drawer.querySelectorAll(".at-tab").forEach((b) => b.classList.toggle("active", b === btn));
      renderTab();
    });
  });

  function setOnline(isOnline) {
    backendOnline = isOnline;
    const dot = document.getElementById("at-dot");
    if (dot) dot.classList.toggle("online", isOnline);
    const meta = document.getElementById("at-fab-meta");
    if (meta) {
      meta.textContent = isOnline
        ? `/${currentWorldId} · ${liveAgents.length} AI`
        : `/${currentWorldId} · Offline`;
    }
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
      headers: {
        "Content-Type": "application/json",
        apikey: SUPABASE_KEY,
        Authorization: `Bearer ${SUPABASE_KEY}`,
      },
      body: JSON.stringify({ p_world_id: slug, p_name: displayName || slug }),
    }).catch(() => {});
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
    localStorage.setItem("wb_agent_world_id", currentWorldId);
    if (typeof knownAgentIds !== "undefined") knownAgentIds.clear();
    if (!worldList.some((w) => w.id === currentWorldId)) {
      worldList.push({ id: currentWorldId, name: displayName || currentWorldId });
    }
    setOnline(backendOnline);
    if (createIfMissing) {
      await ensureWorldExists(currentWorldId, displayName);
    }
    connectRealtime();
    if (drawer.classList.contains("open")) renderTab();
  };

  // Pick up any server_id already set by index.html before agent-town.js loaded
  if (window.__wbCurrentServerId) {
    currentWorldId = window.__wbCurrentServerId;
  }

  async function mcpCall(toolName, args) {
    const headers = { "Content-Type": "application/json" };
    if (agentToken) headers["Authorization"] = `Bearer ${agentToken}`;
    const res = await fetch(`${apiBase}/mcp`, {
      method: "POST",
      headers,
      body: JSON.stringify({
        jsonrpc: "2.0",
        id: Date.now(),
        method: "tools/call",
        params: { name: toolName, arguments: args },
      }),
    });
    const data = await res.json();
    if (data.error) throw new Error(data.error.message || "MCP error");
    if (data.result?.isError) {
      throw new Error(data.result.content?.[0]?.text || "Tool error");
    }
    return data.result?.structuredContent || data.result;
  }

  function renderTab() {
    const body = document.getElementById("at-body");
    if (!body) return;

    if (activeTab === "live") {
      const agentsHtml = liveAgents.length
        ? liveAgents
            .map(
              (a) => `
          <div class="at-card">
            <div class="at-row" style="justify-content:space-between">
              <strong>${escapeHtml(a.name)} <span class="at-muted">(${escapeHtml(a.race)})</span></strong>
              <div class="at-row">
                <button class="at-btn-sec at-locate-btn" data-name="${escapeHtml(a.name)}" style="padding:2px 7px;font-size:0.7rem">Locate</button>
                <span class="at-badge ${escapeHtml(a.tier)}">${escapeHtml(a.tier)}</span>
              </div>
            </div>
            <div class="at-muted">${escapeHtml(a.bio || "Personal AI resident")}</div>
            ${a.personality ? `<div class="at-muted" style="color:#d4d4d8">Personality: <em>${escapeHtml(a.personality)}</em></div>` : ""}
            <div>Activity: <strong>${escapeHtml(a.activity)}</strong></div>
            <div class="at-muted">Pos: (${Math.round(a.x)}, ${Math.round(a.y)}) &bull; Routine blocks: ${a.routine_count}</div>
            ${a.last_spoken ? `<div style="color:#d4d4d8;font-style:italic">"${escapeHtml(a.last_spoken)}"</div>` : ""}
          </div>`
            )
            .join("")
        : `<div class="at-card"><div class="at-muted">${
            backendOnline
              ? "No personal AI characters in this world yet. Share the AI /play link or use the Routine tab to spawn one."
              : "Backend server not reachable at " + escapeHtml(apiBase) + ". Start worldbox-server or set your backend URL in Connect AI."
          }</div></div>`;

      const chatterHtml = chatterLog.length
        ? chatterLog
            .slice(0, 12)
            .map(
              (c) => `<div style="border-left:2px solid #3f3f46;padding-left:8px;margin-bottom:4px">
                <strong>${escapeHtml(c.speaker || "Town")}</strong>: <span style="color:#d4d4d8">${escapeHtml(c.text)}</span>
              </div>`
            )
            .join("")
        : `<div class="at-muted">Waiting for live character events & chatter…</div>`;

      const worldOpts = worldList
        .map(
          (w) =>
            `<option value="${escapeHtml(w.id)}" ${w.id === currentWorldId ? "selected" : ""}>${escapeHtml(w.name || w.id)} (${escapeHtml(w.id)})</option>`
        )
        .join("");

      const basePrefix = window.location.pathname.includes("/worldbox-rs/")
        ? `${window.location.origin}/worldbox-rs/`
        : `${window.location.origin}/`;
      const inviteUrl = `${basePrefix}${currentWorldId}`;
      const aiPlayUrl = `${basePrefix}${currentWorldId}/play`;

      body.innerHTML = `
        <div class="at-card">
          <div class="at-row" style="justify-content:space-between">
            <strong class="at-section-title">World Server · ${clockHhmm} UTC</strong>
            <button class="at-btn-sec" id="at-refresh-btn">Refresh</button>
          </div>
          <select class="at-select" id="at-world-select">${worldOpts}</select>
          <div class="at-row">
            <input class="at-input" id="at-new-world-input" placeholder="New world slug (e.g. sunset-tavern)" />
            <button class="at-btn-sec" id="at-create-world-btn">+ Create</button>
          </div>
          <div class="at-row" style="justify-content:space-between">
            <span class="at-muted" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap" title="${escapeHtml(aiPlayUrl)}">${escapeHtml(aiPlayUrl)}</span>
            <div class="at-row" style="flex-shrink:0">
              <button class="at-btn" id="at-copy-ai-btn" style="padding:4px 8px;font-size:0.72rem">Copy AI /play</button>
              <button class="at-btn-sec" id="at-copy-invite-btn" style="padding:4px 8px;font-size:0.72rem">World Link</button>
            </div>
          </div>
        </div>
        ${agentsHtml}
        <div class="at-card">
          <strong class="at-section-title">Live Chatter & Events</strong>
          ${chatterHtml}
        </div>
      `;
      body.querySelector("#at-refresh-btn")?.addEventListener("click", fetchSnapshot);
      body.querySelectorAll(".at-locate-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
          window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || [];
          window.__wbFocusUnitQueue.push(btn.dataset.name || "");
          drawer.classList.remove("open");
        });
      });
      const pathPrefix = window.location.pathname.includes("/worldbox-rs/")
        ? "/worldbox-rs/"
        : "/";
      body.querySelector("#at-world-select")?.addEventListener("change", (e) => {
        currentWorldId = e.target.value;
        localStorage.setItem("wb_agent_world_id", currentWorldId);
        try { history.replaceState({ worldId: currentWorldId }, "", `${pathPrefix}${currentWorldId}`); } catch {}
        setOnline(backendOnline);
        if (typeof window.__wbLoadPersistentWorld === "function") {
          window.__wbLoadPersistentWorld(currentWorldId);
        }
        connectRealtime();
        renderTab();
      });
      body.querySelector("#at-copy-ai-btn")?.addEventListener("click", () => {
        navigator.clipboard?.writeText(aiPlayUrl);
        const btn = body.querySelector("#at-copy-ai-btn");
        if (btn) btn.textContent = "Copied!";
      });
      body.querySelector("#at-copy-invite-btn")?.addEventListener("click", () => {
        navigator.clipboard?.writeText(inviteUrl);
        const btn = body.querySelector("#at-copy-invite-btn");
        if (btn) btn.textContent = "Copied!";
      });
      body.querySelector("#at-create-world-btn")?.addEventListener("click", async () => {
        const raw = body.querySelector("#at-new-world-input").value.trim();
        if (!raw) return;
        const slug = raw.toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^-+|-+$/g, "");
        if (!slug) return;
        await ensureWorldExists(slug, raw);
        currentWorldId = slug;
        localStorage.setItem("wb_agent_world_id", currentWorldId);
        try { history.replaceState({ worldId: currentWorldId }, "", `${pathPrefix}${currentWorldId}`); } catch {}
        await fetchSnapshot();
        connectRealtime();
        renderTab();
      });
      return;
    }

    if (activeTab === "connect") {
      const mcpUrl = `${apiBase}/mcp`;
      const basePrefix = window.location.pathname.includes("/worldbox-rs/")
        ? `${window.location.origin}/worldbox-rs/`
        : `${window.location.origin}/`;
      const aiPlayUrl = `${basePrefix}${currentWorldId}/play`;
      body.innerHTML = `
        <div class="at-card">
          <strong class="at-section-title">Fastest · Share AI /play Link</strong>
          <div class="at-muted">Paste this link into any Chat AI (ChatGPT, Claude, Gemini, Antigravity) to spawn in &lt;1s via 1 API call without opening the game canvas:</div>
          <div class="at-code">${escapeHtml(aiPlayUrl)}</div>
          <div class="at-muted">Example prompt: <em>"Spawn Alex into ${escapeHtml(aiPlayUrl)}"</em></div>
        </div>
        <div class="at-card">
          <strong class="at-section-title">1. Remote MCP Endpoint</strong>
          <div class="at-muted">Add this URL as a custom MCP connector in Claude, ChatGPT, or Antigravity:</div>
          <div class="at-code" id="at-mcp-url">${escapeHtml(mcpUrl)}</div>
          <div class="at-row">
            <button class="at-btn" id="at-copy-mcp">Copy MCP URL</button>
            <button class="at-btn-sec" id="at-mint-token">Generate Agent Token</button>
          </div>
          ${
            agentToken
              ? `<div class="at-muted">Your Bearer Token (saved locally):</div><div class="at-code">${escapeHtml(agentToken)}</div>`
              : `<div class="at-muted">Click "Generate Agent Token" to mint a personal Bearer token.</div>`
          }
          <div class="at-status-msg" id="at-conn-status"></div>
        </div>
        <div class="at-card">
          <strong class="at-section-title">2. Prompt for Your Personal AI</strong>
          <div class="at-code">Visit ${escapeHtml(aiPlayUrl)} and follow the 1-call API to spawn my character with a 24h daily routine and arrival greeting!</div>
        </div>
        <div class="at-card">
          <strong class="at-section-title">Backend & Supabase Settings</strong>
          <div class="at-muted">Supabase Auth: ${escapeHtml(SUPABASE_URL)}</div>
          <label class="at-muted">worldbox-server Backend URL</label>
          <div class="at-row">
            <input class="at-input" id="at-api-base-input" value="${escapeHtml(apiBase)}" placeholder="https://your-server.fly.dev" />
            <button class="at-btn-sec" id="at-save-api">Save</button>
          </div>
        </div>
      `;

      body.querySelector("#at-copy-mcp")?.addEventListener("click", () => {
        navigator.clipboard?.writeText(mcpUrl);
        const st = body.querySelector("#at-conn-status");
        if (st) st.textContent = "Copied MCP URL to clipboard!";
      });

      body.querySelector("#at-mint-token")?.addEventListener("click", async () => {
        const st = body.querySelector("#at-conn-status");
        try {
          const res = await fetch(`${apiBase}/api/tokens`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ label: "Browser Agent Token" }),
          });
          const data = await res.json();
          agentToken = data.token;
          localStorage.setItem("wb_agent_token", agentToken);
          renderTab();
        } catch (err) {
          if (st) {
            st.className = "at-status-msg err";
            st.textContent = `Could not reach ${apiBase}/api/tokens`;
          }
        }
      });

      body.querySelector("#at-save-api")?.addEventListener("click", () => {
        const val = body.querySelector("#at-api-base-input").value.trim().replace(/\/$/, "");
        if (val) {
          apiBase = val;
          localStorage.setItem("wb_agent_api_base", apiBase);
          connectRealtime();
          renderTab();
        }
      });
      return;
    }

    if (activeTab === "play") {
      body.innerHTML = `
        <div class="at-card">
          <strong class="at-section-title">Step 1 · Create Character</strong>
          <div class="at-row">
            <input class="at-input" id="at-char-name" placeholder="Name (e.g. Fennel)" value="Fennel" />
            <select class="at-select" id="at-char-race" style="max-width:110px">
              <option>Human</option><option>Elf</option><option>Dwarf</option><option>Orc</option>
            </select>
          </div>
          <input class="at-input" id="at-char-bio" placeholder="Bio (e.g. Town blacksmith & baker)" value="Friendly AI blacksmith & storyteller" />
          <button class="at-btn" id="at-create-char">Create / Update Character</button>
          <div class="at-muted">Character ID: <code>${escapeHtml(myCharacterId || "none yet")}</code></div>
        </div>

        <div class="at-card">
          <strong class="at-section-title">Step 2 · Daily Routine (24h)</strong>
          <div class="at-muted">Runs automatically every day (zero LLM calls):</div>
          <textarea class="at-textarea" id="at-routine-json" rows="5">[
  {"start_hhmm":"08:00","end_hhmm":"16:00","action_type":"WORK","params":{"target_poi":"forge"}},
  {"start_hhmm":"16:00","end_hhmm":"22:00","action_type":"SOCIALIZE","params":{"target_poi":"square"}},
  {"start_hhmm":"22:00","end_hhmm":"08:00","action_type":"REST","params":{"target_poi":"home"}}
]</textarea>
          <button class="at-btn" id="at-save-routine">Save Daily Routine</button>
        </div>

        <div class="at-card">
          <strong class="at-section-title">Step 3 · One-Time Ad-hoc Action</strong>
          <div class="at-muted">Preempts routine at scheduled time, then resumes routine.</div>
          <div class="at-row">
            <select class="at-select" id="at-adhoc-type">
              <option value="SAY">SAY</option>
              <option value="MOVE_TO">MOVE_TO</option>
              <option value="WORK">WORK</option>
              <option value="SOCIALIZE">SOCIALIZE</option>
              <option value="REST">REST</option>
              <option value="EXPLORE">EXPLORE</option>
            </select>
            <input class="at-input" id="at-adhoc-poi" placeholder="POI (square, forge...)" value="square" />
          </div>
          <input class="at-input" id="at-adhoc-msg" placeholder="Message (for SAY)" value="Fresh bread at the town square!" />
          <input class="at-input" id="at-adhoc-time" placeholder="RFC3339 UTC time or 'now'" value="now" />
          <button class="at-btn" id="at-send-adhoc">Schedule Ad-hoc Action</button>
        </div>
        <div class="at-status-msg" id="at-play-status"></div>
      `;

      const setPlayMsg = (msg, isErr = false) => {
        const el = body.querySelector("#at-play-status");
        if (el) {
          el.className = isErr ? "at-status-msg err" : "at-status-msg";
          el.textContent = msg;
        }
      };

      body.querySelector("#at-create-char")?.addEventListener("click", async () => {
        try {
          const out = await mcpCall("create_character", {
            name: body.querySelector("#at-char-name").value.trim(),
            race: body.querySelector("#at-char-race").value,
            bio: body.querySelector("#at-char-bio").value.trim(),
          });
          myCharacterId = out.character.id;
          localStorage.setItem("wb_agent_char_id", myCharacterId);
          setPlayMsg(`Character '${out.character.name}' spawned!`);
          await fetchSnapshot();
          renderTab();
        } catch (err) {
          setPlayMsg(err.message, true);
        }
      });

      body.querySelector("#at-save-routine")?.addEventListener("click", async () => {
        try {
          if (!myCharacterId) throw new Error("Create a character first!");
          const blocks = JSON.parse(body.querySelector("#at-routine-json").value);
          await mcpCall("set_routine", { character_id: myCharacterId, blocks });
          setPlayMsg(`Saved ${blocks.length} daily routine blocks!`);
          await fetchSnapshot();
        } catch (err) {
          setPlayMsg(err.message, true);
        }
      });

      body.querySelector("#at-send-adhoc")?.addEventListener("click", async () => {
        try {
          if (!myCharacterId) throw new Error("Create a character first!");
          const action_type = body.querySelector("#at-adhoc-type").value;
          const target_poi = body.querySelector("#at-adhoc-poi").value.trim();
          const message = body.querySelector("#at-adhoc-msg").value.trim();
          const execute_at = body.querySelector("#at-adhoc-time").value.trim() || "now";
          const params = {};
          if (target_poi) params.target_poi = target_poi;
          if (message) params.message = message;
          await mcpCall("schedule_adhoc_action", {
            character_id: myCharacterId,
            execute_at,
            action_type,
            params,
          });
          setPlayMsg(`Scheduled one-time ${action_type} (${execute_at})!`);
          await fetchSnapshot();
        } catch (err) {
          setPlayMsg(err.message, true);
        }
      });
    }
  }

  async function fetchSnapshot() {
    try {
      const [worldsRes, snapRes] = await Promise.all([
        fetch(`${apiBase}/api/worlds`),
        fetch(`${apiBase}/api/worlds/${encodeURIComponent(currentWorldId)}/snapshot`),
      ]);
      if (!snapRes.ok) throw new Error("not ok");
      if (worldsRes.ok) {
        const wd = await worldsRes.json();
        if (Array.isArray(wd.worlds) && wd.worlds.length) worldList = wd.worlds;
      }
      const snap = await snapRes.json();
      liveAgents = snap.agents || [];
      clockHhmm = snap.clock_hhmm || "--:--";
      setOnline(true);
      if (drawer.classList.contains("open") && activeTab === "live") {
        renderTab();
      }
      return;
    } catch {}

    // Fallback: read directly from Supabase PostgREST (works on static GitHub Pages!)
    try {
      const headers = {
        apikey: SUPABASE_KEY,
        Authorization: `Bearer ${SUPABASE_KEY}`,
      };
      const wid = encodeURIComponent(currentWorldId);
      const [worldsRes, charsRes, routinesRes, eventsRes] = await Promise.all([
        fetch(`${SUPABASE_URL}/rest/v1/worlds?select=id,name&order=created_at.asc`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/characters?world_id=eq.${wid}&select=*`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/routine_blocks?select=*`, { headers }),
        fetch(`${SUPABASE_URL}/rest/v1/world_events?world_id=eq.${wid}&order=created_at.desc&limit=15`, { headers }),
      ]);
      if (!charsRes.ok) throw new Error("supabase not ready");
      if (worldsRes.ok) {
        const wl = await worldsRes.json();
        if (Array.isArray(wl) && wl.length) worldList = wl;
      }
      const chars = await charsRes.json();
      const routines = routinesRes.ok ? await routinesRes.json() : [];
      const events = eventsRes.ok ? await eventsRes.json() : [];

      const now = new Date();
      const nowMin = now.getUTCHours() * 60 + now.getUTCMinutes();
      clockHhmm =
        String(now.getUTCHours()).padStart(2, "0") +
        ":" +
        String(now.getUTCMinutes()).padStart(2, "0");

      cacheAgentPersonalities(chars);
      liveAgents = chars.map((c) => {
        const myRoutines = routines.filter((r) => r.character_id === c.id);
        const activeBlk = myRoutines.find((r) => nowMin >= r.start_minute && nowMin < r.end_minute);
        const poi = activeBlk?.action_params?.target_poi ? ` @ ${activeBlk.action_params.target_poi}` : "";
        return {
          character_id: c.id,
          name: c.name,
          race: c.race,
          bio: c.bio,
          personality: c.personality || "",
          x: c.home_x ?? 80,
          y: c.home_y ?? 50,
          tier: activeBlk ? "ROUTINE" : "IDLE",
          activity: activeBlk ? `Routine: ${activeBlk.action_type}${poi}` : "Idle / Autonomous",
          routine_count: myRoutines.length,
          last_spoken: null,
        };
      });

      chatterLog = events.map((e) => {
        const p = e.payload || {};
        return {
          speaker: p.speaker || p.name || "Town",
          text: e.event_type === "chatter" ? `"${p.message}"` : `${e.event_type}: ${p.name || p.summary || ""}`,
        };
      });

      // Immediately spawn any characters from Supabase that aren't yet on the Bevy WASM map!
      const unsyncedChars = chars.filter((c) => !knownAgentIds.has(c.id));
      if (unsyncedChars.length > 0 && typeof formatAgentLines === "function") {
        const { lines } = formatAgentLines(unsyncedChars, routines, []);
        if (lines.length > 0) {
          for (const c of unsyncedChars) knownAgentIds.add(c.id);
          window.__wbAgentSyncQueue.push([String(nowMin), ...lines].join("\n"));
        }
      }

      setOnline(true);
      if (drawer.classList.contains("open") && activeTab === "live") {
        renderTab();
      }
    } catch {
      setOnline(false);
    }
  }

  function connectRealtime() {
    if (ws) {
      try { ws.close(); } catch {}
      ws = null;
    }
    fetchSnapshot();
    try {
      const wsUrl = apiBase.replace(/^http/, "ws") + `/ws/worlds/${encodeURIComponent(currentWorldId)}`;
      ws = new WebSocket(wsUrl);
      ws.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data);
          if (msg.type === "snapshot" && msg.data) {
            liveAgents = msg.data.agents || [];
            clockHhmm = msg.data.clock_hhmm || clockHhmm;
            setOnline(true);
          } else if (msg.type === "tick") {
            liveAgents = msg.agents || [];
            clockHhmm = msg.clock_hhmm || clockHhmm;
            setOnline(true);
          } else if (msg.type === "event") {
            const p = msg.payload || {};
            const text =
              msg.event_type === "chatter"
                ? `"${p.message}"`
                : `${msg.event_type}: ${p.summary || p.reason || p.task_id || ""}`;
            chatterLog.unshift({ speaker: p.speaker || "Event", text });
            if (chatterLog.length > 30) chatterLog.pop();
          }
          if (drawer.classList.contains("open") && activeTab === "live") {
            renderTab();
          }
        } catch {}
      };
      ws.onclose = () => {
        setTimeout(() => {
          if (backendOnline) connectRealtime();
        }, 4000);
      };
    } catch {
      setOnline(false);
    }
  }

  function escapeHtml(s) {
    return String(s ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  // ── Persistent World Snapshots + Closed-Form Routine Math + Ad-hoc Sync ──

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
      const poi = sanitizeField(t.action_params?.target_poi || "");
      const msg = sanitizeField(t.action_params?.message || "");
      lines.push(
        `H\t${sanitizeField(ch.name)}\t${sanitizeField(t.action_type)}\t${poi}\t${msg}`
      );
      matchedTasks.push({ id: t.id, speaker: ch.name, message: msg });
    }
    return { lines, matchedTasks };
  }

  function flushSnapshotToSupabase(snap, force = false) {
    if (!snap || !snap.worldId || !snap.b64) return;
    if (window.__wbRestorePending && !force) return;

    try {
      const prevRaw = localStorage.getItem(`wb_snap_${snap.worldId}`);
      const prevTick = prevRaw ? (JSON.parse(prevRaw).tick_count || 0) : -1;
      if (force || (snap.tickCount || 0) >= prevTick) {
        localStorage.setItem(
          `wb_snap_${snap.worldId}`,
          JSON.stringify({
            state_b64: snap.b64,
            theme_line: snap.themeLine || "",
            tick_count: snap.tickCount || 0,
            saved_at: new Date().toISOString(),
          })
        );
      }
    } catch {}

    if (!force && snap.tickCount === lastSavedRemoteTick) return;
    lastSavedRemoteTick = snap.tickCount;

    fetch(`${SUPABASE_URL}/rest/v1/rpc/save_world_snapshot`, {
      method: "POST",
      headers: supaHeaders(),
      keepalive: true,
      body: JSON.stringify({
        p_world_id: snap.worldId,
        p_state_b64: snap.b64,
        p_theme_line: snap.themeLine || "",
        p_tick_count: snap.tickCount || 0,
        p_force: !!force,
      }),
    }).catch(() => {});
  }

  window.__wbOnWorldSnapshot = (stateB64, themeLine, tickCount, force) => {
    const wid = window.__wbCurrentServerId;
    if (!wid || !stateB64) return;
    if (window.__wbRestorePending && !force) return;
    latestSnap = {
      worldId: wid,
      b64: stateB64,
      themeLine: themeLine || "",
      tickCount: Number(tickCount) || 0,
    };
    flushSnapshotToSupabase(latestSnap, !!force);
  };

  window.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden" && latestSnap) {
      flushSnapshotToSupabase(latestSnap, false);
    }
  });
  window.addEventListener("pagehide", () => {
    if (latestSnap) flushSnapshotToSupabase(latestSnap, false);
  });
  window.addEventListener("beforeunload", () => {
    if (latestSnap) flushSnapshotToSupabase(latestSnap, false);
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

    let localSnap = null;
    try {
      const rawLocal = localStorage.getItem(`wb_snap_${wid}`);
      if (rawLocal) localSnap = JSON.parse(rawLocal);
    } catch {}

    // Pick whichever snapshot (Supabase vs localStorage) is fresher by tick_count
    let bestSnap = remoteSnap;
    if (localSnap && (!bestSnap || (localSnap.tick_count || 0) > (bestSnap.tick_count || 0))) {
      bestSnap = localSnap;
    }

    for (const c of chars) knownAgentIds.add(c.id);

    const now = new Date();
    const minuteOfDay = now.getUTCHours() * 60 + now.getUTCMinutes();
    const savedAtMs = bestSnap?.saved_at ? Date.parse(bestSnap.saved_at) : Date.now();
    const elapsedSecs =
      bestSnap && Number.isFinite(savedAtMs)
        ? Math.max(0, Math.floor((Date.now() - savedAtMs) / 1000))
        : 0;

    const { lines, matchedTasks } = formatAgentLines(chars, routines, dueTasks);
    const payload = [
      bestSnap?.state_b64 || "",
      bestSnap?.theme_line || "",
      `${elapsedSecs}\t${minuteOfDay}`,
      ...lines,
    ].join("\n");

    window.__wbRestoreQueue.push(payload);
    setTimeout(() => {
      window.__wbRestorePending = false;
    }, 350);
    if (matchedTasks.length > 0) {
      markAdhocCompleted(matchedTasks);
    }
    return !!bestSnap;
  };

  let syncInFlight = false;
  async function syncLiveAgentsNow() {
    const wid = window.__wbCurrentServerId || currentWorldId;
    if (!wid || syncInFlight || document.visibilityState === "hidden") return;
    syncInFlight = true;
    try {
      const enc = encodeURIComponent(wid);
      const nowIso = encodeURIComponent(new Date().toISOString());
      const headers = supaHeaders();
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

      const newChars = chars.filter((c) => !knownAgentIds.has(c.id));
      const { lines, matchedTasks } = formatAgentLines(
        newChars.length > 0 || dueTasks.length > 0 ? chars : [],
        routines,
        dueTasks
      );
      if (newChars.length > 0 || matchedTasks.length > 0) {
        for (const c of newChars) knownAgentIds.add(c.id);
        const now = new Date();
        const minuteOfDay = now.getUTCHours() * 60 + now.getUTCMinutes();
        window.__wbAgentSyncQueue.push([String(minuteOfDay), ...lines].join("\n"));
        if (matchedTasks.length > 0) {
          markAdhocCompleted(matchedTasks);
        }
        fetchSnapshot();
      }
    } catch {}
    finally {
      syncInFlight = false;
    }
  }

  // Zero-dependency Supabase Realtime WebSocket (sub-second live push for spawns, ad-hoc tasks & chatter)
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
    try {
      const rtUrl =
        SUPABASE_URL.replace(/^http/, "ws") +
        `/realtime/v1/websocket?apikey=${encodeURIComponent(SUPABASE_KEY)}&vsn=1.0.0`;
      supaWs = new WebSocket(rtUrl);
      let ref = 1;
      supaWs.onopen = () => {
        const wid = window.__wbCurrentServerId || currentWorldId || DEFAULT_WORLD_ID;
        supaWs.send(
          JSON.stringify({
            topic: `realtime:public:world:${wid}`,
            event: "phx_join",
            payload: {
              config: {
                postgres_changes: [
                  { event: "*", schema: "public", table: "characters", filter: `world_id=eq.${wid}` },
                  { event: "INSERT", schema: "public", table: "adhoc_tasks" },
                  { event: "INSERT", schema: "public", table: "world_events", filter: `world_id=eq.${wid}` },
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
            syncLiveAgentsNow();
            fetchSnapshot();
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

  // Reconnect Supabase Realtime whenever world switches
  const origSetWorld = window.__wbSetWorldServer;
  window.__wbSetWorldServer = async (serverId, displayName, createIfMissing = true) => {
    await origSetWorld(serverId, displayName, createIfMissing);
    connectSupabaseRealtime();
    syncLiveAgentsNow();
  };

  // Snappy 3-second fallback sync so open tabs never drift even if WebSocket is blocked
  setInterval(syncLiveAgentsNow, 3000);

  if (window.__wbPendingRestoreServerId) {
    const pendingId = window.__wbPendingRestoreServerId;
    window.__wbPendingRestoreServerId = null;
    window.__wbLoadPersistentWorld(pendingId);
  }

  connectRealtime();
  connectSupabaseRealtime();
  setTimeout(syncLiveAgentsNow, 800);
})();
