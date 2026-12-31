// WorldBox Battle Field procedural 2D Canvas scene engine.
// Renders 7 distinct, richly layered, 60fps animated biomes with an offscreen cached static backdrop.
(function () {
  "use strict";

  const VW = 1280;
  const VH = 720;

  const THEMES = [
    { id: "colosseum", label: "Grand Colosseum" },
    { id: "forest", label: "Redwood Sanctuary" },
    { id: "coast", label: "Emerald Cove" },
    { id: "frost", label: "Aurora Frost Peak" },
    { id: "sunset", label: "Red Rock Canyon" },
    { id: "casino", label: "Velvet & Gold Arena" },
    { id: "ghost", label: "Moonlit Ruins" },
  ];

  const THEME_IDS = new Set(THEMES.map((t) => t.id));
  const DEFAULT_ROTATION = ["colosseum", "forest", "sunset", "coast"];

  function hashStr(s) {
    let h = 2166136261 >>> 0;
    const str = String(s || "");
    for (let i = 0; i < str.length; i++) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 16777619) >>> 0;
    }
    return h >>> 0;
  }

  function mulberry32(seed) {
    let a = seed >>> 0;
    return function () {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  function themeForVenue(venueName, battleId) {
    const v = String(venueName || "").toLowerCase();
    if (/coast|beach|harbor|pier|bay|lighthouse|pacific/.test(v)) return "coast";
    if (/forest|wood|pine|camp|hollow|grove|redwood|sawmill|cabin|cottage/.test(v)) return "forest";
    if (/frost|snow|ice|ski|mountain|crown|peak|lodge/.test(v)) return "frost";
    if (/casino|bend|lucky|neon|lounge|music|cinema/.test(v)) return "casino";
    if (/ghost|granite|ruin|haunt|crater|gulch|church/.test(v)) return "ghost";
    if (/saloon|bar|tavern|sunset|desert|ranch|gun|diner|gas/.test(v)) return "sunset";
    if (/colosseum|arena|bank|hall|courthouse|manor/.test(v)) return "colosseum";
    return DEFAULT_ROTATION[hashStr(`${v}:${battleId || 0}`) % DEFAULT_ROTATION.length];
  }

  function labelForTheme(id) {
    const found = THEMES.find((t) => t.id === id);
    return found ? found.label : "Grand Colosseum";
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function gradV(ctx, y0, y1, stops) {
    const g = ctx.createLinearGradient(0, y0, 0, y1);
    for (const [p, c] of stops) g.addColorStop(p, c);
    return g;
  }

  function fillMountainRidge(ctx, pts, fill) {
    ctx.beginPath();
    ctx.moveTo(pts[0][0], pts[0][1]);
    for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i][0], pts[i][1]);
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
  }

  function drawStars(ctx, rng, count, maxY) {
    for (let i = 0; i < count; i++) {
      const x = rng() * VW;
      const y = rng() * maxY;
      const r = 0.7 + rng() * 1.6;
      const a = 0.35 + rng() * 0.65;
      ctx.fillStyle = `rgba(255,250,235,${a.toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  function drawCloudShape(ctx, x, y, s, color, shadow) {
    ctx.save();
    ctx.translate(x, y);
    ctx.scale(s, s);
    if (shadow) {
      ctx.fillStyle = shadow;
      ctx.beginPath();
      ctx.ellipse(0, 12, 54, 14, 0, 0, Math.PI * 2);
      ctx.ellipse(-28, 7, 26, 15, 0, 0, Math.PI * 2);
      ctx.ellipse(26, 8, 28, 14, 0, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.ellipse(0, 6, 52, 16, 0, 0, Math.PI * 2);
    ctx.ellipse(-28, 0, 26, 19, 0, 0, Math.PI * 2);
    ctx.ellipse(-4, -10, 29, 24, 0, 0, Math.PI * 2);
    ctx.ellipse(24, -2, 27, 20, 0, 0, Math.PI * 2);
    ctx.ellipse(42, 6, 18, 13, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.restore();
  }

  function drawFlame(ctx, x, y, scale, t, phase, outerCol, midCol, coreCol, haloCol) {
    const f1 = Math.sin(t * 7.2 + phase) * 0.14;
    const f2 = Math.cos(t * 11.3 + phase * 1.7) * 0.1;
    const sway = Math.sin(t * 5.1 + phase) * 3.5 * scale;
    const glowR = (54 + Math.sin(t * 6.5 + phase) * 7) * scale;

    const halo = ctx.createRadialGradient(x, y - 14 * scale, 2, x, y - 14 * scale, glowR);
    halo.addColorStop(0, haloCol || "rgba(255,190,70,0.45)");
    halo.addColorStop(0.5, outerCol.replace(")", ",0.16)").replace("rgb", "rgba"));
    halo.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = halo;
    ctx.beginPath();
    ctx.arc(x, y - 14 * scale, glowR, 0, Math.PI * 2);
    ctx.fill();

    // Outer tongue
    ctx.fillStyle = outerCol;
    ctx.beginPath();
    ctx.moveTo(x - 10 * scale, y);
    ctx.quadraticCurveTo(x - 15 * scale, y - 18 * scale, x + sway, y - (34 + f1 * 28) * scale);
    ctx.quadraticCurveTo(x + 15 * scale, y - 18 * scale, x + 10 * scale, y);
    ctx.closePath();
    ctx.fill();

    // Side licks
    ctx.beginPath();
    ctx.moveTo(x - 9 * scale, y - 2 * scale);
    ctx.quadraticCurveTo(x - 17 * scale, y - 16 * scale, x - 8 * scale + sway * 0.7, y - (24 + f2 * 22) * scale);
    ctx.quadraticCurveTo(x - 2 * scale, y - 12 * scale, x - 3 * scale, y);
    ctx.fill();

    // Mid tongue
    ctx.fillStyle = midCol;
    ctx.beginPath();
    ctx.moveTo(x - 6.5 * scale, y);
    ctx.quadraticCurveTo(x - 9 * scale, y - 14 * scale, x + sway * 0.65, y - (24 + f2 * 20) * scale);
    ctx.quadraticCurveTo(x + 9 * scale, y - 14 * scale, x + 6.5 * scale, y);
    ctx.closePath();
    ctx.fill();

    // Bright core
    ctx.fillStyle = coreCol;
    ctx.beginPath();
    ctx.ellipse(x, y - 6 * scale, 4.2 * scale, 7.5 * scale, 0, 0, Math.PI * 2);
    ctx.fill();
  }

  function drawWavingBanner(ctx, x, topY, w, h, mainCol, trimCol, t, phase, dir) {
    const segs = 10;
    const d = dir || 1;
    ctx.beginPath();
    ctx.moveTo(x, topY);
    for (let i = 1; i <= segs; i++) {
      const p = i / segs;
      const wave = Math.sin(t * 3.1 + phase - p * 4.2) * (5.5 * p);
      ctx.lineTo(x + d * w * p, topY + 3 + wave);
    }
    const tailX = x + d * (w * 0.84);
    const midWave = Math.sin(t * 3.1 + phase - 3.6) * 4.8;
    ctx.lineTo(tailX, topY + h * 0.5 + midWave);
    for (let i = segs; i >= 0; i--) {
      const p = i / segs;
      const wave = Math.sin(t * 3.1 + phase - p * 4.2) * (5.5 * p);
      ctx.lineTo(x + d * w * p, topY + h + wave - 3);
    }
    ctx.closePath();
    ctx.fillStyle = mainCol;
    ctx.fill();

    ctx.strokeStyle = trimCol;
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(x + d * 4, topY + h * 0.5);
    for (let i = 1; i <= segs - 1; i++) {
      const p = i / segs;
      const wave = Math.sin(t * 3.1 + phase - p * 4.2) * (4.6 * p);
      ctx.lineTo(x + d * (w * 0.72 * p), topY + h * 0.5 + wave);
    }
    ctx.stroke();
  }

  function drawGroundNoise(ctx, rng, yStart, count, palette, maxRx, maxRy) {
    for (let i = 0; i < count; i++) {
      const x = rng() * VW;
      const y = yStart + rng() * (VH - yStart);
      const depth = (y - yStart) / (VH - yStart);
      const rx = (2 + rng() * (maxRx || 10)) * (0.55 + depth * 0.8);
      const ry = (1 + rng() * (maxRy || 3.5)) * (0.55 + depth * 0.7);
      ctx.fillStyle = palette[Math.floor(rng() * palette.length)];
      ctx.beginPath();
      ctx.ellipse(x, y, rx, ry, (rng() - 0.5) * 0.25, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  function drawGrassTuft(ctx, x, y, s, col, tipCol) {
    ctx.save();
    ctx.translate(x, y);
    ctx.scale(s, s);
    ctx.strokeStyle = col;
    ctx.lineWidth = 2.4;
    ctx.lineCap = "round";
    for (const [dx, h, lean] of [[-7, 13, -5], [-2, 17, -2], [3, 15, 2], [8, 11, 6]]) {
      ctx.beginPath();
      ctx.moveTo(dx, 0);
      ctx.quadraticCurveTo(dx + lean * 0.4, -h * 0.55, dx + lean, -h);
      ctx.stroke();
      if (tipCol) {
        ctx.fillStyle = tipCol;
        ctx.beginPath();
        ctx.arc(dx + lean, -h, 2.2, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    ctx.restore();
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  1. GRAND COLOSSEUM
  // ═══════════════════════════════════════════════════════════════════════
  function buildColosseum(ctx, rng) {
    // Rich azure-gold sky
    ctx.fillStyle = gradV(ctx, 0, 405, [
      [0, "#1c5d9e"],
      [0.34, "#4b98d8"],
      [0.68, "#a8dbf6"],
      [0.92, "#fbe8be"],
      [1, "#f2cf94"],
    ]);
    ctx.fillRect(0, 0, VW, 410);

    // Warm sun bloom upper right-center
    const sun = ctx.createRadialGradient(880, 92, 16, 880, 92, 340);
    sun.addColorStop(0, "rgba(255,252,228,0.96)");
    sun.addColorStop(0.22, "rgba(255,236,172,0.58)");
    sun.addColorStop(0.6, "rgba(255,212,130,0.16)");
    sun.addColorStop(1, "rgba(255,212,130,0)");
    ctx.fillStyle = sun;
    ctx.fillRect(0, 0, VW, 420);

    // Distant hazy blue mountain range
    fillMountainRidge(ctx, [
      [0, 320], [95, 224], [210, 268], [340, 186], [490, 252], [630, 198],
      [780, 256], [960, 182], [1120, 240], [1280, 206], [1280, 360], [0, 360],
    ], "rgba(69,108,154,0.42)");

    // Back-left cypress silhouettes behind amphitheater
    for (const [cx, cy, h] of [[86, 232, 68], [118, 228, 76], [1146, 230, 74], [1184, 226, 80], [1222, 238, 62]]) {
      ctx.fillStyle = "#2b4d34";
      ctx.beginPath();
      ctx.ellipse(cx, cy - h * 0.48, 12, h * 0.5, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#3f6b47";
      ctx.beginPath();
      ctx.ellipse(cx + 3, cy - h * 0.52, 6, h * 0.42, 0, 0, Math.PI * 2);
      ctx.fill();
    }

    // 2-tier curving Roman amphitheater wall
    // Upper tier silhouette
    ctx.fillStyle = gradV(ctx, 195, 315, [
      [0, "#d8c3a0"],
      [0.4, "#b89f78"],
      [1, "#7c674a"],
    ]);
    ctx.beginPath();
    ctx.moveTo(0, 218);
    ctx.quadraticCurveTo(640, 184, 1280, 218);
    ctx.lineTo(1280, 326);
    ctx.quadraticCurveTo(640, 296, 0, 326);
    ctx.closePath();
    ctx.fill();

    // Draped colorful awning canopies (velarium) along upper rim
    const awningColors = ["#a83228", "#e5d5b7", "#2c5b94", "#e5d5b7", "#a83228"];
    for (let i = 0; i < 16; i++) {
      const x0 = i * 80;
      const x1 = x0 + 80;
      const xm = (x0 + x1) / 2;
      const curveY = (x) => 198 + Math.pow((x - 640) / 640, 2) * 24;
      ctx.fillStyle = awningColors[i % awningColors.length];
      ctx.beginPath();
      ctx.moveTo(x0, curveY(x0) - 2);
      ctx.lineTo(x1, curveY(x1) - 2);
      ctx.quadraticCurveTo(xm, curveY(xm) + 22, x0, curveY(x0) - 2);
      ctx.fill();
      ctx.strokeStyle = "rgba(50,35,20,0.45)";
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }

    // Upper colonnade arches with sunlit rims & spectator silhouettes
    for (let i = 0; i < 15; i++) {
      const ax = 42 + i * 86;
      const archBase = 304 - Math.cos(((ax - 640) / 640) * 1.45) * 20;
      ctx.fillStyle = "#3a2e22";
      ctx.beginPath();
      ctx.moveTo(ax - 24, archBase);
      ctx.lineTo(ax - 24, archBase - 46);
      ctx.arc(ax, archBase - 46, 24, Math.PI, 0, false);
      ctx.lineTo(ax + 24, archBase);
      ctx.closePath();
      ctx.fill();
      // Arch keystone highlight
      ctx.strokeStyle = "rgba(255,244,216,0.52)";
      ctx.lineWidth = 3;
      ctx.beginPath();
      ctx.arc(ax, archBase - 46, 25, Math.PI + 0.1, -0.1, false);
      ctx.stroke();
      // Tiny distant crowd silhouettes inside gallery
      for (let k = -1; k <= 1; k++) {
        if (rng() > 0.25) {
          ctx.fillStyle = rng() > 0.5 ? "#5a3c35" : "#444c63";
          ctx.beginPath();
          ctx.arc(ax + k * 10 + (rng() - 0.5) * 4, archBase - 14 - rng() * 5, 4.5, 0, Math.PI * 2);
          ctx.fill();
          ctx.fillRect(ax + k * 10 - 5, archBase - 10, 10, 11);
        }
      }
      // Fluted column pilaster between arches
      ctx.fillStyle = "#ccb28c";
      ctx.fillRect(ax + 34, archBase - 78, 18, 82);
      ctx.fillStyle = "rgba(70,50,30,0.3)";
      ctx.fillRect(ax + 44, archBase - 78, 8, 82);
    }

    // Cornice ledge separating tiers
    ctx.fillStyle = "#e6d2ae";
    ctx.beginPath();
    ctx.moveTo(0, 314);
    ctx.quadraticCurveTo(640, 286, 1280, 314);
    ctx.lineTo(1280, 326);
    ctx.quadraticCurveTo(640, 298, 0, 326);
    ctx.closePath();
    ctx.fill();

    // Lower arena podium wall (heavy stone masonry)
    ctx.fillStyle = gradV(ctx, 300, 412, [
      [0, "#9e8868"],
      [0.4, "#7a664c"],
      [1, "#4e3f2d"],
    ]);
    ctx.beginPath();
    ctx.moveTo(0, 324);
    ctx.quadraticCurveTo(640, 296, 1280, 324);
    ctx.lineTo(1280, 412);
    ctx.lineTo(0, 412);
    ctx.closePath();
    ctx.fill();

    // Masonry stone blocks with sunlit top & shadowed joints
    for (let row = 0; row < 4; row++) {
      const yOff = 328 + row * 22;
      const offset = (row % 2) * 32;
      for (let x = -offset; x < VW; x += 64) {
        const arc = -Math.cos(((x + 32 - 640) / 640) * 1.45) * 18;
        const shade = (rng() - 0.5) * 18;
        ctx.fillStyle = `rgb(${Math.round(134 + shade)},${Math.round(114 + shade * 0.9)},${Math.round(84 + shade * 0.7)})`;
        ctx.fillRect(x + 2, yOff + arc, 60, 19);
        ctx.fillStyle = "rgba(255,244,218,0.14)";
        ctx.fillRect(x + 2, yOff + arc, 60, 3);
        ctx.fillStyle = "rgba(20,14,10,0.28)";
        ctx.fillRect(x + 2, yOff + arc + 16, 60, 3);
      }
    }

    // Main vaulted gladiator gate arches
    for (const gx of [280, 640, 1000]) {
      const isCenter = gx === 640;
      const gw = isCenter ? 52 : 34;
      const gh = isCenter ? 76 : 56;
      const gy = 408;
      ctx.fillStyle = "#1f1812";
      ctx.beginPath();
      ctx.moveTo(gx - gw, gy);
      ctx.lineTo(gx - gw, gy - gh + gw * 0.7);
      ctx.arc(gx, gy - gh + gw * 0.7, gw, Math.PI, 0, false);
      ctx.lineTo(gx + gw, gy);
      ctx.closePath();
      ctx.fill();
      // Iron portcullis bars
      ctx.strokeStyle = "rgba(92,84,74,0.85)";
      ctx.lineWidth = 3;
      for (let bx = gx - gw + 10; bx <= gx + gw - 10; bx += 12) {
        ctx.beginPath();
        ctx.moveTo(bx, gy - gh + 10);
        ctx.lineTo(bx, gy);
        ctx.stroke();
      }
      ctx.strokeStyle = "#d9c298";
      ctx.lineWidth = 4;
      ctx.beginPath();
      ctx.arc(gx, gy - gh + gw * 0.7, gw + 2, Math.PI, 0, false);
      ctx.stroke();
    }

    // Trailing ivy vines draped down stone wall
    for (const vx of [118, 212, 466, 814, 1082, 1184]) {
      ctx.strokeStyle = "#2d592e";
      ctx.lineWidth = 2.5;
      ctx.beginPath();
      ctx.moveTo(vx, 314);
      ctx.bezierCurveTo(vx - 12, 344, vx + 14, 368, vx - 4, 396);
      ctx.stroke();
      for (let k = 0; k < 8; k++) {
        ctx.fillStyle = k % 2 ? "#46803d" : "#2f5f2e";
        ctx.beginPath();
        ctx.ellipse(vx + (rng() - 0.5) * 18, 318 + k * 10, 6, 4, rng() * Math.PI, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    // Sun-baked sandy arena floor
    ctx.fillStyle = gradV(ctx, 396, VH, [
      [0, "#d8b072"],
      [0.34, "#c99a59"],
      [0.72, "#a97b3f"],
      [1, "#6f4d24"],
    ]);
    ctx.fillRect(0, 396, VW, VH - 396);

    // Lightened center sunlight oval
    const floorSun = ctx.createRadialGradient(640, 520, 40, 640, 535, 560);
    floorSun.addColorStop(0, "rgba(255,244,200,0.34)");
    floorSun.addColorStop(0.65, "rgba(255,220,145,0.06)");
    floorSun.addColorStop(1, "rgba(42,24,8,0.42)");
    ctx.fillStyle = floorSun;
    ctx.fillRect(0, 396, VW, VH - 396);

    // Textured sand ripples, pebbles, scuffs
    drawGroundNoise(ctx, rng, 406, 220, [
      "rgba(255,232,184,0.22)",
      "rgba(128,88,42,0.18)",
      "rgba(78,52,24,0.22)",
      "rgba(166,138,94,0.25)",
    ], 18, 4.5);

    // Weathered flagstone curb along wall base
    for (let x = 0; x < VW; x += 48) {
      ctx.fillStyle = rng() > 0.5 ? "#9c8767" : "#887458";
      ctx.fillRect(x + 1, 396, 46, 13);
      ctx.fillStyle = "rgba(255,245,220,0.22)";
      ctx.fillRect(x + 1, 396, 46, 3);
    }

    // Ornate golden-chalked perspective duel circle
    ctx.save();
    ctx.strokeStyle = "rgba(255,238,182,0.62)";
    ctx.lineWidth = 7;
    ctx.beginPath();
    ctx.ellipse(640, 542, 468, 122, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = "rgba(92,58,20,0.35)";
    ctx.lineWidth = 3;
    ctx.setLineDash([22, 14]);
    ctx.beginPath();
    ctx.ellipse(640, 542, 434, 108, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.strokeStyle = "rgba(255,238,182,0.52)";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.ellipse(640, 542, 114, 31, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.beginPath();
    ctx.moveTo(640, 420);
    ctx.lineTo(640, 664);
    ctx.stroke();
    // Crossed swords emblem
    ctx.strokeStyle = "rgba(255,238,182,0.48)";
    ctx.lineWidth = 5.5;
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(604, 526);
    ctx.lineTo(676, 558);
    ctx.moveTo(676, 526);
    ctx.lineTo(604, 558);
    ctx.stroke();
    ctx.restore();

    // Grass tufts around outer stones
    for (const [gx, gy, gs] of [[46, 412, 1.0], [190, 410, 0.85], [472, 412, 0.78], [806, 412, 0.82], [1088, 410, 0.9], [1234, 412, 1.05]]) {
      drawGrassTuft(ctx, gx, gy, gs, "#477535", "#8cc25d");
    }

    // Banner poles & 4 carved stone brazier pillars
    for (const px of [78, 1202]) {
      ctx.fillStyle = "#3c291b";
      ctx.fillRect(px - 4, 214, 8, 198);
      ctx.fillStyle = "#f2c94c";
      ctx.beginPath();
      ctx.arc(px, 210, 8, 0, Math.PI * 2);
      ctx.fill();
    }
    for (const [bx, by, bw, bh] of [[156, 418, 46, 128], [412, 404, 38, 108], [868, 404, 38, 108], [1124, 418, 46, 128]]) {
      ctx.fillStyle = "rgba(0,0,0,0.28)";
      ctx.beginPath();
      ctx.ellipse(bx, by + 4, bw * 0.72, 9, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#a89272";
      ctx.fillRect(bx - bw / 2, by - bh, bw, bh);
      ctx.fillStyle = "rgba(255,244,218,0.25)";
      ctx.fillRect(bx - bw / 2, by - bh, bw * 0.28, bh);
      ctx.fillStyle = "rgba(40,28,16,0.32)";
      ctx.fillRect(bx + bw * 0.16, by - bh, bw * 0.34, bh);
      ctx.fillStyle = "#cbb592";
      ctx.fillRect(bx - bw * 0.64, by - bh - 12, bw * 1.28, 14);
      // Iron brazier bowl
      ctx.fillStyle = "#2b2522";
      ctx.beginPath();
      ctx.moveTo(bx - bw * 0.52, by - bh - 12);
      ctx.lineTo(bx + bw * 0.52, by - bh - 12);
      ctx.lineTo(bx + bw * 0.34, by - bh - 2);
      ctx.lineTo(bx - bw * 0.34, by - bh - 2);
      ctx.closePath();
      ctx.fill();
    }
  }

  function animateColosseum(ctx, t, particles) {
    // Diagonal volumetric sunbeams
    ctx.save();
    for (let i = 0; i < 3; i++) {
      const x = 680 + i * 165 + Math.sin(t * 0.28 + i) * 18;
      const g = ctx.createLinearGradient(x, 0, x - 260, 560);
      g.addColorStop(0, "rgba(255,246,198,0.14)");
      g.addColorStop(0.65, "rgba(255,232,160,0.05)");
      g.addColorStop(1, "rgba(255,232,160,0)");
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x + 90, 0);
      ctx.lineTo(x - 220, 560);
      ctx.lineTo(x - 360, 560);
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();

    // Drifting sunlit clouds
    drawCloudShape(ctx, ((t * 14 + 140) % 1560) - 140, 78, 1.05, "rgba(255,252,246,0.78)", "rgba(182,208,236,0.45)");
    drawCloudShape(ctx, ((t * 9 + 760) % 1560) - 140, 126, 0.82, "rgba(255,250,242,0.68)", "rgba(182,208,236,0.38)");

    // Distant soaring birds
    ctx.strokeStyle = "rgba(42,38,32,0.58)";
    ctx.lineWidth = 2;
    for (let i = 0; i < 4; i++) {
      const bx = ((t * (22 + i * 5) + i * 310) % 1460) - 90;
      const by = 110 + i * 24 + Math.sin(t * 2 + i) * 6;
      const flap = Math.sin(t * 6.5 + i * 1.9) * 5;
      ctx.beginPath();
      ctx.moveTo(bx - 10, by + flap);
      ctx.quadraticCurveTo(bx - 4, by - 4, bx, by);
      ctx.quadraticCurveTo(bx + 4, by - 4, bx + 10, by + flap);
      ctx.stroke();
    }

    // Waving crimson & sapphire banners
    drawWavingBanner(ctx, 80, 224, 96, 46, "#c4302b", "#f5ca5c", t, 0, 1);
    drawWavingBanner(ctx, 1200, 224, 96, 46, "#2868b8", "#e0edff", t, 1.7, -1);

    // 4 braziers with flickering fire + warm pulsing pools on sand
    for (const [bx, by, bw, bh, ph] of [
      [156, 418, 46, 128, 0.2],
      [412, 404, 38, 108, 1.8],
      [868, 404, 38, 108, 3.1],
      [1124, 418, 46, 128, 4.7],
    ]) {
      const pulse = 0.16 + Math.sin(t * 7 + ph) * 0.04;
      const pool = ctx.createRadialGradient(bx, by + 6, 4, bx, by + 6, 86);
      pool.addColorStop(0, `rgba(255,152,48,${pulse.toFixed(2)})`);
      pool.addColorStop(1, "rgba(255,120,20,0)");
      ctx.fillStyle = pool;
      ctx.beginPath();
      ctx.ellipse(bx, by + 6, 86, 24, 0, 0, Math.PI * 2);
      ctx.fill();
      drawFlame(ctx, bx, by - bh - 12, bw / 40, t, ph, "rgb(255,96,24)", "#ffc83d", "#fff8c8");
    }

    // Rising embers
    for (const p of particles) {
      p.y -= p.vy * 0.6;
      p.x += Math.sin(t * 2 + p.phase) * 0.35;
      if (p.y < 140) {
        p.y = 430 + Math.random() * 80;
        p.x = Math.random() * VW;
      }
      ctx.fillStyle = `rgba(255,214,110,${(0.35 + Math.sin(t * 4 + p.phase) * 0.3).toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  2. REDWOOD SANCTUARY
  // ═══════════════════════════════════════════════════════════════════════
  function drawPine(ctx, x, baseY, h, col1, col2) {
    ctx.fillStyle = "#3b2619";
    ctx.fillRect(x - h * 0.05, baseY - h * 0.25, h * 0.1, h * 0.27);
    const tiers = 4;
    for (let i = 0; i < tiers; i++) {
      const p = i / tiers;
      const w = h * (0.42 - p * 0.26);
      const yBot = baseY - h * (0.14 + p * 0.6);
      const yTop = yBot - h * (0.34 - p * 0.06);
      ctx.fillStyle = i % 2 === 0 ? col1 : col2;
      ctx.beginPath();
      ctx.moveTo(x, yTop);
      ctx.lineTo(x + w, yBot);
      ctx.lineTo(x - w, yBot);
      ctx.closePath();
      ctx.fill();
    }
  }

  function buildForest(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 420, [
      [0, "#103128"],
      [0.36, "#235c47"],
      [0.72, "#599870"],
      [1, "#b4dfb0"],
    ]);
    ctx.fillRect(0, 0, VW, 420);

    // Misty distant forested mountains
    fillMountainRidge(ctx, [
      [0, 310], [160, 210], [340, 266], [540, 178], [720, 224], [890, 162], [1080, 240], [1280, 198], [1280, 380], [0, 380],
    ], "rgba(32,74,56,0.55)");

    // Distant cliff behind waterfall
    fillMountainRidge(ctx, [
      [440, 370], [490, 190], [560, 160], [720, 164], [790, 200], [840, 370],
    ], "#4d5952");
    ctx.fillStyle = "rgba(180,220,196,0.16)";
    ctx.fillRect(0, 260, VW, 120);

    // Background giant redwood trunks
    for (let i = 0; i < 12; i++) {
      const tx = 40 + i * 112 + (rng() - 0.5) * 40;
      if (tx > 500 && tx < 780) continue;
      const tw = 24 + rng() * 28;
      ctx.fillStyle = i % 2 === 0 ? "rgba(54,36,28,0.55)" : "rgba(42,28,22,0.45)";
      ctx.fillRect(tx - tw / 2, 0, tw, 390);
    }

    // Layered pine treeline
    for (let i = 0; i < 20; i++) {
      const px = i * 68 + (rng() - 0.5) * 20;
      if (px > 545 && px < 735) continue;
      drawPine(ctx, px, 388, 120 + rng() * 90, "#1d4f38", "#276646");
    }

    // Foreground hero redwood trunks framing left & right
    for (const [tx, tw] of [[54, 72], [164, 48], [1116, 48], [1228, 76]]) {
      const tg = ctx.createLinearGradient(tx - tw / 2, 0, tx + tw / 2, 0);
      tg.addColorStop(0, "#2b1a12");
      tg.addColorStop(0.35, "#6b412c");
      tg.addColorStop(0.65, "#4e2e1f");
      tg.addColorStop(1, "#22140d");
      ctx.fillStyle = tg;
      ctx.fillRect(tx - tw / 2, 0, tw, 430);
      // Bark striations
      ctx.strokeStyle = "rgba(25,14,10,0.45)";
      ctx.lineWidth = 2;
      for (let b = -tw * 0.35; b < tw * 0.35; b += 11) {
        ctx.beginPath();
        ctx.moveTo(tx + b, 0);
        ctx.lineTo(tx + b + (rng() - 0.5) * 6, 420);
        ctx.stroke();
      }
    }

    // Sparkling turquoise brook pond beneath waterfall
    ctx.fillStyle = gradV(ctx, 355, 426, [
      [0, "#2d92a8"],
      [0.5, "#1f6e8a"],
      [1, "#184e63"],
    ]);
    ctx.beginPath();
    ctx.ellipse(640, 392, 460, 42, 0, 0, Math.PI * 2);
    ctx.fill();

    // Mossy stone-arch footbridge crossing the brook
    ctx.fillStyle = "#6c7366";
    ctx.beginPath();
    ctx.moveTo(478, 396);
    ctx.quadraticCurveTo(640, 344, 802, 396);
    ctx.lineTo(802, 412);
    ctx.quadraticCurveTo(640, 372, 478, 412);
    ctx.closePath();
    ctx.fill();
    ctx.strokeStyle = "#485042";
    ctx.lineWidth = 3;
    ctx.stroke();
    ctx.fillStyle = "#3f7d41";
    ctx.beginPath();
    ctx.ellipse(540, 370, 26, 7, -0.2, 0, Math.PI * 2);
    ctx.ellipse(738, 370, 24, 7, 0.2, 0, Math.PI * 2);
    ctx.fill();

    // Glowing emerald runestones
    for (const [rx, ry, rh] of [[248, 408, 62], [1032, 408, 62]]) {
      ctx.fillStyle = "#56615a";
      ctx.beginPath();
      ctx.moveTo(rx - 18, ry);
      ctx.lineTo(rx - 14, ry - rh + 12);
      ctx.lineTo(rx, ry - rh);
      ctx.lineTo(rx + 15, ry - rh + 14);
      ctx.lineTo(rx + 18, ry);
      ctx.closePath();
      ctx.fill();
      ctx.strokeStyle = "#68ffb8";
      ctx.lineWidth = 2.5;
      ctx.beginPath();
      ctx.moveTo(rx, ry - rh + 14);
      ctx.lineTo(rx - 6, ry - rh * 0.55);
      ctx.lineTo(rx + 6, ry - rh * 0.35);
      ctx.lineTo(rx, ry - 12);
      ctx.stroke();
    }

    // Lush mossy forest clearing floor
    ctx.fillStyle = gradV(ctx, 404, VH, [
      [0, "#628246"],
      [0.32, "#7f6e4b"],
      [0.72, "#5b4f34"],
      [1, "#323020"],
    ]);
    ctx.fillRect(0, 404, VW, VH - 404);

    // Wavy grassy bank borders
    ctx.fillStyle = "#4b7b3e";
    ctx.beginPath();
    ctx.moveTo(0, 404);
    ctx.quadraticCurveTo(220, 428, 430, 408);
    ctx.lineTo(430, 444);
    ctx.lineTo(0, 488);
    ctx.closePath();
    ctx.fill();
    ctx.beginPath();
    ctx.moveTo(1280, 404);
    ctx.quadraticCurveTo(1060, 428, 850, 408);
    ctx.lineTo(850, 444);
    ctx.lineTo(1280, 488);
    ctx.closePath();
    ctx.fill();

    // Rich ground moss & soil variation
    drawGroundNoise(ctx, rng, 412, 210, [
      "rgba(96,144,68,0.28)",
      "rgba(138,108,68,0.22)",
      "rgba(42,34,20,0.24)",
      "rgba(164,152,118,0.2)",
    ], 16, 4.5);

    // Stepping-stone forest duel circle
    const ringCount = 28;
    for (let i = 0; i < ringCount; i++) {
      const ang = (Math.PI * 2 * i) / ringCount;
      const sx = 640 + Math.cos(ang) * 452;
      const sy = 542 + Math.sin(ang) * 116;
      ctx.fillStyle = i % 2 === 0 ? "#8a9184" : "#737b6f";
      ctx.beginPath();
      ctx.ellipse(sx, sy, 22, 8.5, 0, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "rgba(220,248,200,0.22)";
      ctx.beginPath();
      ctx.ellipse(sx, sy - 2, 16, 4, 0, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.strokeStyle = "rgba(182,255,198,0.38)";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.ellipse(640, 542, 108, 28, 0, 0, Math.PI * 2);
    ctx.stroke();

    // Grass & colorful wildflowers around clearing
    const flowerCols = ["#ff7b7b", "#ffe36b", "#fff5dc", "#b59eff"];
    for (let i = 0; i < 24; i++) {
      const fx = rng() < 0.5 ? 20 + rng() * 340 : 920 + rng() * 340;
      const fy = 418 + rng() * 250;
      drawGrassTuft(ctx, fx, fy, 0.72 + rng() * 0.45, "#2f6b32", flowerCols[i % flowerCols.length]);
    }

    // Lush overhanging top canopy framing
    for (let i = 0; i < 18; i++) {
      ctx.fillStyle = i % 2 === 0 ? "#18422f" : "#225c40";
      ctx.beginPath();
      ctx.ellipse(i * 78 + (rng() - 0.5) * 30, 12 + rng() * 26, 76, 42, 0, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  function animateForest(ctx, t, particles) {
    // Diagonal forest god-rays
    ctx.save();
    for (let i = 0; i < 4; i++) {
      const x = 180 + i * 240 + Math.sin(t * 0.35 + i) * 20;
      const g = ctx.createLinearGradient(x, 0, x + 160, 520);
      g.addColorStop(0, "rgba(232,255,190,0.16)");
      g.addColorStop(0.65, "rgba(182,240,160,0.06)");
      g.addColorStop(1, "rgba(182,240,160,0)");
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x + 76, 0);
      ctx.lineTo(x + 250, 540);
      ctx.lineTo(x + 110, 540);
      ctx.closePath();
      ctx.fill();
    }
    ctx.restore();

    // Animated waterfall streams
    const wf = ctx.createLinearGradient(600, 165, 680, 390);
    wf.addColorStop(0, "rgba(210,248,255,0.88)");
    wf.addColorStop(0.5, "rgba(128,224,242,0.72)");
    wf.addColorStop(1, "rgba(235,252,255,0.92)");
    ctx.fillStyle = wf;
    ctx.fillRect(610, 174, 60, 212);
    ctx.fillStyle = "rgba(255,255,255,0.52)";
    for (let i = 0; i < 7; i++) {
      const y = 178 + ((t * 140 + i * 38) % 200);
      ctx.fillRect(616 + (i * 8) % 44, y, 5, 22);
    }
    // Animated waterfall mist spray
    for (let i = 0; i < 5; i++) {
      const r = 20 + Math.sin(t * 3.5 + i) * 7;
      ctx.fillStyle = "rgba(235,252,255,0.34)";
      ctx.beginPath();
      ctx.arc(604 + i * 18, 382 + Math.cos(t * 4 + i) * 3, r, 0, Math.PI * 2);
      ctx.fill();
    }

    // Pulsing runestone glow
    const glow = 0.24 + Math.sin(t * 2.8) * 0.1;
    for (const rx of [248, 1032]) {
      const rg = ctx.createRadialGradient(rx, 378, 4, rx, 378, 52);
      rg.addColorStop(0, `rgba(104,255,184,${glow.toFixed(2)})`);
      rg.addColorStop(1, "rgba(104,255,184,0)");
      ctx.fillStyle = rg;
      ctx.beginPath();
      ctx.arc(rx, 378, 52, 0, Math.PI * 2);
      ctx.fill();
    }

    // Golden fireflies & drifting leaves
    for (const p of particles) {
      p.x += Math.sin(t * 1.4 + p.phase) * 0.7;
      p.y += Math.cos(t * 1.1 + p.phase) * 0.35;
      if (p.leaf) {
        p.y += 0.45;
        p.x += 0.35;
        if (p.y > VH) { p.y = -10; p.x = Math.random() * VW; }
        ctx.save();
        ctx.translate(p.x, p.y);
        ctx.rotate(t * 1.6 + p.phase);
        ctx.fillStyle = p.color;
        ctx.beginPath();
        ctx.ellipse(0, 0, 5, 2.5, 0, 0, Math.PI * 2);
        ctx.fill();
        ctx.restore();
      } else {
        const a = 0.3 + (Math.sin(t * 3.8 + p.phase) * 0.5 + 0.5) * 0.65;
        ctx.fillStyle = `rgba(220,255,130,${a.toFixed(2)})`;
        ctx.beginPath();
        ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  3. EMERALD COVE
  // ═══════════════════════════════════════════════════════════════════════
  function drawPalm(ctx, x, baseY, lean, h) {
    ctx.strokeStyle = "#6e4e31";
    ctx.lineWidth = 14;
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(x, baseY);
    ctx.quadraticCurveTo(x + lean * 0.6, baseY - h * 0.5, x + lean, baseY - h);
    ctx.stroke();
    ctx.strokeStyle = "#8c6742";
    ctx.lineWidth = 6;
    ctx.stroke();
    const tx = x + lean;
    const ty = baseY - h;
    for (const [ang, len] of [[-2.7, 68], [-2.1, 74], [-1.3, 60], [-0.4, 72], [0.25, 68], [0.78, 56]]) {
      ctx.fillStyle = ang < -1 ? "#2b7a4b" : "#3a995d";
      ctx.beginPath();
      ctx.moveTo(tx, ty);
      ctx.quadraticCurveTo(
        tx + Math.cos(ang) * len * 0.55,
        ty + Math.sin(ang) * len * 0.55 - 14,
        tx + Math.cos(ang) * len,
        ty + Math.sin(ang) * len + 18,
      );
      ctx.quadraticCurveTo(
        tx + Math.cos(ang) * len * 0.45,
        ty + Math.sin(ang) * len * 0.45 + 6,
        tx,
        ty,
      );
      ctx.fill();
    }
  }

  function buildCoast(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 300, [
      [0, "#1072a8"],
      [0.42, "#45b5de"],
      [0.78, "#9ce2f2"],
      [1, "#fce5b8"],
    ]);
    ctx.fillRect(0, 0, VW, 305);

    const sun = ctx.createRadialGradient(640, 224, 18, 640, 224, 240);
    sun.addColorStop(0, "rgba(255,250,214,0.96)");
    sun.addColorStop(0.35, "rgba(255,224,148,0.45)");
    sun.addColorStop(1, "rgba(255,224,148,0)");
    ctx.fillStyle = sun;
    ctx.fillRect(0, 0, VW, 340);

    // Distant volcanic island headland (right) with lighthouse
    fillMountainRidge(ctx, [
      [880, 302], [960, 244], [1060, 212], [1160, 222], [1280, 248], [1280, 312], [880, 312],
    ], "#4f6d63");
    // Red-and-white striped lighthouse
    const lx = 1094, ly = 218;
    for (let s = 0; s < 5; s++) {
      ctx.fillStyle = s % 2 === 0 ? "#f7f3eb" : "#c83b2e";
      const w0 = 26 - s * 2.2;
      const w1 = 26 - (s + 1) * 2.2;
      const y0 = ly - s * 18;
      ctx.beginPath();
      ctx.moveTo(lx - w0 / 2, y0);
      ctx.lineTo(lx + w0 / 2, y0);
      ctx.lineTo(lx + w1 / 2, y0 - 18);
      ctx.lineTo(lx - w1 / 2, y0 - 18);
      ctx.closePath();
      ctx.fill();
    }
    ctx.fillStyle = "#2b3038";
    ctx.fillRect(lx - 11, ly - 102, 22, 12);
    ctx.fillStyle = "#fff4a8";
    ctx.fillRect(lx - 8, ly - 99, 16, 8);
    ctx.fillStyle = "#c83b2e";
    ctx.beginPath();
    ctx.moveTo(lx - 13, ly - 102);
    ctx.lineTo(lx, ly - 118);
    ctx.lineTo(lx + 13, ly - 102);
    ctx.closePath();
    ctx.fill();

    // Distant misty headland (left)
    fillMountainRidge(ctx, [[0, 304], [140, 250], [280, 266], [390, 304]], "rgba(74,112,118,0.48)");

    // Turquoise ocean
    ctx.fillStyle = gradV(ctx, 294, 424, [
      [0, "#107da6"],
      [0.38, "#189ec0"],
      [0.75, "#42c4cf"],
      [1, "#8ce0d8"],
    ]);
    ctx.fillRect(0, 294, VW, 134);

    // Golden wet-to-dry tropical beach floor
    ctx.fillStyle = gradV(ctx, 408, VH, [
      [0, "#c8a472"],
      [0.14, "#ebd096"],
      [0.54, "#d8b474"],
      [1, "#9f7b44"],
    ]);
    ctx.beginPath();
    ctx.moveTo(0, 412);
    ctx.quadraticCurveTo(320, 396, 640, 416);
    ctx.quadraticCurveTo(960, 434, 1280, 404);
    ctx.lineTo(1280, VH);
    ctx.lineTo(0, VH);
    ctx.closePath();
    ctx.fill();

    // Sand texture, shells, driftwood
    drawGroundNoise(ctx, rng, 426, 200, [
      "rgba(255,244,210,0.28)",
      "rgba(156,120,66,0.2)",
      "rgba(120,86,42,0.16)",
    ], 18, 3.8);

    // Weathered timber dock pilings (left & right)
    for (const [px, py, ph] of [[126, 430, 88], [186, 422, 74], [1096, 426, 76], [1156, 436, 92]]) {
      ctx.fillStyle = "#5c422a";
      ctx.fillRect(px - 10, py - ph, 20, ph);
      ctx.fillStyle = "#7a5b3b";
      ctx.fillRect(px - 10, py - ph, 7, ph);
      ctx.fillStyle = "#3f2c1b";
      ctx.beginPath();
      ctx.ellipse(px, py - ph, 10, 4, 0, 0, Math.PI * 2);
      ctx.fill();
    }
    // Rope swag between pilings
    ctx.strokeStyle = "#c9a66b";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.moveTo(126, 366);
    ctx.quadraticCurveTo(156, 386, 186, 368);
    ctx.moveTo(1096, 372);
    ctx.quadraticCurveTo(1126, 392, 1156, 368);
    ctx.stroke();

    // Rope-staked coastal duel ring
    ctx.strokeStyle = "rgba(255,250,232,0.74)";
    ctx.lineWidth = 6;
    ctx.beginPath();
    ctx.ellipse(640, 544, 456, 118, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = "rgba(130,96,52,0.34)";
    ctx.lineWidth = 3;
    ctx.setLineDash([16, 12]);
    ctx.beginPath();
    ctx.ellipse(640, 544, 422, 104, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.strokeStyle = "rgba(255,250,232,0.5)";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.ellipse(640, 544, 106, 28, 0, 0, Math.PI * 2);
    ctx.stroke();

    // Framing tropical palms
    drawPalm(ctx, 32, 468, 52, 236);
    drawPalm(ctx, 1248, 474, -56, 244);
  }

  function animateCoast(ctx, t) {
    // Drifting clouds & seagulls
    drawCloudShape(ctx, ((t * 12 + 80) % 1560) - 140, 74, 1.0, "rgba(255,252,246,0.82)", "rgba(160,210,232,0.4)");
    drawCloudShape(ctx, ((t * 8 + 700) % 1560) - 140, 120, 0.78, "rgba(255,250,242,0.7)", "rgba(160,210,232,0.35)");
    ctx.strokeStyle = "rgba(255,255,255,0.82)";
    ctx.lineWidth = 2.2;
    for (let i = 0; i < 4; i++) {
      const gx = ((t * (26 + i * 4) + i * 280) % 1460) - 90;
      const gy = 92 + i * 28 + Math.sin(t * 2.2 + i) * 7;
      const flap = Math.sin(t * 6 + i) * 6;
      ctx.beginPath();
      ctx.moveTo(gx - 11, gy + flap);
      ctx.quadraticCurveTo(gx - 4, gy - 4, gx, gy);
      ctx.quadraticCurveTo(gx + 4, gy - 4, gx + 11, gy + flap);
      ctx.stroke();
    }

    // Sweeping lighthouse beam
    const sweep = Math.sin(t * 0.75) * 0.55;
    ctx.save();
    ctx.translate(1094, 124);
    ctx.rotate(sweep);
    const beam = ctx.createLinearGradient(0, 0, -340, 0);
    beam.addColorStop(0, "rgba(255,248,180,0.46)");
    beam.addColorStop(1, "rgba(255,248,180,0)");
    ctx.fillStyle = beam;
    ctx.beginPath();
    ctx.moveTo(0, -5);
    ctx.lineTo(-340, -54);
    ctx.lineTo(-340, 54);
    ctx.lineTo(0, 5);
    ctx.closePath();
    ctx.fill();
    ctx.restore();

    // Distant bobbing sailboat
    const sx = 320 + Math.sin(t * 0.25) * 34;
    const sy = 314 + Math.sin(t * 1.9) * 3;
    ctx.fillStyle = "#5c3820";
    ctx.beginPath();
    ctx.moveTo(sx - 18, sy);
    ctx.lineTo(sx + 20, sy);
    ctx.lineTo(sx + 13, sy + 8);
    ctx.lineTo(sx - 12, sy + 8);
    ctx.closePath();
    ctx.fill();
    ctx.fillStyle = "#fff8eb";
    ctx.beginPath();
    ctx.moveTo(sx - 1, sy - 32);
    ctx.lineTo(sx + 16, sy - 2);
    ctx.lineTo(sx - 1, sy - 2);
    ctx.closePath();
    ctx.fill();

    // Shimmering sun reflection ripples on the water
    ctx.fillStyle = "rgba(255,248,200,0.42)";
    for (let i = 0; i < 14; i++) {
      const y = 304 + i * 7.5;
      const w = 44 + i * 16 + Math.sin(t * 3 + i) * 18;
      ctx.fillRect(640 - w / 2 + Math.cos(t * 2 + i) * 12, y, w, 2.5);
    }

    // Rolling whitecap surf edge lapping onto beach
    const waveShift = Math.sin(t * 1.65) * 7;
    ctx.strokeStyle = "rgba(255,255,255,0.78)";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.moveTo(0, 408 + waveShift);
    ctx.quadraticCurveTo(320, 392 + waveShift, 640, 412 + waveShift);
    ctx.quadraticCurveTo(960, 430 + waveShift, 1280, 400 + waveShift);
    ctx.stroke();

    // Warm harbor lanterns on dock pilings
    drawFlame(ctx, 126, 338, 0.55, t, 0.3, "rgb(255,152,48)", "#ffe078", "#fffbe0");
    drawFlame(ctx, 1156, 340, 0.55, t, 2.1, "rgb(255,152,48)", "#ffe078", "#fffbe0");
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  4. AURORA FROST PEAK
  // ═══════════════════════════════════════════════════════════════════════
  function buildFrost(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 410, [
      [0, "#0b1730"],
      [0.36, "#173059"],
      [0.72, "#2f5a8c"],
      [1, "#a6cceb"],
    ]);
    ctx.fillRect(0, 0, VW, 415);
    drawStars(ctx, rng, 110, 260);

    // Jagged snow-capped alpine peaks
    fillMountainRidge(ctx, [
      [0, 390], [110, 178], [220, 270], [380, 146], [530, 262], [680, 188], [840, 140],
      [990, 250], [1140, 166], [1280, 232], [1280, 405], [0, 405],
    ], "#4d6d96");
    // Sun/moonlit snow caps
    for (const [px, py, w] of [[110, 178, 52], [380, 146, 64], [680, 188, 50], [840, 140, 72], [1140, 166, 56]]) {
      fillMountainRidge(ctx, [
        [px, py], [px + w, py + w * 0.85], [px + w * 0.25, py + w * 0.72], [px - w * 0.15, py + w * 0.9], [px - w * 0.7, py + w * 0.78],
      ], "rgba(232,244,255,0.88)");
    }

    // Snow-laden spruce trees
    for (let i = 0; i < 18; i++) {
      const px = i * 76 + (rng() - 0.5) * 18;
      if (px > 480 && px < 800) continue;
      drawPine(ctx, px, 408, 96 + rng() * 68, "#294661", "#d6e9f8");
    }

    // Cozy distant timber ski lodge with glowing amber windows
    const sx = 640, sy = 382;
    ctx.fillStyle = "#4d3629";
    ctx.fillRect(sx - 68, sy - 42, 136, 44);
    ctx.fillStyle = "#d9ecfa";
    ctx.beginPath();
    ctx.moveTo(sx - 82, sy - 38);
    ctx.lineTo(sx, sy - 76);
    ctx.lineTo(sx + 82, sy - 38);
    ctx.closePath();
    ctx.fill();
    for (const wx of [-46, -20, 10, 36]) {
      ctx.fillStyle = "#ffca5c";
      ctx.fillRect(sx + wx, sy - 28, 14, 16);
    }

    // Glowing cyan ice crystal spires framing the arena
    for (const [ix, iy, h, w] of [[116, 434, 128, 36], [202, 424, 92, 26], [1078, 424, 96, 28], [1164, 436, 132, 38]]) {
      const cg = ctx.createLinearGradient(ix - w, iy - h, ix + w, iy);
      cg.addColorStop(0, "rgba(216,250,255,0.92)");
      cg.addColorStop(0.5, "rgba(96,204,242,0.82)");
      cg.addColorStop(1, "rgba(42,102,168,0.9)");
      ctx.fillStyle = cg;
      ctx.beginPath();
      ctx.moveTo(ix - w * 0.5, iy);
      ctx.lineTo(ix - w * 0.25, iy - h * 0.72);
      ctx.lineTo(ix, iy - h);
      ctx.lineTo(ix + w * 0.35, iy - h * 0.65);
      ctx.lineTo(ix + w * 0.5, iy);
      ctx.closePath();
      ctx.fill();
      ctx.strokeStyle = "rgba(255,255,255,0.68)";
      ctx.lineWidth = 2;
      ctx.stroke();
    }

    // Snowbank floor
    ctx.fillStyle = gradV(ctx, 396, VH, [
      [0, "#d9ecfa"],
      [0.36, "#b8d4ee"],
      [0.75, "#7e9fc2"],
      [1, "#496588"],
    ]);
    ctx.fillRect(0, 396, VW, VH - 396);
    drawGroundNoise(ctx, rng, 404, 160, ["rgba(255,255,255,0.34)", "rgba(92,130,174,0.2)"], 22, 5);

    // Translucent frozen-ice duel circle with cracks
    const ice = ctx.createRadialGradient(640, 540, 20, 640, 540, 460);
    ice.addColorStop(0, "rgba(182,240,255,0.72)");
    ice.addColorStop(0.7, "rgba(116,188,232,0.62)");
    ice.addColorStop(1, "rgba(62,126,186,0.58)");
    ctx.fillStyle = ice;
    ctx.beginPath();
    ctx.ellipse(640, 542, 460, 120, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = "rgba(255,255,255,0.82)";
    ctx.lineWidth = 5;
    ctx.stroke();
    // Subtle ice fracture lines
    ctx.strokeStyle = "rgba(255,255,255,0.45)";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(410, 520); ctx.lineTo(482, 544); ctx.lineTo(540, 532);
    ctx.moveTo(760, 560); ctx.lineTo(836, 540); ctx.lineTo(880, 562);
    ctx.moveTo(620, 468); ctx.lineTo(652, 512); ctx.lineTo(638, 560);
    ctx.stroke();
  }

  function animateFrost(ctx, t, particles) {
    // Rippling Northern Lights (Aurora Borealis)
    ctx.save();
    for (let band = 0; band < 3; band++) {
      const baseY = 92 + band * 44;
      ctx.beginPath();
      for (let x = 0; x <= VW; x += 32) {
        const y = baseY + Math.sin(x * 0.0045 + t * 0.65 + band * 1.6) * 28 + Math.cos(x * 0.009 - t * 0.4) * 12;
        if (x === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      }
      ctx.lineTo(VW, baseY - 96);
      ctx.lineTo(0, baseY - 96);
      ctx.closePath();
      const g = ctx.createLinearGradient(0, baseY - 90, 0, baseY + 32);
      g.addColorStop(0, "rgba(0,0,0,0)");
      g.addColorStop(0.55, band === 1 ? "rgba(96,245,255,0.22)" : band === 2 ? "rgba(164,116,255,0.18)" : "rgba(82,255,176,0.24)");
      g.addColorStop(1, "rgba(0,0,0,0)");
      ctx.fillStyle = g;
      ctx.fill();
    }
    ctx.restore();

    // Subtle aurora reflection shimmer on frozen ice ring
    const shimmer = 0.08 + Math.sin(t * 1.4) * 0.04;
    ctx.fillStyle = `rgba(110,255,212,${shimmer.toFixed(2)})`;
    ctx.beginPath();
    ctx.ellipse(640, 542, 340, 74, 0, 0, Math.PI * 2);
    ctx.fill();

    // 3-depth falling snow
    for (const p of particles) {
      p.y += p.vy;
      p.x += Math.sin(t * 1.2 + p.phase) * 0.65;
      if (p.y > VH + 8) { p.y = -8; p.x = Math.random() * VW; }
      ctx.fillStyle = `rgba(255,255,255,${p.a.toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  5. RED ROCK CANYON
  // ═══════════════════════════════════════════════════════════════════════
  function drawCactus(ctx, x, baseY, s) {
    ctx.save();
    ctx.translate(x, baseY);
    ctx.scale(s, s);
    ctx.fillStyle = "#2b4228";
    ctx.fillRect(-7, -72, 14, 72);
    ctx.beginPath(); ctx.arc(0, -72, 7, Math.PI, 0); ctx.fill();
    ctx.fillRect(-24, -46, 17, 9); ctx.fillRect(-24, -64, 9, 22);
    ctx.beginPath(); ctx.arc(-19.5, -64, 4.5, Math.PI, 0); ctx.fill();
    ctx.fillRect(7, -36, 16, 9); ctx.fillRect(14, -56, 9, 24);
    ctx.beginPath(); ctx.arc(18.5, -56, 4.5, Math.PI, 0); ctx.fill();
    ctx.restore();
  }

  function buildSunset(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 405, [
      [0, "#2c1e58"],
      [0.28, "#7c2d61"],
      [0.56, "#d95d4c"],
      [0.82, "#f6a94b"],
      [1, "#ffe184"],
    ]);
    ctx.fillRect(0, 0, VW, 410);

    // Huge luminous setting sun
    const sg = ctx.createRadialGradient(640, 316, 14, 640, 316, 260);
    sg.addColorStop(0, "rgba(255,252,216,0.98)");
    sg.addColorStop(0.28, "rgba(255,210,104,0.72)");
    sg.addColorStop(0.65, "rgba(255,120,48,0.2)");
    sg.addColorStop(1, "rgba(255,120,48,0)");
    ctx.fillStyle = sg;
    ctx.fillRect(0, 0, VW, 420);
    ctx.fillStyle = "#fff5c2";
    ctx.beginPath();
    ctx.arc(640, 326, 78, 0, Math.PI * 2);
    ctx.fill();

    // Distant Monument Valley mesas & buttes
    fillMountainRidge(ctx, [
      [0, 386], [0, 290], [120, 286], [160, 234], [296, 232], [332, 296], [420, 324],
      [880, 324], [946, 212], [1100, 210], [1142, 292], [1280, 282], [1280, 396], [0, 396],
    ], "#8e3c3b");
    fillMountainRidge(ctx, [
      [0, 404], [140, 344], [260, 356], [340, 312], [440, 316], [486, 376], [800, 376],
      [860, 326], [960, 330], [1040, 368], [1280, 332], [1280, 412], [0, 412],
    ], "#5e2824");

    // Saguaro cacti silhouettes
    drawCactus(ctx, 186, 406, 0.92);
    drawCactus(ctx, 1084, 408, 1.0);
    drawCactus(ctx, 320, 398, 0.56);

    // Sun-baked terracotta canyon floor
    ctx.fillStyle = gradV(ctx, 394, VH, [
      [0, "#d4844a"],
      [0.36, "#b56035"],
      [0.75, "#7e3a20"],
      [1, "#4a1f10"],
    ]);
    ctx.fillRect(0, 394, VW, VH - 394);
    drawGroundNoise(ctx, rng, 404, 190, [
      "rgba(255,204,132,0.2)",
      "rgba(96,38,16,0.25)",
      "rgba(52,18,8,0.24)",
    ], 18, 4.5);

    // Weathered wooden frontier corral fencing
    ctx.fillStyle = "#4d2b18";
    for (let x = 24; x < VW; x += 116) {
      if (x > 490 && x < 790) continue;
      ctx.fillRect(x, 364, 12, 54);
    }
    ctx.fillRect(0, 374, 490, 7);
    ctx.fillRect(0, 392, 490, 7);
    ctx.fillRect(790, 374, 490, 7);
    ctx.fillRect(790, 392, 490, 7);

    // Timber-marked frontier duel circle
    ctx.strokeStyle = "rgba(255,228,168,0.58)";
    ctx.lineWidth = 6;
    ctx.beginPath();
    ctx.ellipse(640, 542, 456, 118, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = "rgba(70,30,14,0.34)";
    ctx.lineWidth = 3;
    ctx.setLineDash([18, 12]);
    ctx.beginPath();
    ctx.ellipse(640, 542, 420, 102, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);

    // Dry scrub brush tufts
    for (const [gx, gy] of [[78, 434], [256, 452], [1024, 456], [1192, 438]]) {
      drawGrassTuft(ctx, gx, gy, 0.9, "#6e5627", "#c4a352");
    }
  }

  function animateSunset(ctx, t, particles) {
    // Warm sunlit clouds drifting past mesas
    drawCloudShape(ctx, ((t * 10 + 180) % 1560) - 140, 118, 1.15, "rgba(255,184,122,0.55)", "rgba(122,42,74,0.35)");
    drawCloudShape(ctx, ((t * 7 + 840) % 1560) - 140, 178, 0.85, "rgba(255,212,138,0.48)", "rgba(140,56,64,0.3)");

    // Soaring hawk silhouette
    const hx = ((t * 28 + 200) % 1480) - 100;
    const hy = 152 + Math.sin(t * 1.4) * 14;
    const flap = Math.sin(t * 3.8) * 5;
    ctx.strokeStyle = "#331410";
    ctx.lineWidth = 2.6;
    ctx.beginPath();
    ctx.moveTo(hx - 18, hy + flap);
    ctx.quadraticCurveTo(hx - 6, hy - 6, hx, hy);
    ctx.quadraticCurveTo(hx + 6, hy - 6, hx + 18, hy + flap);
    ctx.stroke();

    // Glowing frontier oil lanterns on corral posts
    for (const [lx, ly, ph] of [[140, 358, 0.4], [488, 358, 1.9], [792, 358, 3.3], [1184, 358, 4.5]]) {
      drawFlame(ctx, lx, ly, 0.56, t, ph, "rgb(255,112,24)", "#ffdb64", "#fffad6");
    }

    // Warm desert dust motes
    for (const p of particles) {
      p.x += p.vx;
      if (p.x > VW + 10) p.x = -10;
      ctx.fillStyle = `rgba(255,220,148,${p.a.toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y + Math.sin(t + p.phase) * 6, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  6. VELVET & GOLD ARENA (Casino / Showground)
  // ═══════════════════════════════════════════════════════════════════════
  function buildCasino(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 410, [
      [0, "#120820"],
      [0.45, "#2b1240"],
      [0.85, "#5d1f59"],
      [1, "#2a0e32"],
    ]);
    ctx.fillRect(0, 0, VW, 415);
    drawStars(ctx, rng, 80, 220);

    // Distant glowing neon skyline
    for (let i = 0; i < 16; i++) {
      const bx = i * 82 + 6;
      const bh = 90 + rng() * 145;
      ctx.fillStyle = "#190c29";
      ctx.fillRect(bx, 396 - bh, 64, bh);
      ctx.fillStyle = i % 2 === 0 ? "rgba(255,204,92,0.55)" : "rgba(255,96,178,0.45)";
      for (let wy = 396 - bh + 14; wy < 380; wy += 18) {
        for (let wx = bx + 10; wx < bx + 54; wx += 14) {
          if (rng() > 0.35) ctx.fillRect(wx, wy, 7, 9);
        }
      }
    }

    // Grand Art-Deco golden archway framing center stage
    ctx.strokeStyle = "#d9aa43";
    ctx.lineWidth = 10;
    ctx.beginPath();
    ctx.arc(640, 404, 340, Math.PI, 0, false);
    ctx.stroke();
    ctx.strokeStyle = "#f9d976";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(640, 404, 326, Math.PI, 0, false);
    ctx.stroke();

    // Rich crimson velvet side curtains & brass columns
    for (const [cx, dir] of [[0, 1], [1280, -1]]) {
      const cg = ctx.createLinearGradient(cx, 0, cx + dir * 210, 0);
      cg.addColorStop(0, "#4f0c1f");
      cg.addColorStop(0.55, "#871734");
      cg.addColorStop(1, "#380716");
      ctx.fillStyle = cg;
      ctx.beginPath();
      ctx.moveTo(cx, 0);
      ctx.lineTo(cx + dir * 210, 0);
      ctx.quadraticCurveTo(cx + dir * 130, 220, cx + dir * 164, 412);
      ctx.lineTo(cx, 412);
      ctx.closePath();
      ctx.fill();
      // Gold tie-back
      ctx.strokeStyle = "#f2c94c";
      ctx.lineWidth = 6;
      ctx.beginPath();
      ctx.moveTo(cx, 254);
      ctx.quadraticCurveTo(cx + dir * 82, 272, cx + dir * 140, 236);
      ctx.stroke();
    }

    // Polished obsidian-and-slate arena floor
    ctx.fillStyle = gradV(ctx, 396, VH, [
      [0, "#2d233d"],
      [0.35, "#1f192c"],
      [1, "#0d0914"],
    ]);
    ctx.fillRect(0, 396, VW, VH - 396);

    // Subtle neon magenta & gold reflections
    const ref = ctx.createRadialGradient(640, 540, 30, 640, 540, 480);
    ref.addColorStop(0, "rgba(255,214,102,0.22)");
    ref.addColorStop(0.55, "rgba(255,78,176,0.1)");
    ref.addColorStop(1, "rgba(0,0,0,0)");
    ctx.fillStyle = ref;
    ctx.fillRect(0, 396, VW, VH - 396);

    // Shimmering gold Art-Deco duel ring
    ctx.strokeStyle = "rgba(255,214,102,0.78)";
    ctx.lineWidth = 6;
    ctx.beginPath();
    ctx.ellipse(640, 542, 456, 118, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = "rgba(255,96,192,0.52)";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.ellipse(640, 542, 424, 104, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.strokeStyle = "rgba(255,214,102,0.5)";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.ellipse(640, 542, 114, 30, 0, 0, Math.PI * 2);
    ctx.stroke();
  }

  function animateCasino(ctx, t, particles) {
    // Sweeping stage searchlights
    for (let i = 0; i < 2; i++) {
      const ang = Math.sin(t * 0.65 + i * 2.1) * 0.42 + (i === 0 ? 0.35 : -0.35);
      const sx = i === 0 ? 250 : 1030;
      ctx.save();
      ctx.translate(sx, 408);
      ctx.rotate(ang);
      const g = ctx.createLinearGradient(0, 0, 0, -460);
      g.addColorStop(0, i === 0 ? "rgba(255,218,110,0.22)" : "rgba(110,236,255,0.2)");
      g.addColorStop(1, "rgba(0,0,0,0)");
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.moveTo(-16, 0);
      ctx.lineTo(-92, -460);
      ctx.lineTo(92, -460);
      ctx.lineTo(16, 0);
      ctx.closePath();
      ctx.fill();
      ctx.restore();
    }

    // Chasing warm marquee bulbs around the golden arch
    const bulbCount = 26;
    for (let i = 0; i < bulbCount; i++) {
      const ang = Math.PI + (Math.PI * i) / (bulbCount - 1);
      const bx = 640 + Math.cos(ang) * 333;
      const by = 404 + Math.sin(ang) * 333;
      const lit = Math.floor(t * 6 + i) % 3 === 0;
      ctx.fillStyle = lit ? "#fff6c2" : "#9c7026";
      ctx.beginPath();
      ctx.arc(bx, by, lit ? 5.5 : 3.5, 0, Math.PI * 2);
      ctx.fill();
    }

    // Gold shimmer sparkles
    for (const p of particles) {
      p.y -= p.vy * 0.35;
      if (p.y < 80) { p.y = 660; p.x = Math.random() * VW; }
      const a = 0.25 + (Math.sin(t * 4.5 + p.phase) * 0.5 + 0.5) * 0.7;
      ctx.fillStyle = `rgba(255,222,118,${a.toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // ═══════════════════════════════════════════════════════════════════════
  //  7. MOONLIT RUINS
  // ═══════════════════════════════════════════════════════════════════════
  function buildGhost(ctx, rng) {
    ctx.fillStyle = gradV(ctx, 0, 412, [
      [0, "#0b101d"],
      [0.44, "#1d263b"],
      [0.82, "#3a465e"],
      [1, "#222938"],
    ]);
    ctx.fillRect(0, 0, VW, 416);
    drawStars(ctx, rng, 95, 250);

    // Huge luminous full moon with halo
    const mg = ctx.createRadialGradient(640, 148, 28, 640, 148, 220);
    mg.addColorStop(0, "rgba(224,240,255,0.92)");
    mg.addColorStop(0.28, "rgba(156,196,245,0.34)");
    mg.addColorStop(1, "rgba(156,196,245,0)");
    ctx.fillStyle = mg;
    ctx.fillRect(0, 0, VW, 380);
    ctx.fillStyle = "#e8f0ff";
    ctx.beginPath();
    ctx.arc(640, 148, 66, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = "rgba(162,180,210,0.28)";
    ctx.beginPath(); ctx.arc(620, 134, 14, 0, Math.PI * 2); ctx.fill();
    ctx.beginPath(); ctx.arc(664, 162, 10, 0, Math.PI * 2); ctx.fill();

    // Broken gothic cathedral arches & belltower silhouette
    ctx.fillStyle = "#191e2b";
    ctx.fillRect(110, 160, 84, 250);
    ctx.beginPath(); ctx.moveTo(100, 164); ctx.lineTo(152, 92); ctx.lineTo(204, 164); ctx.fill();
    ctx.fillStyle = "#293142";
    ctx.fillRect(138, 198, 26, 46);
    // Ruined stone arches
    for (const ax of [340, 460, 820, 940]) {
      ctx.fillStyle = "#262d3d";
      ctx.fillRect(ax - 14, 280, 28, 130);
      ctx.beginPath();
      ctx.arc(ax + 46, 286, 56, Math.PI, Math.PI * 1.72, false);
      ctx.lineTo(ax + 46, 272);
      ctx.arc(ax + 46, 286, 42, Math.PI * 1.72, Math.PI, true);
      ctx.closePath();
      ctx.fill();
    }

    // Iron fence railing & stone obelisks
    ctx.strokeStyle = "#121620";
    ctx.lineWidth = 4;
    for (let x = 22; x < VW; x += 36) {
      if (x > 490 && x < 790) continue;
      ctx.beginPath(); ctx.moveTo(x, 344); ctx.lineTo(x, 412); ctx.stroke();
    }
    ctx.beginPath(); ctx.moveTo(0, 358); ctx.lineTo(490, 358); ctx.moveTo(790, 358); ctx.lineTo(1280, 358); ctx.stroke();

    for (const ox of [240, 1040]) {
      ctx.fillStyle = "#3a4152";
      ctx.beginPath();
      ctx.moveTo(ox - 18, 414);
      ctx.lineTo(ox - 12, 326);
      ctx.lineTo(ox, 304);
      ctx.lineTo(ox + 12, 326);
      ctx.lineTo(ox + 18, 414);
      ctx.closePath();
      ctx.fill();
    }

    // Moonlit cobblestone courtyard
    ctx.fillStyle = gradV(ctx, 404, VH, [
      [0, "#3a4150"],
      [0.45, "#2b303d"],
      [1, "#141720"],
    ]);
    ctx.fillRect(0, 404, VW, VH - 404);
    for (let row = 0; row < 10; row++) {
      const y = 408 + row * 32;
      const off = (row % 2) * 28;
      for (let x = -off; x < VW; x += 56) {
        const shade = Math.round((rng() - 0.5) * 16);
        ctx.fillStyle = `rgb(${54 + shade},${60 + shade},${76 + shade})`;
        ctx.fillRect(x + 2, y + 2, 52, 28);
      }
    }

    // Glowing arcane duel circle etched into stones
    ctx.strokeStyle = "rgba(136,232,255,0.62)";
    ctx.lineWidth = 4;
    ctx.beginPath();
    ctx.ellipse(640, 542, 456, 118, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([12, 10]);
    ctx.beginPath();
    ctx.ellipse(640, 542, 424, 104, 0, 0, Math.PI * 2);
    ctx.stroke();
    ctx.setLineDash([]);
    ctx.beginPath();
    ctx.ellipse(640, 542, 114, 30, 0, 0, Math.PI * 2);
    ctx.stroke();
  }

  function animateGhost(ctx, t, particles) {
    // Wispy drifting storm clouds
    drawCloudShape(ctx, ((t * 10 + 120) % 1560) - 140, 110, 1.25, "rgba(62,74,98,0.42)");
    drawCloudShape(ctx, ((t * 7 + 720) % 1560) - 140, 152, 1.1, "rgba(48,58,80,0.38)");

    // Pulsing arcane ring glow
    const pGlow = 0.14 + Math.sin(t * 2.1) * 0.06;
    ctx.strokeStyle = `rgba(128,236,255,${pGlow.toFixed(2)})`;
    ctx.lineWidth = 14;
    ctx.beginPath();
    ctx.ellipse(640, 542, 456, 118, 0, 0, Math.PI * 2);
    ctx.stroke();

    // Spectral cyan soul lanterns
    for (const [lx, ly, ph] of [[240, 300, 0.5], [1040, 300, 2.7]]) {
      drawFlame(ctx, lx, ly, 0.72, t, ph, "rgb(48,176,255)", "#8ff6ff", "#f2ffff", "rgba(100,236,255,0.48)");
    }

    // Rolling ground mist
    for (let i = 0; i < 6; i++) {
      const mx = ((t * (10 + i * 2) + i * 260) % 1620) - 170;
      const my = 420 + (i % 2) * 32;
      const g = ctx.createRadialGradient(mx, my, 10, mx, my, 170);
      g.addColorStop(0, "rgba(182,208,238,0.16)");
      g.addColorStop(1, "rgba(182,208,238,0)");
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.ellipse(mx, my, 190, 44, 0, 0, Math.PI * 2);
      ctx.fill();
    }

    // Spectral will-o'-wisps
    for (const p of particles) {
      p.x += Math.sin(t * 1.1 + p.phase) * 0.6;
      p.y += Math.cos(t * 0.9 + p.phase) * 0.4;
      const a = 0.25 + (Math.sin(t * 2.8 + p.phase) * 0.5 + 0.5) * 0.65;
      ctx.fillStyle = `rgba(148,242,255,${a.toFixed(2)})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  function makeParticles(theme) {
    const rng = mulberry32(hashStr("pt-" + theme));
    const list = [];
    if (theme === "frost") {
      for (let i = 0; i < 65; i++) {
        list.push({ x: rng() * VW, y: rng() * VH, r: 1.2 + rng() * 2.8, vy: 0.6 + rng() * 1.4, a: 0.35 + rng() * 0.55, phase: rng() * 6.28 });
      }
    } else if (theme === "forest") {
      const leafCols = ["#d98a3c", "#e8b44d", "#a65432", "#7ab859"];
      for (let i = 0; i < 34; i++) {
        const leaf = i < 10;
        list.push({ x: rng() * VW, y: leaf ? rng() * VH : 180 + rng() * 340, r: 1.6 + rng() * 2.2, leaf, color: leafCols[i % leafCols.length], phase: rng() * 6.28 });
      }
    } else if (theme === "sunset") {
      for (let i = 0; i < 28; i++) {
        list.push({ x: rng() * VW, y: 260 + rng() * 320, r: 1.2 + rng() * 2.2, vx: 0.35 + rng() * 0.7, a: 0.22 + rng() * 0.38, phase: rng() * 6.28 });
      }
    } else {
      for (let i = 0; i < 28; i++) {
        list.push({ x: rng() * VW, y: 120 + rng() * 440, r: 1.4 + rng() * 2.2, vy: 0.35 + rng() * 0.8, phase: rng() * 6.28 });
      }
    }
    return list;
  }

  const BUILDERS = {
    colosseum: buildColosseum,
    forest: buildForest,
    coast: buildCoast,
    frost: buildFrost,
    sunset: buildSunset,
    casino: buildCasino,
    ghost: buildGhost,
  };

  const ANIMATORS = {
    colosseum: animateColosseum,
    forest: animateForest,
    coast: animateCoast,
    frost: animateFrost,
    sunset: animateSunset,
    casino: animateCasino,
    ghost: animateGhost,
  };

  function mount(canvasEl) {
    if (!canvasEl || !canvasEl.getContext) return null;
    const ctx = canvasEl.getContext("2d");
    const buf = document.createElement("canvas");
    buf.width = VW;
    buf.height = VH;
    const bctx = buf.getContext("2d");

    let theme = "colosseum";
    let particles = makeParticles(theme);
    let rafId = 0;
    let running = false;
    let destroyed = false;
    let cw = VW;
    let ch = VH;
    let dpr = 1;

    function rebuildBuffer() {
      bctx.clearRect(0, 0, VW, VH);
      const rng = mulberry32(hashStr("scene-" + theme));
      const fn = BUILDERS[theme] || BUILDERS.colosseum;
      fn(bctx, rng);
    }

    function drawFrame(nowMs) {
      const t = (nowMs || performance.now()) * 0.001;
      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, cw, ch);

      // Cover-like framing anchored slightly below center so duel ring & horizon sit naturally
      const scale = Math.max(cw / VW, ch / VH);
      const dw = VW * scale;
      const dh = VH * scale;
      const ox = (cw - dw) * 0.5;
      const oy = (ch - dh) * 0.58;

      ctx.translate(ox, oy);
      ctx.scale(scale, scale);
      ctx.drawImage(buf, 0, 0);
      const anim = ANIMATORS[theme] || ANIMATORS.colosseum;
      anim(ctx, t, particles);
      ctx.restore();
    }

    function loop(nowMs) {
      if (!running || destroyed) return;
      drawFrame(nowMs);
      rafId = requestAnimationFrame(loop);
    }

    function resize() {
      const rect = canvasEl.parentElement
        ? canvasEl.parentElement.getBoundingClientRect()
        : canvasEl.getBoundingClientRect();
      cw = Math.max(1, Math.round(rect.width || window.innerWidth || VW));
      ch = Math.max(1, Math.round(rect.height || window.innerHeight || VH));
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvasEl.width = Math.round(cw * dpr);
      canvasEl.height = Math.round(ch * dpr);
      drawFrame(performance.now());
    }

    function setTheme(nextId) {
      const id = THEME_IDS.has(nextId) ? nextId : "colosseum";
      if (id === theme && buf.datasetBuilt === id) return;
      theme = id;
      buf.datasetBuilt = id;
      particles = makeParticles(theme);
      rebuildBuffer();
      drawFrame(performance.now());
    }

    function start() {
      if (destroyed) return;
      resize();
      if (!running) {
        running = true;
        rafId = requestAnimationFrame(loop);
      }
    }

    function stop() {
      running = false;
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
    }

    function destroy() {
      stop();
      destroyed = true;
    }

    rebuildBuffer();
    buf.datasetBuilt = theme;

    return {
      setTheme,
      getTheme: () => theme,
      resize,
      start,
      stop,
      destroy,
    };
  }

  window.WorldBoxBattleScenes = {
    THEMES,
    themeForVenue,
    labelForTheme,
    mount,
  };
})();
