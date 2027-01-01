# FontString alpha gradient

FontString text reveal and its completion boolean. Producer: `crates/sim-frames/src/lua_api/frame/methods/misc/alpha_gradient.rs`; rendering: `crates/sim-gui/src/render/glyph.rs`. Source: clean-room answer 447 (static analysis of Retail 12.1.5, PTR 12.1.7, Mists 5.5.4, Forever 1.60.1). VERIFIED and INFERRED are its labels. Era and Anniversary follow Mists (ASSUMPTION); Wrath differs only where stated.

## What it must do

- [ ] Count letters from 0: each visible character, spaces included. Markup and line breaks do not count (VERIFIED Retail, INFERRED elsewhere). A shaped cluster uses its first character.
- [ ] With text alpha `A` (0..255), `step = floor(A / length)` and `k = letter - start`: alpha `A` before `start`; then `max(0, A - 2k * step)` at the left edge and `max(0, A - (2k + 1) * step)` at the right edge, blended across the letter; 0 from `start + length` (VERIFIED). Geometry and RGB stay. Colored segments continue the same count. The outline has the same gradient (ASSUMPTION).
- [ ] Draw no shadow for text with a gradient (VERIFIED: its alpha becomes 0).
- [ ] Cut both arguments toward zero. Raise an error for a value that is no number or outside 32 bits.
- [ ] Refuse `length <= 0` with "length must be greater than 0" and keep the stored gradient (VERIFIED). Wrath: a length of 0 or less removes the gradient (ASSUMPTION from `FrameXML/QuestInfo.lua:107`, which calls `(0, 0)` on text that must stay visible).
- [ ] Store a negative start, but do not apply it.
- [ ] Return true when both values equal the stored values, or when `0 <= start < letters`; else false. Clipping, font size and wrapping have no effect.
- [ ] `SetText` keeps the gradient (INFERRED). `ClearAlphaGradient` removes it; `GetAlphaGradient` then gives -1, 0 (VERIFIED), also on a new FontString (INFERRED).
- [x] Drive the original Wrath and Mists Classic quest callbacks through gradual progress and the 1024 instant-progress convention.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)
- [Widget system](../widget-system.md)

## Implementation inventory

- `src/widget/frame_types.rs`: stored gradient and the alpha of the letter edges.
- `crates/sim-frames/src/lua_api/frame/methods/misc/alpha_gradient.rs`: setter state and completion result.
- `crates/sim-gui/src/render/glyph.rs`, `crates/sim-gui/src/render/glyph/text_emit.rs`: letter positions and alpha paint.
- `src/iced_app/quad_builders.rs`: FontString paint and colored-segment offsets.

## Tests asserting this spec

- `tests/fontstring_alpha_gradient.rs`: letter count, return values, refused arguments, replacement, clearing and empty text.
- `src/iced_app/quad_builders_alpha_gradient_tests.rs`: concrete emitted glyph alpha and unchanged geometry.
- `tests/wrath_quest_alpha_gradient.rs`: two original cached Wrath initializer/callback paths; pending progress, exact completion, dependent alpha, Accept state, retained gradient, idle completed callback and original `WriteQuest` request/kit 3093.
- `tests/mists_quest_alpha_gradient_characterization.rs`: two explicitly selected cached Mists callback paths with original hide/show helpers and two dependent frames. Loads the complete hash-pinned Wrath `SoundKitConstants.lua` from the Mists cache; no sound stub.
- `tests/common/quest_alpha_gradient.rs` and `tests/fixtures/quest_alpha_gradient/{wrath,mists}.lua`: shared hash-checked complete-source loader, real widgets and explicit error capture.

Public consumer citations (cache root `~/.cache/wow-ui-sim/blizzard-ui`): Wrath `FrameXML/QuestInfo.lua:3-16,479-492`, constants `FrameXML/QuestFrame.lua:4-6`; Mists `AddOns/Blizzard_UIPanels_Game/Classic/QuestFrame.lua:4-6,799-814`, dependent helpers `AddOns/Blizzard_UIPanels_Game/Wrath/QuestInfo.lua:919-945`. Wrath's cache places the consumer beside AddOns, not inside it; tests use that literal location, without an alternate-source fallback.

## Known gaps (current cycle)

- [ ] Native returns true while the text is not built yet. Our text is always built, so the call never returns true for that reason.
- [ ] Spaces dropped at an automatic wrap count here; native does not count them (INFERRED).
- [ ] A negative start removes an earlier fade at once; native keeps it until the text is built again (INFERRED).
- [ ] Values above 32767 do not wrap (INFERRED native: 16-bit storage).

- [x] User separately approved units/taper/completion; API and three renderer cases per Retail/Wrath profile reached RED then GREEN.
- [x] Original Wrath callbacks: 2/2 passed with `--no-default-features --features sound,gui,casc,client-wrath`, integration selector `wrath_quest_alpha_gradient::`. Legacy `PlaySound("WriteQuest")` no longer blocks this proof.
- [x] Separate Mists characterization: 2/2 passed with `--no-default-features --features sound,gui,casc,client-mists`, integration selector `mists_quest_alpha_gradient_characterization::`. Initial run failed setup because the harness omitted vendor sound constants; loading that original file fixed setup. Neither run establishes gradient RED → GREEN: the producer was already merged; these are missing-proof coverage.
- [ ] Fixed-setting gradual scheduled dependent fades, automatic Mists profile selection, native and broader acceptance remain unexecuted. Startup observations are separate and Wrath remains a failing compatibility inventory.

Both gradual cases use 28 letters with Unicode, spaces and line breaks. They change the fading setting from `"0"` to `"1"` only before the completing tick, selecting immediate dependent reveal without replacing callbacks or scheduling helpers. Wrath executes the original initializer's 1024 branch; Mists supplies post-OnShow progress 1024 and does not execute OnShow. Completion clears `fading`, not the stored gradient, and reveals already-shown alpha-zero dependents without claiming `Show()` behavior.

Proof receipts: `/home/osso/.local/state/wow-ui-sim/handoff/t4-wrath-callback-tests/` (`wrath-tests.log`, `mists-tests-corrected.log`, `proof-ledger.json`). Wrath passed at `5671220c1`; Mists passed at `f7674e2e0` after the harness-only prerequisite correction. No simulator or vendor behavior changes.

## Combined-tree callback proof

After rebasing onto master `f452d5a4b`, all five bounded gates passed on revision `8debcce7c375ea24deaf795bbafe4d5506b54b4b`, tree `fadd70738ec003f5ba3b092149101ee6d99b7eb5`. Wrath selected both named callback cases: **2 passed, 0 failed, 8241 filtered**; Mists selected both named characterization cases: **2 passed, 0 failed, 8354 filtered**. No zero-selection run or harness invalidation occurred.

Both `cargo check --locked -j1 --no-default-features --features sound,gui,casc,client-<profile>` gates (Wrath and Mists, default check targets) and workspace `cargo fmt --all -- --check` exited 0. The existing `UnitRole::{Tank,Healer,Damage}` dead-code warning appeared in both tests and checks, without suppression. This proves the rebased callback initialization/compilation boundary, not the excluded native, scheduler, startup or broader acceptance boundaries.

Complete commands, output, toolchain and receipts: `/home/osso/.local/state/wow-ui-sim/handoff/t4-combined-rerun/`; appended records: `/home/osso/.local/state/wow-ui-sim/handoff/t4-wrath-callback-tests/proof-ledger.json`. Each Cargo gate ran asynchronously in a user systemd unit with `MemoryMax=9G`, slot-0 and admission `ADD`. Tests used byte-exact isolated copies of current persisted CVars; original stat/hash stayed unchanged before/after every gate. This documentation-only follow-up does not invalidate that proof.

## Out of scope

Native thresholds, malformed/nonfinite input redesign, ScrollBox edge fades ([frame alpha gradient](frame-alpha-gradient.md)), vendor edits, quest acceptance effects, automatic Mists branch-selection proof and other-profile acceptance.
