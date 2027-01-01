# Artifact presentation observations

The Retail and Forever Legion and Remix artifact models expose supplied presentation and respec data to the original artifact consumers. The Remix model separates equipped slots from the current panel selection. Other profiles retain their prior surface.

## What it must do

- [ ] INFERRED: `A_Admin.SetArtifactObservations(json)` replaces supplied artifact observations. It rejects malformed input, unknown fields, and a current Remix item without its supplied appearance record without changing the old state.
- [x] VERIFIED: `currentRemix` supplies current item, tree, specialization and art metadata. The original panel displays distinct supplied title, background kit, camera IDs and alternate-model stacking. The original tutorial selects its supplied spec bit and equipped slot.
- [x] VERIFIED: `ClearRemixArtifactItem` clears the current panel selection, not the equipped-slot set. The original hide method clears the selected item/tree for two different supplied selections.
- [ ] INFERRED: `GetArtifactArtInfo`, `GetArtifactItemInfo`, and `GetAppearanceInfoByID` return the documented structures/tuples or no values without the corresponding record. Optional item/appearance/camera IDs return nil, not zero.
- [x] VERIFIED: `equippedArt` maps item IDs to `ArtifactArtInfo`; `C_ArtifactUI.GetEquippedArtifactArtInfo` selects the existing equipped artifact's metadata. The original level-up toast displays two supplied titles for distinct equipped items.
- [x] VERIFIED: `respecCosts` maps viewed artifact item IDs to supplied costs. The original respec event chooses the insufficient-power or confirmation dialog using the cost and remaining points.
- [ ] INFERRED: `GetRespecCost` returns zero when no cost is supplied.

## How it works

- [C API compatibility model boundary](../../AGENTS.md#c-api-boundary).

## Implementation inventory

- `src/c_api/c_artifact_ui/supplement.rs`: artifact observations, host input, query and selection clearing.
- `crates/sim-items/src/c_api/c_artifact_ui/mod.rs`: existing namespace registration.
- `src/c_api/scenario_observations.rs`: observation storage and Admin registration.

## Tests asserting this spec

- `tests/c_artifact_ui_globals.rs`: original Remix panel, Remix tutorial, artifact level-up toast, artifact respec event and Forever projection tests.

## Evidence

VERIFIED declarations: pinned Retail, PTR and Forever `Blizzard_APIDocumentationGenerated/RemixArtifactUIDocumentation.lua` (functions at lines 11–85) and `ArtifactUIDocumentation.lua` (`GetEquippedArtifactArtInfo`:290, `GetRespecCost`:657). Retail consumers: `Blizzard_RemixArtifactUI/Blizzard_RemixArtifactUI.lua:79–95,119–137,313–363`, `Blizzard_RemixArtifactTutorialUI/Blizzard_RemixArtifactTutorialUI.lua:49–106`, `Blizzard_FrameXML/ArtifactToasts.lua:20–43`, `Blizzard_Game/Mainline/EventImplementation.lua:526–534`.

## Known gaps (current cycle)

UNKNOWN: the actual native selection lifecycle, whether the spec survives panel close, respec pricing formula and cost units, and the source of equipped-art metadata. The model accepts supplied observations until native evidence is available.

## Out of scope

3D rendering: camera identifiers are presentation metadata only.
