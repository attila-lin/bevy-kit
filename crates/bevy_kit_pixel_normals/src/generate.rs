//! Port of `generateTexture` (Pixel Art Lighter v3.6.0, app.js:138-472).
//! Copyright (c) 2026 Red Hat Sprite, MIT License (see NOTICE).
//!
//! Float storage mirrors the JavaScript: values kept in `Float32Array`s are
//! `f32` here, everything else is `f64`. Do not "simplify" the arithmetic
//! order; it is part of the golden output.

// Index loops mirror the upstream JavaScript line by line on purpose.
#![allow(clippy::needless_range_loop)]

use crate::js;
use crate::{MaskParams, NormalParams, Preset};
use std::f64::consts::PI;

struct Analysis<'a> {
    w: usize,
    h: usize,
    n: usize,
    a: &'a [u8],
    fg: Vec<bool>,
    lum: Vec<f32>,
    labels: Vec<i32>,
    clusters: Vec<Cluster>,
    distance: Vec<f32>,
    lo: f64,
    range: f64,
}

struct Cluster {
    pixels: Vec<usize>,
    value: f64,
}

/// 4-neighbours in upstream order: left, right, up, down.
#[inline]
fn adjacent(i: usize, w: usize, h: usize, out: &mut [usize; 4]) -> usize {
    let x = i % w;
    let y = i / w;
    let mut k = 0;
    if x > 0 {
        out[k] = i - 1;
        k += 1;
    }
    if x + 1 < w {
        out[k] = i + 1;
        k += 1;
    }
    if y > 0 {
        out[k] = i - w;
        k += 1;
    }
    if y + 1 < h {
        out[k] = i + w;
        k += 1;
    }
    k
}

fn check(rgba: &[u8], w: u32, h: u32) -> (usize, usize) {
    let (w, h) = (w as usize, h as usize);
    assert_eq!(
        rgba.len(),
        w * h * 4,
        "rgba length must be width * height * 4"
    );
    (w, h)
}

fn analyse<'a>(
    a: &'a [u8],
    w: usize,
    h: usize,
    background: Option<[u8; 3]>,
    merge: bool,
) -> (Analysis<'a>, Vec<bool>) {
    let n = w * h;
    let mut fg = vec![false; n];
    let mut lum = vec![0.0_f32; n];
    let mut labels = vec![-1_i32; n];
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for i in 0..n {
        let k = i * 4;
        let hidden =
            background.is_some_and(|bg| a[k] == bg[0] && a[k + 1] == bg[1] && a[k + 2] == bg[2]);
        fg[i] = a[k + 3] > 0 && !hidden;
        lum[i] = js::f32s(
            (0.2126 * a[k] as f64 + 0.7152 * a[k + 1] as f64 + 0.0722 * a[k + 2] as f64) / 255.0,
        );
        if fg[i] {
            lo = lo.min(lum[i] as f64);
            hi = hi.max(lum[i] as f64);
        }
    }
    let mut adj = [0usize; 4];
    let mut queue = vec![0usize; n];
    let mut clusters = Vec::new();
    for i in 0..n {
        if !fg[i] || labels[i] >= 0 {
            continue;
        }
        let (mut head, mut tail) = (0, 1);
        queue[0] = i;
        let id = clusters.len() as i32;
        let k = i * 4;
        let mut pixels = Vec::new();
        labels[i] = id;
        while head < tail {
            let p = queue[head];
            head += 1;
            pixels.push(p);
            let c = adjacent(p, w, h, &mut adj);
            for &q in &adj[..c] {
                if fg[q]
                    && labels[q] < 0
                    && a[q * 4] == a[k]
                    && a[q * 4 + 1] == a[k + 1]
                    && a[q * 4 + 2] == a[k + 2]
                {
                    labels[q] = id;
                    queue[tail] = q;
                    tail += 1;
                }
            }
        }
        clusters.push(Cluster {
            pixels,
            value: lum[i] as f64,
        });
    }

    let mut distance = vec![js::f32s(n as f64); n];
    let (mut head, mut tail) = (0, 0);
    for i in 0..n {
        if !fg[i] {
            continue;
        }
        let edge = i % w == 0 || i % w == w - 1 || i < w || i >= n - w || {
            let c = adjacent(i, w, h, &mut adj);
            adj[..c].iter().any(|&q| !fg[q])
        };
        if edge {
            distance[i] = 1.0;
            queue[tail] = i;
            tail += 1;
        }
    }
    while head < tail {
        let p = queue[head];
        head += 1;
        let c = adjacent(p, w, h, &mut adj);
        for &q in &adj[..c] {
            if fg[q] && (distance[q] as f64) > distance[p] as f64 + 1.0 {
                distance[q] = js::f32s(distance[p] as f64 + 1.0);
                queue[tail] = q;
                tail += 1;
            }
        }
    }

    let range = hi - lo;
    let mut thin = vec![false; n];
    if merge {
        for cluster in &clusters {
            if cluster.value > lo + range * 0.24 {
                continue;
            }
            let mut interior = 0usize;
            for &p in &cluster.pixels {
                let c = adjacent(p, w, h, &mut adj);
                if c == 4 && adj.iter().all(|&q| labels[q] == labels[p]) {
                    interior += 1;
                }
            }
            if (interior as f64) / (cluster.pixels.len() as f64) < 0.15 {
                for &p in &cluster.pixels {
                    thin[p] = true;
                }
            }
        }
    }
    (
        Analysis {
            w,
            h,
            n,
            a,
            fg,
            lum,
            labels,
            clusters,
            distance,
            lo,
            range,
        },
        thin,
    )
}

/// Generate a light mask (grey RGB, alpha copied from the input).
///
/// `rgba` is 8-bit sRGB RGBA, row-major, top row first, `w * h * 4` bytes.
pub fn generate_light_mask(rgba: &[u8], w: u32, h: u32, params: &MaskParams) -> Vec<u8> {
    let (w, h) = check(rgba, w, h);
    let (s, _) = analyse(rgba, w, h, params.background, false);
    let mut out = vec![0u8; s.n * 4];
    let strength = params.strength / 100.0;
    let floor = params.floor / 255.0;
    let cavity = params.cavity / 100.0;
    let mut adj = [0usize; 4];
    for cluster in &s.clusters {
        let value = cluster.value;
        let t = if s.range > 1e-5 {
            (value - s.lo) / s.range
        } else {
            0.75
        };
        let mut receive = floor + (1.0 - floor) * js::pow(t, 1.15);
        let mut surrounded = 0usize;
        // JS truthiness: 0 and NaN are false.
        if cavity != 0.0 && !cavity.is_nan() && t < 0.35 {
            for &p in &cluster.pixels {
                let (mut higher, mut total) = (0usize, 0usize);
                let c = adjacent(p, s.w, s.h, &mut adj);
                for &q in &adj[..c] {
                    if s.fg[q] && s.labels[q] != s.labels[p] {
                        total += 1;
                        if (s.lum[q] as f64) > value + s.range * 0.15 {
                            higher += 1;
                        }
                    }
                }
                if total > 0 && (higher as f64) / (total as f64) > 0.5 {
                    surrounded += 1;
                }
            }
            receive *= 1.0
                - cavity
                    * (1.0_f64).min(
                        surrounded as f64 / (1.0_f64).max((cluster.pixels.len() as f64).sqrt()),
                    );
        }
        receive = 1.0 - strength + strength * receive;
        let v = js::u8_clamped(js::round(
            255.0 * (0.0_f64).max((params.ceiling / 255.0).min(receive)),
        ));
        for &p in &cluster.pixels {
            out[p * 4] = v;
            out[p * 4 + 1] = v;
            out[p * 4 + 2] = v;
        }
    }
    for i in 0..s.n {
        out[i * 4 + 3] = s.a[i * 4 + 3];
    }
    out
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let len = js::hypot(&v);
    let len = if len == 0.0 || len.is_nan() { 1.0 } else { len };
    [v[0] / len, v[1] / len, v[2] / len]
}

fn store(dirs: &mut [f32], p: usize, v: [f64; 3]) {
    dirs[p * 3] = js::f32s(v[0]);
    dirs[p * 3 + 1] = js::f32s(v[1]);
    dirs[p * 3 + 2] = js::f32s(v[2]);
}

/// Generate a normal map (RGB = `round((n + 1) * 127.5)`, alpha copied from
/// the input, background pixels `(128, 128, 255)`).
///
/// `rgba` is 8-bit sRGB RGBA, row-major, top row first, `w * h * 4` bytes.
pub fn generate_normal_map(rgba: &[u8], w: u32, h: u32, params: &NormalParams) -> Vec<u8> {
    let (w, h) = check(rgba, w, h);
    let (s, thin) = analyse(rgba, w, h, params.background, params.merge);
    let n = s.n;
    let fg = &s.fg;
    let preset = params.preset;
    let scale = params.strength / 100.0;
    let normalized = |i: usize| {
        if s.range > 1e-5 {
            (s.lum[i] as f64 - s.lo) / s.range
        } else {
            0.75
        }
    };
    let (cap, k_dist, k_lum) = match preset {
        Preset::Architecture => (16.0, 0.0, 3.5),
        Preset::Terrain => (16.0, 0.12, 4.0),
        Preset::Character => (8.0, 0.65, 1.2),
        Preset::Object => (16.0, 0.65, 2.1),
    };
    let mut field = vec![0.0_f32; n];
    for i in 0..n {
        if fg[i] {
            let convex = (s.distance[i] as f64).min(cap).sqrt() * k_dist;
            field[i] = js::f32s(convex + normalized(i) * k_lum);
        }
    }
    let mut adj = [0usize; 4];
    for _ in 0..params.edge_width {
        let mut blurred = vec![0.0_f32; n];
        for i in 0..n {
            if !fg[i] {
                continue;
            }
            let mut sum = field[i] as f64 * 2.0;
            let mut count = 2.0_f64;
            let c = adjacent(i, w, h, &mut adj);
            for &q in &adj[..c] {
                if fg[q] {
                    sum += field[q] as f64;
                    count += 1.0;
                }
            }
            blurred[i] = js::f32s(sum / count);
        }
        field = blurred;
    }

    let quantize = |v: [f64; 3]| -> [f64; 3] {
        let v = unit(v);
        let tilt = js::hypot(&[v[0], v[1]]);
        if tilt < 0.12 {
            return [0.0, 0.0, 1.0];
        }
        let angle = (js::round(js::atan2(v[1], v[0]) / (PI / 4.0)) * PI) / 4.0;
        let elevation = if preset == Preset::Architecture {
            (0.9_f64).min(0.6 * scale)
        } else if tilt < 0.3 {
            0.24
        } else if tilt < 0.6 {
            0.48
        } else if tilt < 0.85 {
            0.72
        } else {
            0.9
        };
        [
            js::cos(angle) * elevation,
            js::sin(angle) * elevation,
            (1.0 - elevation * elevation).sqrt(),
        ]
    };
    let gradient = |field: &[f32], i: usize| -> [f64; 3] {
        let x = i % w;
        let y = i / w;
        let at = |q: Option<usize>| match q {
            Some(q) if q < n && fg[q] => field[q] as f64,
            _ => field[i] as f64,
        };
        let here = field[i] as f64;
        let right = if x + 1 < w { at(Some(i + 1)) } else { here };
        let left = if x > 0 { at(i.checked_sub(1)) } else { here };
        let down = if y + 1 < h { at(Some(i + w)) } else { here };
        let up = if y > 0 { at(i.checked_sub(w)) } else { here };
        let dx = right - left;
        let dy = down - up;
        unit([-dx * scale, dy * scale, 1.0])
    };

    let mut dirs = vec![0.0_f32; n * 3];
    for i in 0..n {
        if fg[i] {
            let v = gradient(&field, i);
            store(&mut dirs, i, v);
        }
    }

    for cluster in &s.clusters {
        let mut sum = [0.0_f64; 3];
        for &p in &cluster.pixels {
            if preset == Preset::Architecture
                && js::hypot(&[dirs[p * 3] as f64, dirs[p * 3 + 1] as f64]) < 0.06
            {
                continue;
            }
            for c in 0..3 {
                sum[c] += dirs[p * 3 + c] as f64;
            }
        }
        if sum[2] == 0.0 {
            sum = [0.0, 0.0, 1.0];
        }
        let average = unit(sum);
        let size = cluster.pixels.len();
        let split = params.facets > 0.0 && (size as f64) >= js::round(180.0 - params.facets * 1.1);
        let mut groups: Vec<(i64, Vec<usize>)> = Vec::new();
        if split {
            for &p in &cluster.pixels {
                let dx = dirs[p * 3] as f64;
                let dy = dirs[p * 3 + 1] as f64;
                let tilt = js::hypot(&[dx, dy]);
                let key = if tilt > 0.35 {
                    // -0 and +0 are the same Map key in JS.
                    js::round(js::atan2(dy, dx) / (PI / 2.0)) as i64
                } else {
                    9
                };
                match groups.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, g)) => g.push(p),
                    None => groups.push((key, vec![p])),
                }
            }
        }
        let min_group = (16.0_f64).max(size as f64 * 0.16);
        let supported: Vec<&Vec<usize>> = groups
            .iter()
            .map(|(_, g)| g)
            .filter(|g| g.len() as f64 >= min_group)
            .collect();
        let mut allow = false;
        if supported.len() >= 2 {
            let means: Vec<[f64; 3]> = supported
                .iter()
                .map(|g| {
                    let mut s = [0.0_f64; 3];
                    for &p in g.iter() {
                        for c in 0..3 {
                            s[c] += dirs[p * 3 + c] as f64;
                        }
                    }
                    unit(s)
                })
                .collect();
            let threshold = 0.8 - params.facets * 0.001;
            for i in 0..means.len() {
                for j in 0..i {
                    let dot = 0.0
                        + means[i][0] * means[j][0]
                        + means[i][1] * means[j][1]
                        + means[i][2] * means[j][2];
                    if dot < threshold {
                        allow = true;
                    }
                }
            }
        }
        let base = quantize(average);
        for &p in &cluster.pixels {
            store(&mut dirs, p, base);
        }
        if allow {
            for g in &supported {
                let mut sum = [0.0_f64; 3];
                for &p in g.iter() {
                    let v = gradient(&field, p);
                    for c in 0..3 {
                        sum[c] += v[c];
                    }
                }
                let v = quantize(sum);
                for &p in g.iter() {
                    store(&mut dirs, p, v);
                }
            }
        }
    }

    let mut queue = vec![0usize; n];
    if params.merge {
        let mut assigned = vec![false; n];
        let (mut head, mut tail) = (0, 0);
        for i in 0..n {
            if fg[i] && !thin[i] {
                assigned[i] = true;
                queue[tail] = i;
                tail += 1;
            }
        }
        while head < tail {
            let p = queue[head];
            head += 1;
            let c = adjacent(p, w, h, &mut adj);
            for &q in &adj[..c] {
                if fg[q] && !assigned[q] {
                    assigned[q] = true;
                    dirs.copy_within(p * 3..p * 3 + 3, q * 3);
                    queue[tail] = q;
                    tail += 1;
                }
            }
        }
    }

    let mut seen = vec![false; n];
    let mut group = Vec::new();
    for i in 0..n {
        if !fg[i] || seen[i] {
            continue;
        }
        group.clear();
        let (mut head, mut tail) = (0, 1);
        queue[0] = i;
        seen[i] = true;
        while head < tail {
            let p = queue[head];
            head += 1;
            group.push(p);
            let c = adjacent(p, w, h, &mut adj);
            for &q in &adj[..c] {
                if fg[q]
                    && !seen[q]
                    && ((dirs[q * 3] as f64) - (dirs[i * 3] as f64)).abs() < 0.001
                    && ((dirs[q * 3 + 1] as f64) - (dirs[i * 3 + 1] as f64)).abs() < 0.001
                {
                    seen[q] = true;
                    queue[tail] = q;
                    tail += 1;
                }
            }
        }
        if group.len() <= 2 {
            let mut neighbor = None;
            'outer: for &p in &group {
                let c = adjacent(p, w, h, &mut adj);
                for &q in &adj[..c] {
                    if fg[q] && !group.contains(&q) {
                        neighbor = Some(q);
                        break 'outer;
                    }
                }
            }
            if let Some(q) = neighbor {
                for &p in &group {
                    dirs.copy_within(q * 3..q * 3 + 3, p * 3);
                }
            }
        }
    }

    let gain = params.normal_strength / 100.0;
    let mut out = vec![0u8; n * 4];
    for i in 0..n {
        let normal = if fg[i] {
            unit([
                dirs[i * 3] as f64 * gain,
                dirs[i * 3 + 1] as f64 * gain,
                dirs[i * 3 + 2] as f64,
            ])
        } else {
            [0.0, 0.0, 1.0]
        };
        for c in 0..3 {
            out[i * 4 + c] = js::u8_clamped(js::round((normal[c] + 1.0) * 127.5));
        }
        out[i * 4 + 3] = s.a[i * 4 + 3];
    }
    out
}
