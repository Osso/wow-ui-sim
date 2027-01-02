# Artifact presentation observations

The Retail and Forever Legion and Remix artifact models expose supplied presentation and respec data to the original artifact consumers. The Remix model separates equipped slots from the current panel selection. Other profiles retain their prior surface.

## What it must do

- [ ] INFERRED: `A_Admin.SetArtifactObservations(json)` replaces supplied artifact observations. It rejects malformed input, unknown fields, and a current Remix item without its supplied appearance record without changing the old state.
- [x] On Retail and PTR `SocketInventoryItem` and `C_Container.SocketContainerItem` open the view of an artifact item and fire `ARTIFACT_UPDATE(true)`; only the second returns a value, true. Names, art, appearances, powers, links and relic socket types come from the client tables (`data/blizzard/artifacts.tsv`, `tools/gen_artifacts.py`). VERIFIED for Retail (answer 688); PTR is INFERRED.
- [x] An artifact item has no purchased ranks, power or relics: each power has rank 0, its table maximum and the cost of the first row of `gametables/artifactlevelxp.txt` (100 in both tiers), and hidden powers (flag 8) are left out. VERIFIED (answers 688 and 689).
- [x] `IsArtifactDisabled()` is false only for artifact category 2 (VERIFIED, answer 689), so the original window shows a Legion weapon as disabled: grey title, no points.
- [x] An appearance is unlocked without an unlock condition and not obtainable with flag 8. VERIFIED (answer 689).
- [ ] Not modelled, visible only at a forge: the test of an unlock condition (it counts as not met) with its failure text, hidden appearances (flag 2, set flag 1), and the obtainable rule of flag 0x10.
- [x] INFERRED: all relic slots of an item are open, because an item has no sockets added by bonuses here (answer 689: a slot at or above the present socket count is locked).
- [ ] Not modelled, without effect on a disabled artifact: the number of artifacts in the bags and worn slots (0), the tier modifier and the artifact power of an item.
- [ ] UNKNOWN: the appearance that an item shows first; the one with flag 1 is used.
- [x] `C_ArtifactUI.Clear()` empties the view and always fires `ARTIFACT_CLOSE`. VERIFIED (answer 688).
- [x] Lua counts artifact tiers from 1 (VERIFIED, `Blizzard_ArtifactPerks.lua:289`), the power table from 0. An item without tier data (item modifier 24) is in the first tier, and `GetPowers` does not filter by tier. VERIFIED (answer 689).
- [x] VERIFIED: `currentRemix` supplies current item, tree, specialization and art metadata. The original panel displays distinct supplied title, background kit, camera IDs and alternate-model stacking. The original tutorial selects its supplied spec bit and equipped slot.
- [x] VERIFIED: `ClearRemixArtifactItem` clears the current panel selection, not the equipped-slot set. The original hide method clears the selected item/tree for two different supplied selections.
- [ ] INFERRED: `GetArtifactArtInfo`, `GetArtifactItemInfo`, and `GetAppearanceInfoByID` return the documented structures/tuples or no values without the corresponding record. Optional item/appearance/camera IDs return nil, not zero.
- [x] VERIFIED: `equippedArt` maps item IDs to `ArtifactArtInfo`; `C_ArtifactUI.GetEquippedArtifactArtInfo` selects the existing equipped artifact's metadata. The original level-up toast displays two supplied titles for distinct equipped items.
- [x] VERIFIED: `respecCosts` maps viewed artifact item IDs to supplied costs. The original respec event chooses the insufficient-power or confirmation dialog using the cost and remaining points.
- [ ] INFERRED: `GetRespecCost` returns zero when no cost is supplied.

## How it works

- [C API compatibility model boundary](../../AGENTS.md#c-api-boundary).

## Implementation inventory

- `crates/sim-items/src/artifacts.rs`: client tables and the view of an item; `container_socketing.rs` opens it.
- `src/c_api/c_artifact_ui/supplement.rs`: artifact observations, host input, query and selection clearing.
- `crates/sim-items/src/c_api/c_artifact_ui/mod.rs`: existing namespace registration.
- `src/c_api/scenario_observations.rs`: observation storage and Admin registration.

## Tests asserting this spec

- `tests/c_artifact_ui_panel/window.rs`: the view of an item and the original window.
- `tests/c_artifact_ui_globals.rs`: original Remix panel, Remix tutorial, artifact level-up toast, artifact respec event and Forever projection tests.

## Evidence

VERIFIED declarations: pinned Retail, PTR and Forever `Blizzard_APIDocumentationGenerated/RemixArtifactUIDocumentation.lua` (functions at lines 11–85) and `ArtifactUIDocumentation.lua` (`GetEquippedArtifactArtInfo`:290, `GetRespecCost`:657). Retail consumers: `Blizzard_RemixArtifactUI/Blizzard_RemixArtifactUI.lua:79–95,119–137,313–363`, `Blizzard_RemixArtifactTutorialUI/Blizzard_RemixArtifactTutorialUI.lua:49–106`, `Blizzard_FrameXML/ArtifactToasts.lua:20–43`, `Blizzard_Game/Mainline/EventImplementation.lua:526–534`.

## Known gaps (current cycle)

UNKNOWN: the actual native selection lifecycle, whether the spec survives panel close, respec pricing formula and cost units, and the source of equipped-art metadata. The model accepts supplied observations until native evidence is available.

## Out of scope

3D rendering: camera identifiers are presentation metadata only.
