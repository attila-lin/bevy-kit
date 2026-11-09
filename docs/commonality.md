# Cross-game commonality

Readable evidence used for the first shared extract. Product repositories
were not cloned again and were not modified. Remote GitHub product APIs were
not used after earlier `cursor-github` denials (`scm_repo_not_accessible` for
private game repos; public relic-seeker 404). A missing official
`RequestScmConnect` tool means those remotes stay blocked; local checkouts on
this shared machine were read only.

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

## Compared, not extracted

| Candidate | Evidence | Why it stays out |
| --- | --- | --- |
| Settings / preferences persistence | g00 `apps/game/src/settings/store.rs` (JSON + `G00_SETTINGS_PATH`, language/quality); ride-ready `preferences.rs` (riders, devices, FTP, locale) | same "write JSON somewhere" shape, different schemas and first-launch rules; not a stable shared contract yet |
| Gamepad reconnect neutral gate | handbook records cyber `#117` | not present in readable cyber tree `8a117f6`; no second readable implementation |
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
