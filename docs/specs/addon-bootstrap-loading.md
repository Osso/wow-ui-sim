# Addon bootstrap loading

Retail 12.1 and cumulative PTR startup execute annotated files from eligible LoadOnDemand addons without completing their full load. The [live bootstrap capture](../addons/BootstrapOrderProbe_A/README.md) establishes ordering and repeated-load behavior for build 69594.

## What it must do

- [ ] Visit eligible retail 12.1, PTR, and Forever bootstrap-only addons in the normal dependency-ordered startup stream, not a global bootstrap pre-pass. Preserve enabled/profile/screen eligibility; the retail gate extension awaits GREEN verification. A bootstrap-only owner's hard dependencies remain LoD unless an eager full root independently requires them; explicit full loading of the owner loads its dependencies before remaining owner files. This is the simulator bootstrap-only contract, not native-verified dependency behavior.
- [x] Keep eager addon files in literal TOC order, including normal files before and after `[Bootstrap]` entries.
- [ ] Strip every trailing inline annotation from file paths across spaces, tabs, and mixed whitespace, regardless of annotation order. Preserve `[Game]`/`[Family]` path substitutions, game-type inclusion/exclusion, and per-file environment flags. Before `ac9ce1897`, the Forever native `TargetFrameAuraContainer.lua\t\t[AllowLoadGameType mainline] [LoadIntoEnvironment secure]` line retained its first tab-separated annotation in the path and failed as `ENOENT`; parser/loader GREEN remains pending.
- [x] Execute only annotated files during a LoD bootstrap operation. Expose `IsAddOnLoaded` as `true,false` during execution and `false,false` afterward.
- [x] On the first subsequent full load, execute remaining files in TOC order without repeating completed bootstrap files; report `true,true` after completion.
- [ ] A `[Bootstrap]` file runs once in each Lua environment, also when the add-on uses the secure environment. A file that was absent during the bootstrap operation did not run, thus the first full load runs it if it is present then. `ReloadUI` makes new environments, thus the files run again.
- [x] On repeated full loads, execute no files again. Classic startup selection remains outside the retail epoch gate.

## How it works

- [Addon loading pipeline](../addon-loading-pipeline.md)
- [PTR capture and compatibility investigation](../wiki/investigations/ptr-pixel-rounding-probe.md)

## Implementation inventory

- `src/loader/addon.rs` — bootstrap file selection and completion separate from full loading.
- `src/loader/mod.rs`, `startup_addons.rs` — `StartupAddon` records and `retail-12-1-0`-gated `Full`/`BootstrapOnly` ordered discovery.
- `crates/sim-gui/src/bin/wow_sim/addon_loading.rs` — startup dispatch, timing, and `ADDON_LOADED` delivery only for full loads.

## Tests asserting this spec

- `src/toc/tests.rs` — native TargetFrame multiannotation lines, reordered annotation combinations, unchanged file order/environment flags, and game-type exclusions.
- `tests/secureenv_isolation.rs::toc_multiannotations_load_files_in_order_with_secure_environment` — actual annotated file loading, ordered execution, and secure/public environment isolation.

- `tests/load_order.rs` — bootstrap lifecycle through runtime `C_AddOns.LoadAddOn`, eager TOC ordering, concrete bootstrap-owner LoD dependency deferral and eager-root hard dependency control, and exact per-profile discovery snapshots. Retail's 219-addon order excludes the Classic-only `Blizzard_FrameXML` dependencies on UnitPopup and MirrorTimer; their transitive prerequisites consequently move later. PTR's 211-addon fixture is pinned separately.
- Startup loader binary tests — actual scan/load boundary, ordering, and disabled-addon filtering under retail 12.1 and PTR.
- `tests/micro_menu.rs::micro_menu_ej_button_loads_and_opens_panel` — process-level startup and actual Encounter Journal OnClick twice, with no injected bootstrap helper, completed LoD state, open/close assertions, and empty Lua-error JSON.

## Known gaps (current cycle)

- [ ] Private-table identity and SavedVariables visibility during bootstrap have not been live-probed; no parity claim is made for those boundaries.
- [ ] Bootstrap-owner dependency behavior is not native-proven. The simulator regression behind `003128db2` identifies `Blizzard_BarbershopUI` as the actual stray `CharCustomizeFrame` producer: its bootstrap-only startup owner had `RequiredDep: Blizzard_CharacterCustomize`; the former second startup dependency closure promoted that LoD customization addon to `Full`. Removing that second closure keeps dependencies of eager full roots eager, while an explicit later full owner load still orders its dependencies before its remaining files. This is bounded source/simulator evidence only; GUI and final checks remain pending.

## Out of scope

Changing vendor Lua, eagerly loading full LoD addons to hide missing globals, or reordering eager TOC entries. The probe does not establish new dependency rules or ADDON_LOADED delivery during bootstrap-only execution.
