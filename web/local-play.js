// The web version's stand-in for the game server (GitHub Pages, or any page opened with
// ?standalone). The game runs the town itself in the browser (worldbox-game local.rs); this
// answers the page's character requests the way worldbox-server does (sheet.rs, main.rs),
// keeping characters in this browser's localStorage. Nothing is sent anywhere.
(function () {
  const params = new URLSearchParams(window.location.search);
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
      return isTrusted ? `${u.origin}${u.pathname}`.replace(/\/+$/, "") : "";
    } catch {
      return "";
    }
  }
  const SAFE_API_PARAM = parseAllowedApiBase(params.get("api"));
  const STANDALONE = !SAFE_API_PARAM && params.has("standalone");
  if (!STANDALONE) return;

  const BASE = "https://local.worldbox";
  const STORE_KEY = "wb-local-characters";
  window.__wbLocalCmds = window.__wbLocalCmds || [];
  window.__wbLocalWorldQueue = window.__wbLocalWorldQueue || [];
  window.__wbLocalMaps = window.__wbLocalMaps || {};
  window.__wbLocalPortraits = window.__wbLocalPortraits || {};

  const send = (cmd) => window.__wbLocalCmds.push(JSON.stringify(cmd));
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
  const nowIso = () => new Date().toISOString();

  // ── Saved characters: { "<town>": [record, ...] } ──
  function loadAll() {
    try { return JSON.parse(localStorage.getItem(STORE_KEY) || "{}") || {}; } catch { return {}; }
  }
  function saveAll(all) {
    try { localStorage.setItem(STORE_KEY, JSON.stringify(all)); } catch {}
  }
  const charsIn = (town) => loadAll()[town] || [];
  function saveChar(town, rec) {
    const all = loadAll();
    const list = all[town] || [];
    const i = list.findIndex((c) => c.id === rec.id);
    if (i >= 0) list[i] = rec; else list.push(rec);
    all[town] = list;
    saveAll(all);
  }

  // ── The character sheet (worldbox-server sheet.rs) ──
  const ATTRIBUTES = ["strength", "agility", "endurance", "intelligence", "charisma", "luck"];
  const LEAN = {
    Human: [0, 0, 0, 1, 2, 1],
    Elf: [-1, 3, -1, 2, 1, 0],
    Dwarf: [2, -1, 3, 0, -1, 0],
    Orc: [4, 0, 2, -2, -2, 0],
  };
  const RACES = ["Human", "Elf", "Dwarf", "Orc"];
  const raceName = (r) => RACES.find((x) => x.toLowerCase() === String(r || "").trim().toLowerCase()) || "Human";

  function newSheet(id, race) {
    const hex = id.replace(/-/g, "");
    const lean = LEAN[race] || LEAN.Human;
    const attributes = {};
    ATTRIBUTES.forEach((name, i) => {
      const roll = parseInt(hex.slice(i * 2, i * 2 + 2), 16) % 4;
      attributes[name] = Math.max(3, Math.min(20, 10 + lean[i] + roll));
    });
    return { gold: 100, gems: 0, experience: 0, attributes };
  }

  function levelFor(xp) {
    let level = 1;
    let left = Math.max(0, xp | 0);
    while (left >= level * 100) { left -= level * 100; level += 1; }
    return [level, left, level * 100];
  }

  const QUESTS = [
    { id: "wake-up", title: "Wake up", detail: "Connect an AI so your character can start doing things.", goal: ["ai"], xp: 25, coins: 10, gems: 0 },
    { id: "coffee-run", title: "Coffee run", detail: "Stop in at Redwood Coffee.", goal: ["visit", "Redwood Coffee"], xp: 40, coins: 10, gems: 1 },
    { id: "supplies", title: "Stock up", detail: "Visit the General Store.", goal: ["visit", "General Store"], xp: 40, coins: 10, gems: 0 },
    { id: "town-hall", title: "Meet the mayor", detail: "Pay a visit to the Town Hall.", goal: ["visit", "Town Hall"], xp: 50, coins: 15, gems: 1 },
    { id: "bank", title: "Open an account", detail: "Stop by the Pioneer Bank and say hello to Banker Bill.", goal: ["visit", "Pioneer Bank"], xp: 40, coins: 20, gems: 0 },
    { id: "woodcutter", title: "Woodcutter", detail: "Gather 10 wood.", goal: ["wood", 10], xp: 60, coins: 25, gems: 0 },
    { id: "stonemason", title: "Stonemason", detail: "Gather 10 stone.", goal: ["stone", 10], xp: 60, coins: 25, gems: 0 },
    { id: "first-fight", title: "Stand your ground", detail: "Win your first fight.", goal: ["kills", 1], xp: 100, coins: 40, gems: 2 },
    { id: "rising", title: "Rising star", detail: "Reach level 3.", goal: ["level", 3], xp: 0, coins: 100, gems: 5 },
  ];

  function progress(q, sheet, unit, places) {
    const [kind, arg] = q.goal;
    switch (kind) {
      case "ai": return [0, 1];
      case "wood": return [Math.min(unit ? unit.wood : 0, arg), arg];
      case "stone": return [Math.min(unit ? unit.stone : 0, arg), arg];
      case "kills": return [Math.min(unit ? unit.kills : 0, arg), arg];
      case "level": return [Math.min(levelFor(sheet.experience || 0)[0], arg), arg];
      case "visit": {
        if (!unit) return [0, 1];
        const x = Math.floor(Math.max(0, unit.x));
        const y = Math.floor(Math.max(0, unit.y));
        const there = places.some(([n, x0, y0, x1, y1]) =>
          n.toLowerCase() === arg.toLowerCase() && x + 2 >= x0 && x <= x1 + 2 && y + 2 >= y0 && y <= y1 + 2);
        return [there ? 1 : 0, 1];
      }
    }
    return [0, 1];
  }

  function advanceQuests(sheet, unit, places) {
    const finished = [];
    for (;;) {
      const done = sheet.quests_done || {};
      const next = QUESTS.find((q) => !done[q.id] && (([have, need]) => have >= need)(progress(q, sheet, unit, places)));
      if (!next) break;
      sheet.experience = (sheet.experience || 0) + next.xp;
      sheet.gold = (sheet.gold || 0) + next.coins;
      sheet.gems = (sheet.gems || 0) + next.gems;
      sheet.quests_done = Object.assign({}, done, { [next.id]: nowIso() });
      finished.push(next);
    }
    return finished;
  }

  function questTarget(q, unit, places) {
    const [kind, arg] = q.goal;
    if (kind === "visit") {
      const p = places.find(([n]) => n.toLowerCase() === arg.toLowerCase());
      if (!p) return null;
      const [n, x0, y0, x1, y1] = p;
      return { name: n, x: (x0 + x1) / 2 + 0.5, y: y1 + 1, top: y0 };
    }
    if (kind === "wood") return (unit && unit.targets && unit.targets.wood) || null;
    if (kind === "stone") return (unit && unit.targets && unit.targets.stone) || null;
    return null;
  }

  function activeQuest(sheet) {
    const id = sheet.active_quest;
    if (!id || (sheet.quests_done || {})[id]) return null;
    return QUESTS.find((q) => q.id === id) || null;
  }

  // ── What the game says about the world right now ──
  const state = () => window.__wbLocalState || null;
  const currentWorld = () => window.__wbCurrentServerId || "";
  const townOf = (id) => {
    const join = id.lastIndexOf("__");
    if (join <= 0) return id;
    return localStorage.getItem(`wb_way_home:${id}`) || id.slice(0, join);
  };
  // The character's unit, when the world on screen is their town and they're in it.
  function unitOf(town, id) {
    const s = state();
    if (!s || s.world !== town) return null;
    return (s.players || {})[id] || null;
  }
  const placesFor = (town) => {
    const s = state();
    return s && s.world === town ? s.places || [] : [];
  };

  function sheetView(town, rec) {
    const sheet = rec.sheet;
    const unit = unitOf(town, rec.id);
    const places = placesFor(town);
    const [level, into, need] = levelFor(sheet.experience || 0);
    const done = sheet.quests_done || {};
    const quests = QUESTS.map((q) => {
      const when = done[q.id] || null;
      const p = progress(q, sheet, unit, places);
      const [have, needQ] = when ? [p[1], p[1]] : p;
      const view = {
        id: q.id, title: q.title, detail: q.detail, have, need: needQ, done: !!when, done_at: when,
        reward: { xp: q.xp, coins: q.coins, gems: q.gems },
      };
      const t = questTarget(q, unit, places);
      if (t) view.target = t;
      return view;
    });
    const aq = activeQuest(sheet);
    return {
      id: rec.id,
      name: rec.name,
      race: rec.race,
      bio: rec.bio,
      personality: rec.personality,
      created_at: rec.created_at,
      gold: sheet.gold || 0,
      gems: sheet.gems || 0,
      experience: sheet.experience || 0,
      level,
      level_progress: into,
      level_needs: need,
      attributes: sheet.attributes || {},
      stats: unit ? unit.stats : null,
      inventory: unit ? unit.inventory : null,
      quests,
      active_quest: aq ? aq.id : null,
      portrait_at: rec.portrait_at || null,
      portrait_url: rec.portrait_url || "",
      in_world: !!unit,
      ai_connected: false,
      ai_online: false,
      ai_last_seen_secs: null,
    };
  }

  // A sheet read finishes any quests done since last time and pays them (as the server does),
  // and takes the first snapshot for the bar's picture once the character is in the world.
  function readSheet(town, rec) {
    const unit = unitOf(town, rec.id);
    const finished = advanceQuests(rec.sheet, unit, placesFor(town));
    if (finished.length) saveChar(town, rec);
    if (!rec.portrait_url && unit) requestPortrait(town, rec);
    return sheetView(town, rec);
  }

  // ── Pictures the game draws on request ──
  const portraitWaits = new Set();
  async function takePortrait(town, rec) {
    if (portraitWaits.has(rec.id)) return null;
    portraitWaits.add(rec.id);
    try {
      delete window.__wbLocalPortraits[rec.id];
      send({ op: "portrait", id: rec.id, name: rec.name });
      for (let i = 0; i < 100; i++) {
        await sleep(50);
        const url = window.__wbLocalPortraits[rec.id];
        if (url !== undefined) {
          if (!url) return null;
          const fresh = charsIn(town).find((c) => c.id === rec.id) || rec;
          fresh.portrait_url = url;
          fresh.portrait_at = nowIso();
          saveChar(town, fresh);
          return fresh.portrait_at;
        }
      }
      return null;
    } finally {
      portraitWaits.delete(rec.id);
    }
  }
  const requestPortrait = (town, rec) => { takePortrait(town, rec); };

  const mapWaits = new Map();
  window.__wbLocalMap = (id) => {
    if (window.__wbLocalMaps[id]) return Promise.resolve(window.__wbLocalMaps[id]);
    if (mapWaits.has(id)) return mapWaits.get(id);
    const p = (async () => {
      for (let tries = 0; tries < 400; tries++) {
        if (tries % 20 === 0 || (window.__wbLocalMapsBusy || {})[id]) {
          if (window.__wbLocalMapsBusy) delete window.__wbLocalMapsBusy[id];
          send({ op: "map", world: id });
        }
        await sleep(50);
        if (window.__wbLocalMaps[id] !== undefined) return window.__wbLocalMaps[id];
      }
      return "";
    })().finally(() => mapWaits.delete(id));
    mapWaits.set(id, p);
    return p;
  };

  // ── Keep the town's characters standing in it ──
  const spawnAsked = new Map();
  window.__wbOnLocalState = () => {
    const s = state();
    if (!s || !s.world || s.world.includes("__")) return;
    const placed = s.players || {};
    charsIn(s.world).forEach((rec, n) => {
      if (placed[rec.id]) return;
      const key = `${s.world}:${s.seed}:${rec.id}`;
      const at = spawnAsked.get(key) || 0;
      if (Date.now() - at < 3000) return;
      spawnAsked.set(key, Date.now());
      send({ op: "spawn", world: s.world, id: rec.id, name: rec.name, race: rec.race, bio: rec.bio || "", n });
    });
    // The start screen's backdrop is the town's map.
    const bg = document.querySelector("#pc-start .bg");
    if (bg && !bg.style.backgroundImage.includes("data:")) {
      window.__wbLocalMap(townOf(currentWorld())).then((url) => {
        if (url) bg.style.backgroundImage = `url('${url}')`;
      });
    }
  };

  // ── The requests ──
  const json = (body, status = 200) =>
    new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });
  const text = (body, status = 400) => new Response(body, { status, headers: { "Content-Type": "text/plain" } });
  const talk = new Map();

  async function handle(method, url, body) {
    const path = url.pathname;
    let m;
    if (path === "/api/worlds" && method === "POST") return json({ ok: true });
    if (path === "/api/health") return json({ ok: true });
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/my-characters\/?$/))) {
      const town = decodeURIComponent(m[1]);
      if (method === "POST") {
        const name = String(body.name || "").trim().slice(0, 32);
        if (!name) return text("Give your character a name.");
        const s = state();
        const taken = charsIn(town).some((c) => c.name.toLowerCase() === name.toLowerCase()) ||
          (s && s.world === town && (s.names || []).some((n) => n.toLowerCase() === name.toLowerCase()));
        if (taken) return text(`Someone called ${name} is already in this world; pick another name.`);
        const id = crypto.randomUUID();
        const race = raceName(body.race);
        const rec = {
          id, name, race,
          bio: String(body.bio || "").slice(0, 240),
          personality: String(body.personality || "").slice(0, 240),
          created_at: nowIso(),
          sheet: newSheet(id, race),
        };
        saveChar(town, rec);
        window.__wbOnLocalState();
        return json({ character: sheetView(town, rec), token: "local" });
      }
      const list = charsIn(town).sort((a, b) => String(a.created_at).localeCompare(String(b.created_at)));
      return json({ world_id: town, characters: list.map((r) => readSheet(town, r)) });
    }
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/my-characters\/([^/]+)(\/[a-z.]+)?$/))) {
      const town = decodeURIComponent(m[1]);
      const id = decodeURIComponent(m[2]);
      const rest = m[3] || "";
      const rec = charsIn(town).find((c) => c.id === id);
      if (!rec) return text("No such character", 404);
      if (!rest) return json({ character: readSheet(town, rec) });
      if (rest === "/quest" && method === "POST") {
        const q = body.quest ? QUESTS.find((x) => x.id === body.quest) : null;
        if (body.quest && !q) return text("No such quest");
        if (q && (rec.sheet.quests_done || {})[q.id]) return text("That quest is already done");
        if (q) rec.sheet.active_quest = q.id; else delete rec.sheet.active_quest;
        saveChar(town, rec);
        return json({ active_quest: q ? q.id : null });
      }
      if (rest === "/portrait.png" && method === "POST") {
        if (!unitOf(town, id)) return text(`${rec.name} isn't in the world right now.`);
        const at = await takePortrait(town, rec);
        if (!at) return text("Couldn't take the snapshot");
        return json({ portrait_at: at });
      }
      if (rest === "/talk") {
        const lines = talk.get(id) || [];
        if (method === "POST") {
          const t = String(body.text || "").trim().slice(0, 1000);
          if (!t) return text("Type something first");
          const msg = { id: crypto.randomUUID(), character_id: id, from: "you", text: t, created_at: nowIso(), seen: false };
          lines.push(msg);
          talk.set(id, lines);
          return json({ message: msg });
        }
        const key = `${lines.length}:none`;
        if (url.searchParams.get("known") === key) {
          await sleep(Math.min(25, Number(url.searchParams.get("wait") || 0)) * 1000);
        }
        return json({ messages: lines, ai: { listening: false, last_seen_secs: null }, key });
      }
    }
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/map\.png$/))) {
      const url2 = await window.__wbLocalMap(decodeURIComponent(m[1]));
      if (!url2) return text("No map", 404);
      return fetch(url2);
    }
    if (path === "/api/ways") {
      return realFetch(new URL("ways.json", document.baseURI).href);
    }
    return text("Not available in the web version", 404);
  }

  const realFetch = window.fetch.bind(window);
  window.fetch = async (input, init) => {
    const raw = typeof input === "string" ? input : input && input.url;
    if (raw && raw.startsWith(BASE)) {
      const url = new URL(raw);
      const method = String((init && init.method) || (input && input.method) || "GET").toUpperCase();
      let body = {};
      try { if (init && init.body) body = JSON.parse(init.body); } catch {}
      try {
        return await handle(method, url, body);
      } catch (e) {
        return text(String((e && e.message) || e), 500);
      }
    }
    return realFetch(input, init);
  };
})();
