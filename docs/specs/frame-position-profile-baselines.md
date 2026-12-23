# Profile frame-position baselines

`tests/frame_positions.rs` checks the profile-selected Blizzard UI on a 1600×1200 default canvas. Native-source derivations and remaining model boundaries belong in [frame-position baseline drift](../wiki/investigations/frame-position-baseline-drift.md).

## What it must do

- [x] Keep all 28 case names and the one-pixel geometry and 0.02 alpha tolerances.
- [x] Use profile-native minimap dimensions, header extents and preset anchors, not the Retail rectangle for every profile.
- [x] Assert the default minimap parent, dimensions, scale and anchors before comparing rectangles.
- [x] Use native frame names and test absence when the selected profile source excludes a frame.
- [x] Assert native absence of `ObjectiveTrackerFrame` on Mists, Era and Anniversary instead of seeding the placeholder.
- [x] Change a baseline only with a native XML/Lua derivation; retain failures caused by missing or incorrect simulator inputs.
- [x] Assert Mists player/target/focus Edit Mode anchor inputs and source-derived Party, CompactParty and PaladinPowerBar rectangles.
- [x] Derive Mists ChatFrame1's managed bottom anchor from the selected Edit Mode anchor and visible managed-frame inputs.
- [x] Derive Mists bags, aura, action-bar, status-bar and right-container rectangles from selected Blizzard source; assert ObjectiveTrackerFrame absence where its addon is not selected.
- [x] Keep Retail clean and reduce failure names on PTR, Forever, Mists, Era and Anniversary relative to master `3ca96ba58`.
- [x] Reconcile Forever bag, status-manager and managed-right geometry from pinned Camelot inputs; assert bag registration/dimensions/preset, keyboard-manager anchor, and the visible managed-child width bound before geometry. Do not treat the status manager as its Edit Mode child bars.
- [ ] Keep the place and size that Edit Mode gives ChatFrame1, also from a saved layout after a restart. Preset size: 430×120 (Classic) on Mists, Era and Anniversary, 430×170 (Modern) on Retail, PTR and Forever. Preset bottom offset: 50 on Retail and PTR, 145 on Forever.
- [ ] Compare the Era and Anniversary right container with the width of `QuestWatchFrame`, and assert its right edge, y and height.

## Action-bar fixture stages

- [x] `tests/action_bar.rs` must distinguish a late-registered Retail BagsBar's XML anchor (Y=0 before the next layout update) from PTR's startup-applied preset anchor (Y=10).
- [x] Retail and PTR must both apply the selected Modern Bags preset Y=10 after a non-default displacement. Assert preset selection and absence of saved-layout inputs before checking the applied anchor.

## How it works

- [Source derivations and evidence boundary](../wiki/investigations/frame-position-baseline-drift.md)

## Implementation inventory

- `src/lua_api/chat_init.rs`: chat startup; sets a place and size only before Edit Mode did.
- `tests/frame_positions.rs`: shared startup fixture, named geometry/alpha assertions and profile-native input checks.

## Tests asserting this spec

- `tests/frame_positions.rs`: custom `frame_positions` harness; parse `test NAME ... FAILED`, not a libtest failures block.
- `tests/edit_mode_restart.rs::modern_preset::saved_chat_place_and_size_survive_a_restart`

## Known gaps (current cycle)

- [x] Reconcile source-proven stale expectations without accepting zero-anchor or placeholder geometry as native output.
- [x] Record residual per-profile failures and native-input questions in the untracked lane report.
- [ ] Keep the Era and Anniversary bags rectangle failing until the native `IsKeyRingEnabled` result is known; do not use simulator-observed rectangles.

## Out of scope

Wrath, tolerance increases, vendor edits, guessed Classic startup inputs, unrelated integration failures and claims of whole-client native parity.
