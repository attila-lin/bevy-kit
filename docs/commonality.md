# Cross-game commonality

Readable evidence used for the first shared extract. Product repositories
were not cloned again and were not modified. Remote GitHub product APIs were
not used after earlier `cursor-github` denials (`scm_repo_not_accessible` for
private game repos; public relic-seeker 404). A missing official
`RequestScmConnect` tool means those remotes stay blocked; local checkouts on
this shared machine were read only.

Update 2026-11-10: the three extracts below read product code with `gh`
(authenticated as the owner) and local clones at cyber `origin/master`
`8a70069`, relic-seeker `origin/main` `c5014a1`, ride-ready `origin/main`
`b6e2be4`. Product trees were read only.

| Repo | Readable source | Access gap |
| --- | --- | --- |
| cyber-xiuxian-factory | local `8a117f6` (through PR `#113`) | no live GitHub API; handbook cites gamepad reconnect `#117`, which is **not** in this tree |
| ride-ready | local `d496b1b` historically; adopted kit via `#124` merge `b6e2be4` (pin `7697bcb`) | no live GitHub API |
| g00 | local `b4619f5` | no live GitHub API; local Bevy pin is `0.20.0` |
| relic-seeker | local `de21645` on `feat/base-workspace` | public URL 404; treated as private, not bypassed |

## Extracted: `bevy_kit_debug`

Shared diagnostics env, frame/entity plugin install, inspector input gate,
and hidden FPS overlay state. Two real implementations already existed
(cyber + ride-ready). See `crates/bevy_kit_debug/README.md` for replacement
points, pins, and consumer upgrade status.

Lighting (`bevy_kit_lighting`) stays as the earlier designated first crate.
It still has one intended consumer and is not claimed as a multi-game extract.

## Extracted: `bevy_kit_input`

| Mechanic | Product evidence |
| --- | --- |
| Ownership stack, modal close arms a release gate | relic-seeker #18 `input_ownership.rs` + `focus.rs` |
| Release gate snapshots before observing release (same-frame tap) | relic-seeker #22 `gate_actions` |
| Disconnect pauses and freezes the clock; resume does not catch up | relic-seeker #22 `battle.rs` (HP 300 -> 278 from replayed wall time) |
| Neutral pad (no button, sticks in dead zone) before input after reconnect | cyber #117 `controller/runtime.rs` `armed`; relic-seeker #18 `require_fresh_action` |
| Swallow input on return from settings | cyber #117 |
| Drop player input while loading | ride-ready #120 `startup.rs` `input_allowed` |

Stays local: bindings and chords, rebind UI, navigation targets, pause UI,
cyber's virtual-keyboard bridge, relic `FocusKind` values.

## Extracted: `bevy_kit_save`

Intersection of cyber #102/#125 (`save.rs`, `save_backup.rs`) and relic-seeker
#4/#20 (`relic_save` `atomic.rs`, `migrate.rs`): sibling temp + fsync +
rename, bounded read with `Missing`, schema peek + per-version decode hook +
future-schema rejection, and recovery (error like relic; quarantine and
`.bak` restore like cyber). Serializers, schema structs, content-version
rules, profile locks, and legacy import stay in the products.

## Extracted: `bevy_kit_pixel_normals`

Port of Pixel Art Lighter v3.6.0 (MIT, Red Hat Sprite). One planned consumer
(relic-seeker 3D pixel planes); approved by the owner on 2026-11-10 as a tool
crate, not a multi-game extract. Byte-identical to the upstream JavaScript on
80 golden cases.

## Compared, not extracted

| Candidate | Evidence | Why it stays out |
| --- | --- | --- |
| Settings / preferences persistence | g00 `apps/game/src/settings/store.rs` (JSON + `G00_SETTINGS_PATH`, language/quality); ride-ready `preferences.rs` (riders, devices, FTP, locale) | same "write JSON somewhere" shape, different schemas and first-launch rules; not a stable shared contract yet |
| BSN reusable UI constructors | relic-seeker explore preview uses `bsn!`; lighting example uses `bsn!` | no second product UI kit to merge; cyber BSN tickets are excluded |
| Loading / cleanup protocol | cyber uses project loading phases and `bevy_asset_loader` | not matched in the other readable trees as a shared protocol |
| i18n | ride-ready Fluent, g00 custom catalogs, cyber custom ftl | handbook already says do not extract |
| Gameplay tick / economy / sync | factory sim vs RTS vs cycling client | models differ; do not unify |
| Inspector / schedule dump / chrome trace wrappers | both cyber and ride-ready use the same optional versions | wrappers would pull egui/inspector into this repo; versions are documented, code stays in each app |

## Fix propagation

This repository is the source of truth for extracted helpers. When a bug or
optimization is found in project A:

1. Implement and test the change in the shared crate, not by copying a patch
   into project B.
2. Say "the library was fixed" only for this repository.
3. Say "the consumer was upgraded" only after that product bumps its pinned
   `rev` and verifies local glue.
4. Until step 3, project B still has the old behavior even if the kit has
   the fix.

Do not re-copy shared helpers back into game trees. If a consumer needs
behavior the kit does not cover (cyber JSON sampler, FPS slot docking,
render-diagnostics opt-in), keep that glue local and call the shared helper
for the common part.

Current consumer pins:

| Consumer | Pin / evidence | Notes |
| --- | --- | --- |
| ride-ready | `#124` merge `b6e2be4`, rev `7697bcbd16dc53e86be13d1bc932b7c3b5a35674` | adopted; optional later bump for `HiddenFpsOverlay::flags` |
| cyber / g00 / relic-seeker | none | still private copy or not integrated |
| `bevy_kit_input` / `bevy_kit_save` / `bevy_kit_pixel_normals` | none yet | draft PR; pin the merge SHA after merge. Library fixed is not consumer adopted |
