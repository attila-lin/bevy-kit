//! Golden tests against Pixel Art Lighter v3.6.0's own JavaScript.
//!
//! `tests/golden/manifest.txt` and the `.rgba` inputs are produced by
//! `node tests/reference/gen.js` running the upstream `processor.js`. The
//! committed test compares FNV-1a 64 hashes of every output. When `node` is
//! on PATH, `matches_node_reference_byte_for_byte` re-runs the reference and
//! reports the first differing byte.

use bevy_kit_pixel_normals::*;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Case {
    id: String,
    fixture: String,
    w: u32,
    h: u32,
    kind: String,
    params: Vec<(String, String)>,
    hash: String,
}

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn parse(text: &str) -> Vec<Case> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|line| {
            let mut it = line.split_whitespace();
            let id = it.next().unwrap().to_owned();
            let fixture = it.next().unwrap().to_owned();
            let w = it.next().unwrap().parse().unwrap();
            let h = it.next().unwrap().parse().unwrap();
            let kind = it.next().unwrap().to_owned();
            let rest: Vec<&str> = it.collect();
            let (hash, params) = rest.split_last().unwrap();
            let params = params
                .iter()
                .map(|kv| {
                    let (k, v) = kv.split_once('=').unwrap();
                    (k.to_owned(), v.to_owned())
                })
                .collect();
            Case {
                id,
                fixture,
                w,
                h,
                kind,
                params,
                hash: (*hash).to_owned(),
            }
        })
        .collect()
}

fn get<'a>(c: &'a Case, k: &str) -> &'a str {
    &c.params.iter().find(|(key, _)| key == k).unwrap().1
}

fn num(c: &Case, k: &str) -> f64 {
    get(c, k).parse().unwrap()
}

fn bg(c: &Case) -> Option<[u8; 3]> {
    match get(c, "bg") {
        "none" => None,
        v => {
            let p: Vec<u8> = v.split(',').map(|x| x.parse().unwrap()).collect();
            Some([p[0], p[1], p[2]])
        }
    }
}

fn run(c: &Case) -> Vec<u8> {
    let input = std::fs::read(dir().join("golden").join(format!("{}.rgba", c.fixture))).unwrap();
    if c.kind == "mask" {
        let p = MaskParams {
            strength: num(c, "strength"),
            floor: num(c, "floor"),
            ceiling: num(c, "ceiling"),
            cavity: num(c, "cavity"),
            background: bg(c),
        };
        generate_light_mask(&input, c.w, c.h, &p)
    } else {
        let p = NormalParams {
            preset: Preset::from_name(get(c, "preset")).unwrap(),
            strength: num(c, "strength"),
            normal_strength: num(c, "normalStrength"),
            edge_width: get(c, "edgeWidth").parse().unwrap(),
            facets: num(c, "facets"),
            merge: get(c, "merge") == "1",
            background: bg(c),
        };
        generate_normal_map(&input, c.w, c.h, &p)
    }
}

fn fnv64(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h = (h ^ u64::from(*b)).wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn manifest() -> Vec<Case> {
    parse(&std::fs::read_to_string(dir().join("golden/manifest.txt")).unwrap())
}

#[test]
fn matches_committed_golden_hashes() {
    let cases = manifest();
    assert_eq!(cases.len(), 80);
    let failed: Vec<_> = cases
        .iter()
        .filter(|c| fnv64(&run(c)) != c.hash)
        .map(|c| c.id.clone())
        .collect();
    assert!(failed.is_empty(), "golden mismatch: {failed:?}");
}

#[test]
fn matches_node_reference_byte_for_byte() {
    let out = std::env::temp_dir().join(format!("pixel-normals-golden-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let status = Command::new("node")
        .arg(dir().join("reference/gen.js"))
        .arg("--dump")
        .arg(&out)
        .status();
    let Ok(status) = status else {
        eprintln!("node not found; skipping live reference comparison");
        return;
    };
    assert!(status.success());
    let live = parse(&std::fs::read_to_string(out.join("manifest.txt")).unwrap());
    let committed = manifest();
    assert_eq!(
        live.iter().map(|c| &c.hash).collect::<Vec<_>>(),
        committed.iter().map(|c| &c.hash).collect::<Vec<_>>(),
        "committed manifest is stale; rerun node tests/reference/gen.js"
    );
    let mut failures = Vec::new();
    for c in &live {
        let expected = std::fs::read(out.join(format!("{}.out", c.id))).unwrap();
        let got = run(c);
        if let Some(i) = (0..expected.len()).find(|&i| expected[i] != got[i]) {
            failures.push(format!(
                "{} px {} ch {}: js {} rust {}",
                c.id,
                i / 4,
                i % 4,
                expected[i],
                got[i]
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
