# tools

Offline helpers that are not Rust crates. A change here does not affect a
game until that game pins a new bevy-kit revision and switches its wrapper
or vendored copy over. "Library fixed" is not "downstream adopted".

This repository does not bundle Noto CJK (or any other full CJK font).

## `subset_cjk_fonts.py`

Parameterized CJK font subsetter extracted from two product copies of the
same algorithm:

- relic-seeker `tools/subset-fonts.py`
- wujindian `tools/subset_fonts.py`

cyber-xiuxian-factory `tools/check_zh_font_coverage.py` is a different
tool (LXGW WenKai coverage of zh-CN UI copy, no subsetting) and is not
included here.

### Shared algorithm

1. Resolve each configured face into `source_dir / filename`. If the file
   is missing, copy the first existing entry in `cache_paths` (a file, or a
   directory containing that filename), then download `url` if still
   missing.
2. Verify the sha256. A mismatch is a hard failure. An existing dest with
   the wrong hash is not overwritten or re-downloaded.
3. Collect codepoints from each job's l10n inputs as raw UTF-8 text (not a
   RON/JSON parser): printable ASCII `U+0020`..`U+007E`, union every
   character in the inputs whose codepoint is `>= U+0020`.
4. Open the source with `TTFont(..., recalcTimestamp=False)`. If the face
   is missing any requested glyph, fail.
5. Subset with fontTools options `layout_features = ["*"]`,
   `name_IDs = ["*"]`, `name_legacy = True`, `name_languages = ["*"]`.
6. Write the output path from the job and print glyph count, size, and
   sha256.

### Parameterization

All product-specific values live in a JSON config (or a thin wrapper that
builds a `SubsetConfig`). The shared script does not hardcode locales,
paths, or hashes.

| Field | Role |
|---|---|
| `source_dir` | Where verified upstream faces are cached (default `target/font-sources`, resolved against `--root`) |
| `cache_paths` | Optional local file or directory paths tried before downloading |
| `faces.<name>.filename` | Upstream file name |
| `faces.<name>.sha256` | Expected digest of that file |
| `faces.<name>.url` | Optional download URL (Noto CJK Sans2.004 raw URL, or any other face the consumer pins) |
| `jobs[].locale` | Label used in logs and missing-glyph errors |
| `jobs[].face` | Key into `faces` |
| `jobs[].input` or `jobs[].inputs` | L10n / source text files used to collect codepoints |
| `jobs[].output` | Subset output path |

Run from a product repo that keeps its own config:

```sh
pip install -r path/to/bevy-kit/tools/requirements.txt
python path/to/bevy-kit/tools/subset_cjk_fonts.py \
  --config tools/font-subset.json \
  --root .
```

`--root` defaults to the current working directory. Relative paths in the
config are resolved against it. A product repo can also vendor the script
at a pinned bevy-kit revision, or import `load_config` / `run_config` /
`subset_font` from a one-file wrapper. Keep the config (or wrapper
constants) in the product repo.

Example configs that match today's product layouts (for adoption only;
this PR does not edit those repos) are in `examples/`:

- `examples/wujindian.font-subset.json`
- `examples/relic-seeker.font-subset.json`

### Verified hashes

These digests were copied from the product scripts. They are not computed
from font bytes in this repository, and they are not defaults inside the
shared script. Consumers must pass them (or their own pins) in config.

| Face | Noto Sans CJK tag | sha256 | Seen in |
|---|---|---|---|
| `NotoSansCJKsc-Regular.otf` | Sans2.004 | `2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b` | relic-seeker and wujindian |
| `NotoSansCJKjp-Regular.otf` | Sans2.004 | `68a3fc98800b2a27b371f2fb79991daf3633bd89309d4ffaa6946fd587f375b5` | relic-seeker only |

### Documented divergences

The shared default follows the common core above. Product-specific
differences stay in config, or are called out here:

- relic-seeker also subsets a Japanese face for `ja`. wujindian is
  Simplified Chinese only (`en`, `zh-Hans`). Face lists belong in config.
- wujindian may copy a sibling cache at
  `../relic-seeker/target/font-sources` before downloading. That path is
  optional `cache_paths` config, not a hardcoded sibling repo.
- relic-seeker's module docstring pins `fonttools==4.68.0`. wujindian does
  not pin a version. This directory pins 4.68.0 in `requirements.txt`.
- Missing-glyph errors in relic-seeker name the locale only. wujindian
  also lists a sample of missing codepoints. The shared tool fails in
  either case and includes a short `U+XXXX` sample (diagnostics only; the
  failure condition is the same).
- Output names, source directories, and l10n paths differ and stay in
  consumer config.

### Tests

Tests use tiny generated fixture fonts and mocks. They do not download or
commit a CJK font.

```sh
pip install -r tools/requirements.txt
python -m unittest discover -s tools/tests -v
```

## Desktop window icons

The window-icon packager lives in `crates/bevy_kit_window` as
`package_app_icons`. See `crates/bevy_kit_window/README.md`. It is not a
fork of a product script; consumers pin this repository and keep their own
artwork and application IDs.
