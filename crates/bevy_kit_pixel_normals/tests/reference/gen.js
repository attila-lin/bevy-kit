// Golden fixture generator for bevy_kit_pixel_normals.
//
//   node gen.js            rewrite ../golden/*.rgba and ../golden/manifest.txt
//   node gen.js --dump DIR write full reference outputs to DIR/<case>.out
//
// Inputs are generated from a seeded PRNG so they are reproducible.
"use strict";
const fs = require("fs");
const path = require("path");
const P = require("./processor.js")();

function mulberry32(seed) {
  return function () {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function image(w, h, paint) {
  const data = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const c = paint(x, y);
      if (c) data.set(c.length === 4 ? c : [...c, 255], (y * w + x) * 4);
    }
  return { w, h, data };
}

function ball(size, bands, cx, cy) {
  const r0 = size / 2 - 1.5;
  return image(size, size, (x, y) => {
    const dx = x - (size - 1) / 2, dy = y - (size - 1) / 2, r = Math.hypot(dx, dy);
    if (r > r0) return null;
    if (r > r0 - 1) return [30, 20, 40];
    const s = (-dx * cx - dy * cy) / r0;
    for (let i = 0; i < bands.length; i++) if (s > bands[i].t) return bands[i].c;
    return bands[bands.length - 1].c;
  });
}

const fixtures = {
  ball24: ball(24, [{ t: 0.6, c: [240, 200, 120] }, { t: -0.2, c: [200, 140, 70] }, { t: -9, c: [130, 80, 40] }], 1, 1),
  ball64: ball(64, [{ t: 0.55, c: [250, 230, 180] }, { t: 0.15, c: [210, 170, 110] }, { t: -0.35, c: [160, 110, 70] }, { t: -9, c: [90, 60, 40] }], 0.8, 1.2),
  building: image(48, 40, (x, y) => {
    if (y < 4) return [70, 40, 40];
    if (x < 3 || x > 44) return [50, 50, 60];
    if (y > 36) return [40, 40, 45];
    if (x > 8 && x < 18 && y > 10 && y < 22) return [30, 60, 90];
    if (x > 28 && x < 38 && y > 10 && y < 22) return [30, 60, 90];
    if (x > 20 && x < 27 && y > 24) return [90, 60, 30];
    return (x + (y >> 2)) % 7 === 0 ? [150, 140, 130] : [180, 170, 160];
  }),
  noise: (() => {
    const rnd = mulberry32(1234);
    const pal = [[20, 20, 20], [200, 50, 50], [50, 200, 50], [60, 60, 220], [240, 240, 240]];
    return image(32, 32, () => (rnd() < 0.15 ? null : pal[(rnd() * pal.length) | 0]));
  })(),
  blobs: (() => {
    const rnd = mulberry32(99);
    const pal = [[25, 15, 30], [120, 90, 160], [170, 140, 200], [220, 200, 240], [80, 140, 60], [140, 200, 90]];
    const cells = [];
    for (let i = 0; i < 9; i++) cells.push([rnd() * 40, rnd() * 56, pal[(rnd() * pal.length) | 0]]);
    return image(40, 56, (x, y) => {
      const ex = (x - 20) / 18, ey = (y - 28) / 26;
      const e = ex * ex + ey * ey;
      if (e > 1) return null;
      if (e > 0.85) return pal[0];
      let best = 1e9, c = null;
      for (const [cx, cy, col] of cells) {
        const d = (x - cx) ** 2 + (y - cy) ** 2;
        if (d < best) { best = d; c = col; }
      }
      return c;
    });
  })(),
  alpha: (() => {
    const rnd = mulberry32(7);
    return image(20, 16, (x, y) => {
      if (x === 0 || y === 0) return [255, 0, 255, 255];
      const a = [0, 64, 128, 255][(x + y) % 4];
      return [100 + ((x * 13) % 100), 80, 60 + ((y * 17) % 120), rnd() < 0.2 ? 0 : a];
    });
  })(),
  flat: image(12, 9, (x, y) => (x > 1 && x < 10 && y > 1 ? [128, 128, 128] : null)),
  dot: image(1, 1, () => [10, 20, 30]),
  empty: image(5, 4, () => null),
  stripes: image(70, 30, (x, y) => [[60, 30, 20], [120, 80, 50], [180, 140, 90], [230, 200, 150]][((x + y) / 6 | 0) % 4]),
};

const cases = [];
for (const name of Object.keys(fixtures)) {
  for (const preset of ["object", "character", "terrain", "architecture"]) {
    const d = P.presetDefaults[preset];
    cases.push({ fixture: name, kind: "normal", preset, strength: d.strength, normalStrength: 100,
      edgeWidth: preset === "architecture" ? 1 : preset === "character" ? 2 : 3, facets: d.facets,
      merge: true, hide: false, bg: [0, 0, 0] });
  }
  cases.push({ fixture: name, kind: "normal", preset: "object", strength: 180, normalStrength: 250, edgeWidth: 0,
    facets: 90, merge: false, hide: false, bg: [0, 0, 0] });
  cases.push({ fixture: name, kind: "normal", preset: "terrain", strength: 40, normalStrength: 60, edgeWidth: 6,
    facets: 0, merge: true, hide: true, bg: [255, 0, 255] });
  cases.push({ fixture: name, kind: "mask", preset: "object", strength: 100, floor: 20, ceiling: 255, cavity: 35,
    merge: true, hide: false, bg: [0, 0, 0] });
  cases.push({ fixture: name, kind: "mask", preset: "object", strength: 55, floor: 60, ceiling: 200, cavity: 0,
    merge: true, hide: true, bg: [255, 0, 255] });
}

function fnv64(bytes) {
  let h = 0xcbf29ce484222325n;
  for (const b of bytes) h = BigInt.asUintN(64, (h ^ BigInt(b)) * 0x100000001b3n);
  return h.toString(16).padStart(16, "0");
}

function caseLine(c, i) {
  const f = fixtures[c.fixture];
  const keys = c.kind === "mask"
    ? ["strength", "floor", "ceiling", "cavity"]
    : ["preset", "strength", "normalStrength", "edgeWidth", "facets", "merge"];
  const params = keys.map((k) => `${k}=${typeof c[k] === "boolean" ? +c[k] : c[k]}`);
  params.push(`bg=${c.hide ? c.bg.join(",") : "none"}`);
  return { id: `${String(i).padStart(3, "0")}-${c.fixture}-${c.kind}`, head: `${c.fixture} ${f.w} ${f.h} ${c.kind} ${params.join(" ")}` };
}

const dump = process.argv[2] === "--dump" ? process.argv[3] : null;
const golden = path.join(__dirname, "..", "golden");
const lines = ["# id fixture w h kind params... fnv64(output)", "# generated by tests/reference/gen.js"];
cases.forEach((c, i) => {
  const out = P.generateTexture(fixtures[c.fixture], { ...c, hints: null }).data;
  const { id, head } = caseLine(c, i);
  lines.push(`${id} ${head} ${fnv64(out)}`);
  if (dump) fs.writeFileSync(path.join(dump, `${id}.out`), out);
});
if (dump) {
  fs.writeFileSync(path.join(dump, "manifest.txt"), lines.join("\n") + "\n");
} else {
  for (const [name, f] of Object.entries(fixtures)) fs.writeFileSync(path.join(golden, `${name}.rgba`), f.data);
  fs.writeFileSync(path.join(golden, "manifest.txt"), lines.join("\n") + "\n");
  console.log(`wrote ${cases.length} cases for ${Object.keys(fixtures).length} fixtures`);
}
