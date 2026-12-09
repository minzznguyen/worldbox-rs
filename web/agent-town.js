// WorldBox Live Persistence, Realtime Agent Sync, Personality Cache & Beginner "Spawn your agent here" CTA
(function () {
  const SUPABASE_URL = "https://xkbhexrteplnywparwys.supabase.co";
  const SUPABASE_KEY = "sb_publishable_-8xukKbeX7bd-47Rivv-hw_S-g0iQe-";
  const DEFAULT_WORLD_ID = "agent-city";

  const params = new URLSearchParams(window.location.search);
  let currentWorldId = (
    window.__wbCurrentServerId ||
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

  window.__wbRestoreQueue = window.__wbRestoreQueue || [];
  window.__wbAgentSyncQueue = window.__wbAgentSyncQueue || [];
  window.__wbAgentPersonalities = window.__wbAgentPersonalities || {};
  window.__wbFlushSnapshotRequested = false;

  let latestSnap = null;
  let knownAgentIds = new Set();
  let completedTaskIds = new Set();
  let lastSavedRemoteTick = -1;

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

  function getAiPlayUrl() {
    const wid = window.__wbCurrentServerId || currentWorldId || DEFAULT_WORLD_ID;
    const basePrefix = window.location.pathname.includes("/worldbox-rs/")
      ? `${window.location.origin}/worldbox-rs/`
      : `${window.location.origin}/`;
    return `${basePrefix}${wid}/play`;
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
    #at-spawn-cta {
      position: fixed;
      top: 10px;
      right: 10px;
      width: 174px;
      height: 30px;
      z-index: 46;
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
      justify-content: center;
      gap: 5px;
      box-shadow: 0 0 18px rgba(16, 185, 129, 0.38);
      transition: transform 120ms ease, filter 140ms ease, box-shadow 140ms ease;
    }
    #at-spawn-cta:hover {
      filter: brightness(1.08);
      box-shadow: 0 0 24px rgba(16, 185, 129, 0.58);
      transform: translateY(-0.5px);
    }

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
      padding: 6px 12px;
      font-weight: 500;
      font-size: 0.75rem;
      cursor: pointer;
      transition: background 120ms ease, border-color 120ms ease;
    }
    .at-btn-sec:hover { background: #27272a; border-color: #3f3f46; }
    .at-muted { color: #a1a1aa; font-size: 0.74rem; line-height: 1.45; }
  `;
  document.head.appendChild(style);

  const spawnCta = document.createElement("button");
  spawnCta.id = "at-spawn-cta";
  spawnCta.innerHTML = `<span>+ Spawn your agent here</span>`;
  document.body.appendChild(spawnCta);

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

        <div style="display:flex;justify-content:flex-end;gap:8px">
          <a class="at-btn-sec" href="${escapeHtml(playUrl)}" target="_blank" rel="noopener" style="text-decoration:none">Open /play Portal</a>
          <button class="at-btn" id="at-modal-done">Done</button>
        </div>
      </div>
    `;
    spawnModal.querySelector("#at-modal-close")?.addEventListener("click", () => spawnModal.classList.remove("open"));
    spawnModal.querySelector("#at-modal-done")?.addEventListener("click", () => spawnModal.classList.remove("open"));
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
    const wid = window.__wbCurrentServerId || currentWorldId;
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
    if (createIfMissing) {
      await ensureWorldExists(clean, displayName);
    }
    connectSupabaseRealtime();
    syncLiveAgentsNow();
  };

  setInterval(syncLiveAgentsNow, 3000);

  if (window.__wbPendingRestoreServerId) {
    const pendingId = window.__wbPendingRestoreServerId;
    window.__wbPendingRestoreServerId = null;
    window.__wbLoadPersistentWorld(pendingId);
  }

  connectSupabaseRealtime();
  setTimeout(syncLiveAgentsNow, 800);
})();
