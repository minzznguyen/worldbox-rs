// The web version's stand-in for the game server (any page opened with ?standalone, or a
// site published with window.__wbServerFree set). The game runs the town itself in the browser (worldbox-game local.rs); this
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
  const STANDALONE = !SAFE_API_PARAM && (params.has("standalone") || window.__wbServerFree === true);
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

  // As sheet.rs. What's said in the main one, and where, the game knows (village/quest.rs).
  const QUESTS = [{ id: "missing-dog", main: true, title: "The Missing Dog", detail: "Find out what's been going on in this town.", goal: ["story", 5], xp: 100, coins: 40, gems: 0 },
    { id: "meet-the-neighbors", main: false, title: "Meet the Neighbors", detail: "Say hello to everybody who lives in town.", goal: ["greet", 21], xp: 200, coins: 100, gems: 0 }];

  // (`journal` is who they've met: their unit's, or what's kept of it while they're off screen.)
  function progress(q, sheet, unit, places, journal) {
    const [kind, arg] = q.goal;
    switch (kind) {
      case "ai": return [0, 1];
      case "wood": return [Math.min(unit ? unit.wood : 0, arg), arg];
      case "stone": return [Math.min(unit ? unit.stone : 0, arg), arg];
      case "kills": return [Math.min(unit ? unit.kills : 0, arg), arg];
      case "story": return [Math.min((sheet.story || {})[q.id] || 0, arg), arg];
      case "greet": return [Math.min((((unit && unit.journal) || journal || {}).met || []).length, arg), arg];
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

  function advanceQuests(sheet, unit, places, journal) {
    const finished = [];
    for (;;) {
      const done = sheet.quests_done || {};
      const next = QUESTS.find((q) => !done[q.id] && (([have, need]) => have >= need)(progress(q, sheet, unit, places, journal)));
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
    // (Whoever's following no other follows the main one.)
    const id = sheet.active_quest || "missing-dog";
    if ((sheet.quests_done || {})[id]) return null;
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
  // A place on the map's world (the server's sheet.rs `world_of`), where a character may be instead
  // of in town: `rec.at` says so, and `rec.place` what it's called.
  const areaWorld = (town, slug) => (slug ? `${town.slice(0, 48 - 2 - slug.length)}__${slug}` : town);
  const slugOf = (world) => (world && world.lastIndexOf("__") > 0 ? world.slice(world.lastIndexOf("__") + 2) : "");
  const atOf = (town, rec) => ({
    world: rec.at || town, away: !!rec.at, place: rec.at ? rec.place || "River Bend" : null,
    slug: slugOf(rec.at) || null, outdoors: !!rec.at && slugOf(rec.at) !== "river-bend",
  });
  // The character's unit, when the world on screen is the one they're in.
  function unitOf(town, id) {
    const s = state();
    if (!s || !s.world || townOf(s.world) !== town) return null;
    return (s.players || {})[id] || null;
  }
  const placesFor = (town) => {
    const s = state();
    return s && s.world === town ? s.places || [] : [];
  };

  // How they stand with the casinos, for when they aren't on screen.
  function tableOf(sheet) {
    const t = sheet.casino || {};
    const up = (k) => (t[k] ? (t[k].back || 0) - (t[k].bet || 0) : 0);
    return { in_casino: null, hand: t.hand || null, last: t.last || null, rounds: t.rounds || 0, up: { coins: up("coins"), gems: up("gems") } };
  }

  // Friends (as friends_view.rs). Everybody there is here was made in this browser, by the one person,
  // so nobody has to wait for an answer.
  function friendsOf(town, rec) {
    const mine = (rec.sheet.friends || {}).added || {};
    const out = { friends: [], asks: [], sent: [], others: [], more: 0 };
    for (const c of charsIn(town)) {
      if (c.id === rec.id) continue;
      const v = { id: c.id, name: c.name, race: c.race, ai_online: false, portrait_url: c.portrait_url || "" };
      if (mine[c.id]) out.friends.push(Object.assign(v, { since: mine[c.id], where: c.at ? c.place || "River Bend" : "Town" })); else out.others.push(v);
    }
    return out;
  }
  function doFriends(town, id, what, who) {
    const all = charsIn(town), rec = all.find((c) => c.id === id);
    const want = String(who || "").trim().toLowerCase();
    const added = (c) => (c.sheet.friends = Object.assign({ added: {} }, c.sheet.friends)).added;
    const mine = added(rec);
    if (what === "list") {
      const names = all.filter((c) => mine[c.id]).map((c) => c.name);
      return { text: names.length ? `${rec.name} is friends with ${names.join(", ")}.` : `${rec.name} hasn't made any friends yet.`, friends: friendsOf(town, rec) };
    }
    const them = all.find((c) => c.id !== id && (c.id === who || c.name.toLowerCase() === want));
    if (!them) return { error: what === "accept" || what === "decline" ? `Nobody's asked ${rec.name} to be friends.` : "" };
    const already = !!mine[them.id];
    if (what === "add" || what === "accept") {
      if (already) return { error: `${rec.name} and ${them.name} are friends already.` };
      mine[them.id] = nowIso();
      added(them)[id] = mine[them.id];
    } else {
      if (!already) return { error: `${rec.name} and ${them.name} aren't friends.` };
      delete mine[them.id];
      delete added(them)[id];
    }
    saveChar(town, rec);
    saveChar(town, them);
    return { text: what === "remove" || what === "decline" ? `${rec.name} and ${them.name} aren't friends any more.` : `${rec.name} and ${them.name} are friends now.`, friends: friendsOf(town, rec) };
  }

  const stories = new Map();
  function sheetView(town, rec) {
    const sheet = rec.sheet;
    const unit = unitOf(town, rec.id);
    const places = placesFor(town);
    const [level, into, need] = levelFor(sheet.experience || 0);
    const done = sheet.quests_done || {};
    const quests = QUESTS.map((q) => {
      const when = done[q.id] || null;
      const p = progress(q, sheet, unit, places, rec.journal);
      const [have, needQ] = when ? [p[1], p[1]] : p;
      const view = {
        id: q.id, main: !!q.main, title: q.title, detail: q.detail, have, need: needQ, done: !!when, done_at: when,
        reward: { xp: q.xp, coins: q.coins, gems: q.gems },
      };
      const t = questTarget(q, unit, places);
      if (t) view.target = t;
      // (How the main one stands, the game says while they're on screen.)
      if (q.goal[0] === "story") { if (unit && unit.story) stories.set(rec.id, unit.story); Object.assign(view, stories.get(rec.id) || {}); }
      return view;
    }).filter((q) => !["missing-dog", "meet-the-neighbors"].includes(q.id) || !unit || unit.story);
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
      bar: unit ? unit.bar : null,
      shop: unit ? unit.shop : null,
      bank: unit ? unit.bank : null,
      casino: unit ? unit.casino : tableOf(sheet),
      cars: unit ? unit.cars : rec.cars || null,
      grocer: unit ? unit.grocer : null,
      auction: unit ? unit.auction : null,
      land: unit ? unit.land : null,
      home: unit ? unit.home : null,
      storage: unit ? unit.storage : null,
      pets: unit ? unit.pets : rec.pets || null,
      journal: unit ? unit.journal : rec.journal || null,
      friends: friendsOf(town, rec),
      auction_word: words.get(rec.id) || null,
      journey_word: journeyWords.get(rec.id) || null,
      on_the_way: unit ? unit.on_the_way : null,
      sitting: unit ? unit.sitting : null,
      at: atOf(town, rec),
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

  const hpOf = (unit) => (unit && unit.stats && typeof unit.stats.hp === "number" ? unit.stats.hp : null);

  // A sheet read finishes any quests done since last time and pays them (as the server does),
  // and takes the first snapshot for the bar's picture once the character is in the world.
  function readSheet(town, rec) {
    const unit = unitOf(town, rec.id);
    const finished = advanceQuests(rec.sheet, unit, placesFor(town), rec.journal);
    // What's been drunk and carried, held and worn is kept too, for when the page is reloaded.
    const bar = unit && unit.bar;
    const barChanged = bar && (bar.drinks || bar.carrying.length || rec.bar) && JSON.stringify(bar) !== JSON.stringify(rec.bar);
    if (barChanged) rec.bar = bar;
    const shop = unit && unit.shop;
    const shopChanged = shop && (shop.owned.length || rec.shop) && JSON.stringify(shop) !== JSON.stringify(rec.shop);
    if (shopChanged) rec.shop = shop;
    const cars = unit && unit.cars;
    const carsChanged = cars && (cars.owned.length || rec.cars) && JSON.stringify(cars) !== JSON.stringify(rec.cars);
    if (carsChanged) rec.cars = cars;
    // (Somebody's met just by coming up to them, so it fills up by itself.)
    const journal = unit && unit.journal;
    const journalChanged = journal && ((journal.met || []).length || rec.journal) && JSON.stringify(journal) !== JSON.stringify(rec.journal);
    if (journalChanged) rec.journal = journal;
    const hp = hpOf(unit);
    const hpChanged = hp != null && hp !== rec.hp && !(rec.hp == null && hp >= unit.stats.max_hp);
    if (hpChanged) rec.hp = hp;
    const grocer = unit && unit.grocer;
    const grocerChanged = grocer && (grocer.carrying.length || rec.grocer) && JSON.stringify(grocer) !== JSON.stringify(rec.grocer);
    if (grocerChanged) rec.grocer = grocer;
    const things = unit && unit.things;
    const thingsChanged = things && (things.length || rec.things) && JSON.stringify(things) !== JSON.stringify(rec.things);
    if (thingsChanged) rec.things = things;
    // (And where they are, and are off to: they're there still when the page is opened again.)
    const whereChanged = unit && unit.pos && JSON.stringify([unit.pos, unit.trip]) !== JSON.stringify([rec.pos, rec.trip]);
    if (whereChanged) { rec.pos = unit.pos; rec.trip = unit.trip; }
    if (finished.length || whereChanged || hpChanged || barChanged || shopChanged || carsChanged || journalChanged || grocerChanged || thingsChanged) saveChar(town, rec);
    // (Something's sold, or been won, or a bid's come back: the Auction House hands it over.)
    if (unit && unit.owed && !settling.has(rec.id)) {
      settling.add(rec.id);
      askBar({ op: "settle", id: rec.id, town }, town, rec).catch(() => {}).finally(() => settling.delete(rec.id));
    }
    // (Rent's due from somebody who's somewhere else on the map: it's taken all the same.)
    const s = state();
    if (!unit && s && s.owed_away && townOf(s.world) === town && !settling.has(rec.id) && !(Date.now() - (askedAway.get(rec.id) || 0) < 10000)) {
      settling.add(rec.id);
      askedAway.set(rec.id, Date.now());
      askBar({ op: "settle", id: rec.id, town }, town, rec).catch(() => {}).finally(() => settling.delete(rec.id));
    }
    if (!rec.portrait_url && unit) requestPortrait(town, rec);
    return sheetView(town, rec);
  }

  // ── The Auction House, which the game runs and this browser keeps ──
  const HOUSE_KEY = (town) => `wb-local-auction:${town}`;
  const settling = new Set(), askedAway = new Map(), words = new Map(), journeyWords = new Map();
  function keepHouse(town, house) {
    if (typeof house === "string" && house) { try { localStorage.setItem(HOUSE_KEY(town), house); } catch {} }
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
    if (!s || !s.world) return;
    const placed = s.players || {}, town = townOf(s.world);
    const house = window.__wbLocalHouse || {};
    if (house[town]) { keepHouse(town, house[town]); delete house[town]; }
    for (const [id, unit] of Object.entries(placed)) onTheirWay(town, id, unit);
    charsIn(town).forEach((rec, n) => {
      if (placed[rec.id] || atOf(town, rec).world !== s.world) return;
      const key = `${s.world}:${s.seed}:${rec.id}`;
      const at = spawnAsked.get(key) || 0;
      if (Date.now() - at < 3000) return;
      spawnAsked.set(key, Date.now());
      send({ op: "spawn", world: s.world, id: rec.id, name: rec.name, race: rec.race, bio: rec.bio || "", n, hp: rec.hp, bar: rec.bar || null, shop: rec.shop || null, cars: rec.cars || null, pets: rec.pets || null, journal: rec.journal || null, grocer: rec.grocer || null, things: rec.things || null, house: localStorage.getItem(HOUSE_KEY(town)) || "", bank: rec.sheet.bank || null, casino: rec.sheet.casino || null, told: rec.sheet.story || null, look: rec.sheet.look || null, kept: rec.sheet.home || null, from: typeof rec.from === "string" ? rec.from : undefined, put: typeof rec.put === "string" ? rec.put : undefined, pos: rec.pos || null, trip: rec.trip || null });
    });
    // The start screen's backdrop is the town's map.
    const bg = document.querySelector("#pc-start .bg");
    if (bg && !bg.style.backgroundImage.includes("data:")) {
      window.__wbLocalMap(townOf(currentWorld())).then((url) => {
        if (url) bg.style.backgroundImage = `url('${url}')`;
      });
    }
  };

  // ── The bar, the gun shop, the bank and the casinos (worldbox-server bar_view.rs, shop_view.rs,
  // bank_view.rs, car_view.rs, casino_view.rs): the game does it, the coins, gems and accounts are kept here ──
  let barAsks = 0;
  let till = Promise.resolve();
  async function askGame(cmd, key) {
    window.__wbLocalBar = window.__wbLocalBar || {};
    send(Object.assign({ ask: key }, cmd));
    // (Looking into something in another place on the map, it has that to build first.)
    for (let i = 0; i < 600; i++) {
      await sleep(30);
      const got = window.__wbLocalBar[key];
      if (got !== undefined) {
        if (!["menu", "stock", "cars", "casino", "groceries"].includes(key)) delete window.__wbLocalBar[key];
        return JSON.parse(got);
      }
    }
    throw new Error("The bar isn't answering");
  }
  // Puts the world a character's in on screen, and waits for them to be in it.
  async function onScreen(town, rec) {
    const { world, away, place } = atOf(town, rec);
    if (away) localStorage.setItem(`wb_way_home:${world}`, town);
    if (window.__wbGoToWorld) window.__wbGoToWorld(world, away ? `${place} (${town})` : town);
    for (let i = 0; i < 300; i++) {
      const s = state();
      if (s && s.world === world && (s.players || {})[rec.id]) return;
      await sleep(50);
    }
    throw new Error("The road's shut");
  }
  // Has a character in another place on the map (or back in town, with no slug), with what they have
  // on them: in by the road from where they were, as they've come to the end of it, or straight
  // down at `put`, if they've fast travelled.
  async function moveTo(town, id, slug, place, put) {
    const unit = unitOf(town, id), rec = charsIn(town).find((c) => c.id === id);
    if (unit) { rec.hp = hpOf(unit); rec.bar = unit.bar; rec.shop = unit.shop; rec.cars = unit.cars; rec.pets = unit.pets; rec.journal = unit.journal; rec.grocer = unit.grocer; rec.things = unit.things; }
    if (typeof put === "string") { rec.put = put; rec.trip = null; } else { rec.from = slugOf(rec.at); rec.trip = unit ? unit.trip : rec.trip; }
    delete rec.pos;
    if (slug) { rec.at = areaWorld(town, slug); rec.place = place; } else { delete rec.at; delete rec.place; }
    saveChar(town, rec);
    await onScreen(town, rec);
    const fresh = charsIn(town).find((c) => c.id === id) || rec;
    delete fresh.from;
    delete fresh.put;
    saveChar(town, fresh);
    (window.__wbFocusUnitQueue = window.__wbFocusUnitQueue || []).push(`${rec.name}@at:${atOf(town, fresh).world}`);
  }
  // Somebody on their way somewhere: on into the next place, once they've come to the road out, and
  // what they went for, once they're there.
  const moving = new Set(), heard = new Set();
  function onTheirWay(town, id, unit) {
    if (unit.crossing && !moving.has(id)) {
      moving.add(id);
      const { slug, place } = unit.crossing;
      till = till.then(() => moveTo(town, id, slug, place)).catch(() => {}).finally(() => moving.delete(id));
    }
    const key = unit.came && `${id}:${unit.came.at}`;
    if (key && !heard.has(key)) {
      heard.add(key);
      gotThere(town, id, unit.came);
    }
  }
  async function gotThere(town, id, came) {
    const said = came.text ? [came.text] : [];
    for (const errand of came.errands || []) {
      const got = await askBar(Object.assign({}, errand, { id, arrived: true }), town, { id }).catch(() => ({}));
      const line = got.text || got.error;
      if (line && !said.includes(line)) said.push(line);
    }
    if (!said.length) return;
    journeyWords.set(id, { at: Date.now(), text: said.join(" "), look: !!came.look });
    const lines = talk.get(id) || [];
    lines.push({ id: crypto.randomUUID(), character_id: id, from: "agent", text: said.join(" "), created_at: nowIso(), seen: false });
    talk.set(id, lines);
  }
  // One at a time, so the same coins can't be spent twice.
  function askBar(cmd, town, rec) {
    const turn = till.then(async () => {
      const before = charsIn(town).find((c) => c.id === rec.id) || rec;
      // (They can only do things while where they are is on screen.)
      if (!unitOf(town, rec.id) && cmd.op !== "settle") await onScreen(town, before);
      const got = await askGame(Object.assign({
        name: before.name, gold: before.sheet.gold || 0, gems: before.sheet.gems || 0, bank: before.sheet.bank || null, casino: before.sheet.casino || null, kept: before.sheet.home || null, told: before.sheet.story || null, look: before.sheet.look || null,
        seed: crypto.getRandomValues(new Uint32Array(1))[0] * 1048576 + (crypto.getRandomValues(new Uint32Array(1))[0] >>> 12),
      }, cmd), `ask${++barAsks}`);
      if (typeof got.jump === "string") await moveTo(town, rec.id, got.jump, got.place, got.put || "");
      if (got.bar || got.settled) {
        const fresh = charsIn(town).find((c) => c.id === rec.id) || rec;
        fresh.sheet.gold = (fresh.sheet.gold || 0) - (got.cost || 0);
        if (got.bar) fresh.bar = got.bar;
        if (got.shop) fresh.shop = got.shop;
        if (got.cars) fresh.cars = got.cars;
        if (got.pets) fresh.pets = got.pets;
        if (got.journal) fresh.journal = got.journal;
        if (got.grocer) fresh.grocer = got.grocer;
        if (got.things) fresh.things = got.things;
        // (What's up at the Auction House is saved along with the coins it's about.)
        keepHouse(town, got.house);
        (got.notes || []).forEach((note) => {
          words.set(rec.id, { at: Date.now(), text: `${note.from.replace(/^the /, "")}: ${note.text}` });
          const lines = talk.get(rec.id) || [];
          lines.push({ id: crypto.randomUUID(), character_id: rec.id, from: "agent", text: `Word from ${note.from}: ${note.text}`, created_at: nowIso(), seen: false });
          talk.set(rec.id, lines);
        });
        if (typeof got.gems === "number") fresh.sheet.gems = got.gems;
        if (got.tables && (got.tables.rounds || got.tables.hand)) fresh.sheet.casino = got.tables;
        if (got.books && (got.books.open || fresh.sheet.bank)) fresh.sheet.bank = got.books;
        // (What's in their safe and chest.)
        if (Array.isArray(got.kept) && (got.kept.length || fresh.sheet.home)) fresh.sheet.home = got.kept;
        const relooked = "look" in got && JSON.stringify(got.look || null) !== JSON.stringify(fresh.sheet.look || null);
        if (relooked) { if (got.look) fresh.sheet.look = got.look; else delete fresh.sheet.look; }
        if (got.told && (Object.keys(got.told).length || fresh.sheet.story)) fresh.sheet.story = got.told;
        saveChar(town, fresh);
        got.gold = fresh.sheet.gold;
        got.gems = fresh.sheet.gems || 0;
        got.at = atOf(town, fresh);
        // (A new skin's a new picture in the bar.)
        if (relooked && (got.portrait_at = await takePortrait(town, fresh))) got.portrait_url = (charsIn(town).find((c) => c.id === rec.id) || fresh).portrait_url;
      }
      return got;
    });
    till = turn.catch(() => {});
    return turn;
  }
  const barMenu = () => ((window.__wbLocalBar || {}).menu ? Promise.resolve(JSON.parse(window.__wbLocalBar.menu)) : askGame({ op: "bar_menu" }, "menu"));

  const gunStock = () => ((window.__wbLocalBar || {}).stock ? Promise.resolve(JSON.parse(window.__wbLocalBar.stock)) : askGame({ op: "gun_shop" }, "stock"));

  const petStock = () => ((window.__wbLocalBar || {}).pets ? Promise.resolve(JSON.parse(window.__wbLocalBar.pets)) : askGame({ op: "pet_shop" }, "pets"));
  const carStock = () => ((window.__wbLocalBar || {}).cars ? Promise.resolve(JSON.parse(window.__wbLocalBar.cars)) : askGame({ op: "car_lot" }, "cars"));

  const groceries = () => ((window.__wbLocalBar || {}).groceries ? Promise.resolve(JSON.parse(window.__wbLocalBar.groceries)) : askGame({ op: "groceries" }, "groceries"));

  const casinoGames = () => ((window.__wbLocalBar || {}).casino ? Promise.resolve(JSON.parse(window.__wbLocalBar.casino)) : askGame({ op: "casino_games" }, "casino"));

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
    if (path === "/api/bar-menu") return json({ menu: await barMenu() });
    if (path === "/api/casino") return json(await casinoGames());
    if (path === "/api/pets") return json({ stock: await petStock() });
    if (path === "/api/cars") return json({ stock: await carStock() });
    if (path === "/api/groceries") return json({ stock: await groceries() });
    if (/^\/api\/worlds\/[^/]+\/auction$/.test(path)) return json(await askGame({ op: "auction_board", id: url.searchParams.get("for") || "" }, `board${++barAsks}`));
    if (/^\/api\/worlds\/[^/]+\/land$/.test(path)) return json(await askGame({ op: "land_board", id: url.searchParams.get("for") || "" }, `board${++barAsks}`));
    if (path === "/api/land/house") {
      const n = (k) => Number(url.searchParams.get(k)) || 0;
      return json(await askGame({ op: "house_picture", plan: n("plan"), wall: n("wall"), roof: n("roof") }, `house${++barAsks}`));
    }
    if (path === "/api/gun-shop") return json({ stock: await gunStock() });
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/my-characters\/?$/))) {
      const town = townOf(decodeURIComponent(m[1]));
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
      const town = townOf(decodeURIComponent(m[1]));
      const id = decodeURIComponent(m[2]);
      const rest = m[3] || "";
      const rec = charsIn(town).find((c) => c.id === id);
      if (!rec) return text("No such character", 404);
      if (!rest) return json({ character: readSheet(town, rec) });
      if (rest === "/quest" && method === "POST") {
        const q = body.quest ? QUESTS.find((x) => x.id === body.quest) : null;
        if (body.quest && !q) return text("No such quest");
        if (q && (rec.sheet.quests_done || {})[q.id]) return text("That quest is already done");
        if (q) rec.sheet.active_quest = q.id; else rec.sheet.active_quest = null;
        saveChar(town, rec);
        return json({ active_quest: q ? q.id : null });
      }
      if (rest === "/portrait.png" && method === "POST") {
        if (!unitOf(town, id)) return text(`${rec.name} isn't in the world right now.`);
        const at = await takePortrait(town, rec);
        if (!at) return text("Couldn't take the snapshot");
        return json({ portrait_at: at });
      }
      if (rest === "/bar" && method === "POST") {
        const got = await askBar({ op: "drink", id, do: String(body.do || ""), drink: String(body.drink || "") }, town, rec)
          .catch(() => ({ error: "The bar isn't answering. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if (rest === "/shop" && method === "POST") {
        const got = await askBar({ op: "gear", id, do: String(body.do || ""), item: String(body.item || "") }, town, rec)
          .catch(() => ({ error: "The gun shop isn't answering. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if ((rest === "/car" || rest === "/sit") && method === "POST") {
        const short = (v) => String(v || "").slice(0, 80);
        const got = await askBar(rest === "/car" ? { op: "car", id, do: short(body.do), item: short(body.item), to: short(body.to) } : { op: "sit", id, seat: short(body.seat), to: short(body.to) }, town, rec)
          .catch(() => ({ error: "That didn't work just now. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if ((rest === "/grocer" || rest === "/auction" || rest === "/land" || rest === "/home" || rest === "/storage" || rest === "/pets") && method === "POST") {
        const got = await askBar(Object.assign({}, body, { op: rest.slice(1), id }), town, rec)
          .catch(() => ({ error: "That didn't work just now. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if (rest === "/bank" && method === "POST") {
        const got = await askBar({ op: "bank", id, do: String(body.do || ""), amount: body.amount === undefined ? null : body.amount }, town, rec)
          .catch(() => ({ error: "The bank isn't answering. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if (rest === "/casino" && method === "POST") {
        const got = await askBar({
          op: "casino", id, do: String(body.do || ""), game: String(body.game || ""), on: String(body.on || ""),
          amount: body.amount === undefined ? null : body.amount, in_gems: !!body.gems,
        }, town, rec).catch(() => ({ error: "The casino isn't answering. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if (rest === "/friends" && method === "POST") {
        const got = doFriends(town, id, String(body.do || ""), String(body.who || ""));
        return got.friends ? json(got) : text(got.error || "There's nobody here by that name.");
      }
      if (rest === "/travel" && method === "POST") {
        const got = await askBar({ op: "go", id, to: String(body.to || "").slice(0, 80), teleport: !!body.teleport }, town, rec)
          .catch(() => ({ error: "The road isn't open just now. Try again in a moment." }));
        return got.error ? text(got.error) : json(got);
      }
      if (rest === "/step" && method === "POST") {
        const got = await askBar({ op: "step", id, world: String(body.world || ""), do: String(body.do || ""), x: Number(body.x) || 0, y: Number(body.y) || 0 }, town, rec)
          .catch(() => ({ error: "They can't go just now. Try again in a moment." }));
        return typeof got.error === "string" ? text(got.error) : json(got);
      }
      if (rest === "/talk") {
        const lines = talk.get(id) || [];
        if (method === "POST") {
          const t = String(body.text || "").trim().slice(0, 1000);
          if (!t) return text("Type something first");
          const line = (from, said, seen) => ({ id: crypto.randomUUID(), character_id: id, from, text: said, created_at: nowIso(), seen });
          // There's never an AI here, but anything about going somewhere, sitting down, cars, the casinos, the bank, the gun shop or the bar the game sees to itself.
          const got = await askBar({ op: "talk", id, text: t, folk: charsIn(town).filter((c) => c.id !== id).map((c) => c.name) }, town, rec).catch(() => ({}));
          // (Who's friends with whom is kept here. What the game's made of it is why there's nobody by that name.)
          if (got.friend) {
            const did = doFriends(town, id, got.friend.do, got.friend.who);
            got.text = did.text || did.error || got.text;
            got.friends = did.friends;
          }
          const msg = line("you", t, !!got.text);
          lines.push(msg);
          talk.set(id, lines);
          if (!got.text) return json({ message: msg });
          const reply = line("agent", got.text, false);
          lines.push(reply);
          return json({ message: msg, reply, show_map: !!got.show_map, show_menu: !!got.show_menu, show_shop: !!got.show_shop, show_cars: !!got.show_cars, cars: got.cars || null, show_grocer: got.show_grocer || false, grocer: got.grocer || null, show_auction: got.show_auction || null, auction: got.auction || null, show_land: got.show_land || null, land: got.land || null, show_home: got.show_home || null, home: got.home || null, show_storage: !!got.show_storage, show_music: got.show_music || false, storage: got.storage || null, show_pets: !!got.show_pets, pets: got.pets || null, show_journal: !!got.show_journal, show_friends: !!got.friend && got.friend.do === "list", friends: got.friends || null, journal: got.journal || null, sitting: got.sitting || null, bar: got.bar || null, battle: got.battle || null, show_bank: !!got.show_bank, shop: got.shop || null, bank: got.bank || null, gold: got.gold,
            show_casino: typeof got.show_casino === "string" ? got.show_casino : null, casino: got.casino || null, gems: got.gems, at: got.at || null, trip: !!got.trip, teleported: !!got.teleported, portrait_at: got.portrait_at || null, portrait_url: got.portrait_url || null });
        }
        const now = () => talk.get(id) || [];
        const until = Date.now() + Math.min(25, Number(url.searchParams.get("wait") || 0)) * 1000;
        while (url.searchParams.get("known") === `${now().length}:none` && Date.now() < until) await sleep(150);
        const key = `${now().length}:none`;
        return json({ messages: now(), ai: { listening: false, last_seen_secs: null }, key });
      }
    }
    const askBattle = async (cmd) => {
      window.__wbLocalBattle = window.__wbLocalBattle || {};
      const key = `b${++barAsks}`;
      send(Object.assign({ ask: key }, cmd));
      for (let i = 0; i < 100; i++) {
        await sleep(30);
        const got = window.__wbLocalBattle[key];
        if (got !== undefined) {
          delete window.__wbLocalBattle[key];
          return JSON.parse(got);
        }
      }
      throw new Error("The arena isn't answering");
    };
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/battles\/?$/))) {
      try {
        if (method === "POST") {
          const got = await askBattle({ op: "battle_start", fighter_a: String(body.fighter_a || ""), fighter_b: String(body.fighter_b || "") });
          return got.error ? text(got.error) : json(got);
        }
        return json(await askBattle({ op: "battle_list" }));
      } catch (e) {
        return text(String(e.message || e), 500);
      }
    }
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/battles\/(\d+)\/command\/?$/)) && method === "POST") {
      try {
        const got = await askBattle({
          op: "battle_cmd",
          battle_id: Number(m[2]),
          actor: String(body.actor || ""),
          command: String(body.command || ""),
          auto_opponent: body.auto_opponent !== false,
        });
        return got.error ? text(got.error) : json(got);
      } catch (e) {
        return text(String(e.message || e), 500);
      }
    }
    if ((m = path.match(/^\/api\/worlds\/([^/]+)\/battles\/(\d+)\/auto-step\/?$/)) && method === "POST") {
      try {
        const got = await askBattle({ op: "battle_auto", battle_id: Number(m[2]) });
        return got.error ? text(got.error) : json(got);
      } catch (e) {
        return text(String(e.message || e), 500);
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
