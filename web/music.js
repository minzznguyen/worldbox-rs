// Music in the town, made here out of nothing but arithmetic: whoever's playing an instrument within
// hearing on the screen (the game says who, `music.rs`), and the keys the player plays by hand
// (`#pc-music` in agent-town.js). Nothing's downloaded, and nothing's heard till the page has been
// clicked, which is how browsers have it.
(() => {
  "use strict";
  const VOLUME_KEY = "wb_music_volume";
  const PITCH = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
  const hz = (midi) => 440 * 2 ** ((midi - 69) / 12);

  // "C#4" as a piano would number it.
  function midiOf(note) {
    const m = /^([A-Ga-g])([#b]?)(\d?)$/.exec(note);
    return m ? 12 * (Number(m[3] || 4) + 1) + PITCH[m[1].toUpperCase()] + (m[2] === "#" ? 1 : m[2] === "b" ? -1 : 0) : null;
  }
  // The game's way of writing a tune ("t120 C4:1 C4+E4+G4:2 -:0.5"), as what sounds when.
  function parse(text) {
    let beat = 0.5, at = 0;
    const notes = [];
    for (const word of String(text || "").split(/\s+/)) {
      const t = /^t(\d+)$/.exec(word);
      if (t) { beat = 60 / Math.min(480, Math.max(30, Number(t[1]))); continue; }
      const [what, long] = word.split(":"), dur = Number(long) * beat;
      if (!what || !(dur > 0)) continue;
      if (what !== "-") notes.push({ at, dur, midi: what.split("+").map(midiOf).filter((m) => m !== null) });
      at += dur;
    }
    return { notes, secs: at };
  }

  // ── How each instrument sounds ──
  // The plucked, struck and beaten ones are worked out once for each note and kept.
  const kept = new WeakMap();
  function buffer(ctx, key, secs, fill) {
    if (!kept.has(ctx)) kept.set(ctx, new Map());
    const all = kept.get(ctx);
    if (!all.has(key)) {
      const b = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * secs), ctx.sampleRate);
      fill(b.getChannelData(0), ctx.sampleRate);
      all.set(key, b);
    }
    return all.get(key);
  }
  // A string that's been plucked: a burst of noise going round and round, a bit duller each time.
  function string(d, rate, f, { bright, ring, at }) {
    const period = rate / f, n = Math.ceil(period + 0.5), frac = n - 0.5 - period;
    const line = new Float32Array(n);
    let last = 0;
    for (let i = 0; i < line.length; i++) { last += bright * ((Math.random() * 2 - 1) - last); line[i] = last; }
    // (Where along it it's plucked takes some of the notes out of it.)
    const off = Math.max(1, Math.floor(line.length * at)), burst = Float32Array.from(line, (v, i) => v - line[(i + line.length - off) % line.length]);
    line.set(burst);
    const loss = 0.001 ** (1 / (f * ring));
    let i = 0;
    for (let k = 0; k < d.length; k++) {
      const a = line[i], b = line[(i + 1) % line.length], c = line[(i + 2) % line.length];
      const x = a * (1 - frac) + b * frac, y = b * (1 - frac) + c * frac;
      d[k] = a;
      line[i] = loss * 0.5 * (x + y);
      i = (i + 1) % line.length;
    }
    // (As loud as it goes on being, not as the click it starts with, which is rounded off.)
    const first = Math.floor(rate * 0.25), fade = Math.min(d.length, Math.floor(rate * 0.08));
    let sum = 0;
    for (let k = 0; k < first; k++) sum += d[k] * d[k];
    const up = 0.3 / (Math.sqrt(sum / first) || 1);
    for (let k = 0; k < d.length; k++) d[k] = Math.tanh(d[k] * up) * Math.min(1, (d.length - k) / fade);
  }
  const PLUCKED = {
    guitar: { bright: 0.42, ring: 3.2, at: 0.18, secs: 2.8, loud: 0.8 },
    ukulele: { bright: 0.34, ring: 1.1, at: 0.24, secs: 1.4, loud: 0.85 },
    banjo: { bright: 0.95, ring: 0.95, at: 0.07, secs: 1.2, loud: 0.7 },
  };
  function piano(d, rate, f) {
    const long = Math.min(1.6, 0.35 + 260 / f), parts = [];
    for (let n = 1; n <= 12 && n * f < rate * 0.45; n++) parts.push([2 * Math.PI * f * n * Math.sqrt(1 + 0.0004 * n * n), (n === 1 ? 1 : 0.72 / n ** 1.15) * (n % 7 ? 1 : 0.2), long / (1 + 0.42 * (n - 1))]);
    for (let k = 0; k < d.length; k++) {
      const t = k / rate;
      let v = 0;
      for (const [w, a, l] of parts) { const e = a * Math.exp(-t / l); if (e > 0.0004) v += e * (Math.sin(w * t) + 0.5 * Math.sin(w * 1.0009 * t)); }
      d[k] = v * 0.3 * Math.min(1, t * 400) * Math.min(1, (d.length - k) / (rate * 0.1)) + (t < 0.02 ? (Math.random() - 0.5) * 0.05 * (1 - t / 0.02) : 0);
    }
  }
  // A drum: the higher the note, the nearer the rim.
  function drum(d, rate, midi) {
    const up = Math.min(1, Math.max(0, (midi - 55) / 26)), f = 78 + 190 * up, long = 0.34 - 0.2 * up;
    let ph = 0, low = 0;
    for (let k = 0; k < d.length; k++) {
      const t = k / rate, n = Math.random() * 2 - 1;
      low += (0.25 + 0.5 * up) * (n - low);
      ph += (2 * Math.PI * f * (1 + 0.7 * Math.exp(-t / 0.018))) / rate;
      d[k] = (Math.sin(ph) * Math.exp(-t / long) * 0.85 + Math.sin(ph * 1.59) * Math.exp(-t / (long * 0.45)) * 0.3 + low * Math.exp(-t / 0.022) * (0.35 + 0.5 * up)) * Math.min(1, t * 900) * Math.min(1, (d.length - k) / (rate * 0.05)) * 0.8;
    }
  }
  // Harmonics, for the ones that are blown and bowed.
  function wave(ctx, name, parts) {
    if (!kept.has(ctx)) kept.set(ctx, new Map());
    const all = kept.get(ctx), key = `wave-${name}`;
    if (!all.has(key)) all.set(key, ctx.createPeriodicWave(new Float32Array(parts.length + 1), Float32Array.from([0, ...parts])));
    return all.get(key);
  }
  const HELD = {
    // how it comes on and goes off, how it wavers (how fast, how much of the pitch, after how long), what it's made of
    fiddle: { on: 0.07, off: 0.09, waver: [5.6, 0.006, 0.18], loud: 0.24, parts: [1, 0.62, 0.55, 0.42, 0.4, 0.2, 0.24, 0.12, 0.13, 0.08, 0.06, 0.04], open: [2600, 3600], air: 0.012 },
    harmonica: { on: 0.035, off: 0.07, waver: [5.2, 0.003, 0.1], loud: 0.2, parts: [1, 0.55, 0.75, 0.5, 0.42, 0.34, 0.2, 0.16, 0.08], open: [3000, 3400], pair: 1.004, air: 0.02 },
    flute: { on: 0.06, off: 0.08, waver: [5, 0.0045, 0.16], loud: 0.2, parts: [1, 0.24, 0.12, 0.03, 0.01], open: [3200, 3200], air: 0.05, up: 12 },
    trumpet: { on: 0.03, off: 0.06, waver: [5.4, 0.003, 0.3], loud: 0.3, parts: [0.8, 1, 0.92, 0.75, 0.6, 0.45, 0.34, 0.25, 0.17, 0.11, 0.07], open: [900, 3800], air: 0.006 },
    squeezebox: { on: 0.05, off: 0.08, waver: [4.6, 0.0012, 0.1], loud: 0.17, parts: [1, 0.6, 0.7, 0.36, 0.42, 0.2, 0.26, 0.1, 0.12, 0.05], open: [2800, 3000], pair: 1.0075, low: 0.35, air: 0.008 },
  };
  const noise = (ctx) => buffer(ctx, "air", 2, (d) => { for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1; });
  // One note on something, from `at` for `dur` seconds; gives back what stops it early.
  function note(ctx, out, voice, midi, at, dur, loud = 1) {
    const g = ctx.createGain();
    g.connect(out);
    const all = [];
    const done = () => { try { g.disconnect(); } catch {} };
    const held = HELD[voice];
    if (!held) {
      const how = PLUCKED[voice], src = ctx.createBufferSource();
      const m = voice === "drum" ? midi : Math.min(100, Math.max(33, midi));
      src.buffer = how ? buffer(ctx, `${voice}-${m}`, how.secs, (d, r) => string(d, r, hz(m), how))
        : voice === "drum" ? buffer(ctx, `drum-${m}`, 0.9, (d, r) => drum(d, r, m)) : buffer(ctx, `piano-${m}`, 3, (d, r) => piano(d, r, hz(m)));
      const top = loud * (how ? how.loud : voice === "drum" ? 0.95 : 0.7), damp = voice === "piano" || !how ? 0.12 : 0.22, stay = voice === "drum" ? 0.9 : dur + (how ? 0.25 : 0.06);
      g.gain.setValueAtTime(top, at);
      g.gain.setValueAtTime(top, at + stay);
      g.gain.setTargetAtTime(0, at + stay, damp);
      src.connect(g);
      src.start(at);
      src.stop(at + stay + damp * 6);
      src.onended = done;
      return (t) => { g.gain.cancelScheduledValues(t); g.gain.setTargetAtTime(0, t, 0.06); try { src.stop(t + 0.5); } catch {} };
    }
    const f = hz(midi + (held.up || 0)), end = at + Math.max(held.on, dur), top = loud * held.loud;
    const dull = ctx.createBiquadFilter();
    dull.type = "lowpass";
    dull.frequency.setValueAtTime(Math.min(12000, held.open[0] + f), at);
    dull.frequency.linearRampToValueAtTime(Math.min(14000, held.open[1] + f * 1.6), at + held.on * 1.6);
    dull.connect(g);
    g.gain.setValueAtTime(0, at);
    g.gain.linearRampToValueAtTime(top, at + held.on);
    g.gain.setTargetAtTime(top * 0.82, at + held.on, 0.2);
    g.gain.setTargetAtTime(0, end, held.off / 3);
    const w = wave(ctx, voice, held.parts), reeds = [[1, 1]];
    if (held.pair) reeds.push([held.pair, 0.7]);
    if (held.low) reeds.push([0.5, held.low]);
    const waver = ctx.createOscillator(), much = ctx.createGain();
    waver.frequency.value = held.waver[0];
    much.gain.setValueAtTime(0, at);
    much.gain.setTargetAtTime(f * held.waver[1], at + held.waver[2], 0.12);
    waver.connect(much);
    all.push(waver);
    for (const [k, v] of reeds) {
      const o = ctx.createOscillator(), a = ctx.createGain();
      o.setPeriodicWave(w);
      o.frequency.value = f * k;
      a.gain.value = v;
      much.connect(o.frequency);
      o.connect(a).connect(dull);
      all.push(o);
    }
    const air = ctx.createBufferSource(), some = ctx.createGain(), band = ctx.createBiquadFilter();
    air.buffer = noise(ctx);
    air.loop = true;
    band.type = "bandpass";
    band.frequency.value = Math.min(9000, f * 2.2);
    some.gain.value = held.air * 3;
    air.connect(band).connect(some).connect(g);
    all.push(air);
    for (const o of all) { o.start(at); o.stop(end + held.off * 3); }
    all[0].onended = done;
    return (t) => { g.gain.cancelScheduledValues(t); g.gain.setTargetAtTime(0, t, held.off / 3); for (const o of all) { try { o.stop(t + 0.4); } catch {} } };
  }

  // ── Out of the speakers ──
  let ctx = null, main = null, volume = 0.6;
  try { const v = localStorage.getItem(VOLUME_KEY); if (v !== null && Number(v) >= 0 && Number(v) <= 1) volume = Number(v); } catch {}
  // Everything goes through a little of a wooden room, and never louder than it should be.
  function room(c, level) {
    const all = c.createGain(), soft = c.createDynamicsCompressor(), wet = c.createGain(), hall = c.createConvolver();
    all.gain.value = level;
    const b = c.createBuffer(2, Math.ceil(c.sampleRate * 1.1), c.sampleRate);
    for (let ch = 0; ch < 2; ch++) { const d = b.getChannelData(ch); let low = 0; for (let i = 0; i < d.length; i++) { low += 0.35 * ((Math.random() * 2 - 1) - low); d[i] = low * Math.exp(-i / (c.sampleRate * 0.22)); } }
    hall.buffer = b;
    wet.gain.value = 0.22;
    soft.threshold.value = -14;
    soft.ratio.value = 5;
    const into = c.createGain();
    into.gain.value = 1.5;
    into.connect(all);
    into.connect(hall).connect(wet).connect(all);
    all.connect(soft).connect(c.destination);
    return { into, all };
  }
  // (Browsers only let a page make a sound once it's been clicked or typed at.)
  function wake() {
    if (!ctx) {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (!Ctx) return null;
      try { ctx = new Ctx(); } catch { return null; }
      main = room(ctx, volume);
      ctx.onstatechange = () => { if (ctx.state === "running") heard(window.__wbMusicNow || "[]"); };
    }
    if (ctx.state !== "running" && document.visibilityState !== "hidden") ctx.resume().catch(() => {});
    return ctx;
  }
  for (const ev of ["pointerdown", "pointerup", "keydown", "touchend"]) window.addEventListener(ev, wake, { capture: true, passive: true });

  // ── Whoever's playing ──
  const players = new Map();
  function hush(p) {
    p.out.gain.cancelScheduledValues(ctx.currentTime);
    p.out.gain.setTargetAtTime(0, ctx.currentTime, 0.05);
    const out = p.out;
    setTimeout(() => { try { out.disconnect(); } catch {} }, 600);
  }
  function heard(json) {
    let now = [];
    try { now = JSON.parse(json) || []; } catch {}
    if (!ctx) return;
    if (ctx.state !== "running") { for (const [id, p] of players) { hush(p); players.delete(id); } return; }
    const wall = Date.now() / 1000, here = new Set();
    for (const m of now) {
      const byHand = !m.title;
      // (What this player's playing by hand is heard as it's played.)
      if (byHand && m.mine) continue;
      here.add(m.id);
      const key = `${m.voice} ${m.since} ${m.notes}`;
      const was = players.get(m.id);
      if (was && was.key === key) {
        was.until = m.until;
        if (was.vol !== m.vol) { was.vol = m.vol; was.out.gain.setTargetAtTime(m.vol, ctx.currentTime, 0.15); }
        continue;
      }
      const tune = parse(m.notes);
      if (!tune.notes.length) continue;
      // Just begun, it's heard from the beginning; otherwise it's come in on part-way.
      const gone = wall - m.since;
      let zero = ctx.currentTime + 0.12 + Math.min(4, Math.max(0, -gone));
      if (byHand) zero = Math.max(zero, was && was.byHand ? Math.min(was.ends, ctx.currentTime + 2.5) : 0);
      else if (gone > 4) zero -= gone;
      if (was) { if (byHand && was.byHand) { const old = was; setTimeout(() => { try { old.out.disconnect(); } catch {} }, 9000); } else hush(was); }
      const out = ctx.createGain();
      out.gain.value = m.vol;
      out.connect(main.into);
      players.set(m.id, { key, out, tune, voice: m.voice, vol: m.vol, zero, byHand, since: m.since, until: m.until, ends: zero + tune.secs, next: 0, round: 0 });
    }
    for (const [id, p] of players) if (!here.has(id)) { hush(p); players.delete(id); }
    ahead();
  }
  // Has the next bit of everybody's tune ready, a little ahead of time.
  function ahead() {
    if (!ctx || ctx.state !== "running") return;
    const now = ctx.currentTime;
    for (const p of players.values()) {
      for (let n = 0; n < 400; n++) {
        if (p.next >= p.tune.notes.length) {
          if (p.byHand) break;
          p.next = 0;
          p.round += 1;
        }
        const it = p.tune.notes[p.next], at = p.zero + p.round * p.tune.secs + it.at;
        if (at > now + 0.7 || !p.byHand && at - p.zero >= p.until - p.since) break;
        p.next += 1;
        if (at < now - 0.02) continue;
        // (Nobody plays every note just alike.)
        it.midi.forEach((m, i) => note(ctx, p.out, p.voice, m, at + i * 0.012, it.dur * 0.94, (0.86 + Math.random() * 0.14) / Math.sqrt(it.midi.length)));
      }
    }
  }
  setInterval(ahead, 200);
  window.__wbMusic = heard;
  document.addEventListener("visibilitychange", () => {
    if (!ctx) return;
    // (The game stops where it is while its page can't be seen, and so does the music.)
    if (document.visibilityState === "hidden") ctx.suspend().catch(() => {});
    else ctx.resume().catch(() => {});
    if (document.visibilityState === "hidden") { for (const [id, p] of players) { hush(p); players.delete(id); } }
  });

  // ── The player's own hand at it ──
  window.__wbSound = {
    // Strikes a note, and gives back what lets it go.
    press(voice, midi) {
      const c = wake();
      if (!c) return () => {};
      const stop = note(c, main.into, voice, midi, c.currentTime + 0.005, voice in HELD ? 12 : 3, 0.95);
      return () => stop(c.currentTime + (voice in HELD ? 0.02 : 0.08));
    },
    get volume() { return volume; },
    set volume(v) {
      volume = Math.min(1, Math.max(0, Number(v) || 0));
      try { localStorage.setItem(VOLUME_KEY, String(volume)); } catch {}
      if (main) main.all.gain.setTargetAtTime(volume, ctx.currentTime, 0.03);
    },
    // (For checking how things sound without any speakers.)
    async render(voice, notes, secs) {
      const c = new OfflineAudioContext(1, Math.ceil(44100 * secs), 44100), r = room(c, 0.6);
      for (const it of parse(notes).notes) for (const m of it.midi) note(c, r.into, voice, m, it.at, it.dur * 0.94, 0.93 / Math.sqrt(it.midi.length));
      return c.startRendering();
    },
    now: () => ({ state: ctx && ctx.state, players: [...players.values()].map((p) => ({ voice: p.voice, vol: p.vol, byHand: p.byHand, next: p.next, round: p.round })) }),
    parse,
  };
})();
