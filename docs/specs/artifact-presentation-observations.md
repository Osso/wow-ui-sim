# Artifact presentation observations

## Contract

- `A_Admin.SetArtifactObservations(json)` replaces the supplied artifact observations. It does not equip items or buy traits. Malformed input, unknown fields, or a current Remix item without its supplied appearance record is rejected without changing the old state.
- `currentRemix` supplies the current item, optional tree and specialization index, and art metadata. `remixAppearances` maps appearance identifiers to required main and optional alternate camera identifiers. `remixSlots` lists occupied Remix artifact inventory slots independently of the panel selection.
- `C_RemixArtifactUI.GetCurrArtifactItemID`, `GetCurrTraitTreeID`, and `GetCurrItemSpecIndex` return their supplied identifier or nil. `GetArtifactArtInfo`, `GetArtifactItemInfo`, and `GetAppearanceInfoByID` return the documented structures/tuples, or no values without the corresponding record. Optional item/appearance/camera identifiers return nil, not zero. `ItemInSlotIsRemixArtifact` checks the supplied equipped-slot set.
- `ClearRemixArtifactItem` clears the current panel selection, not the equipped-slot set or appearance catalog.
- `equippedArt` maps item identifiers to `ArtifactArtInfo`; `C_ArtifactUI.GetEquippedArtifactArtInfo` returns the record for the existing equipped artifact, or no values. `respecCosts` maps viewed artifact item identifiers to supplied costs; `GetRespecCost` reads the cost for the viewed item, with zero when no cost is supplied. The viewed and equipped artifacts remain separate.

## Evidence

VERIFIED declarations: pinned Retail, PTR and Forever `Blizzard_APIDocumentationGenerated/RemixArtifactUIDocumentation.lua` (functions at lines 10–89) and `ArtifactUIDocumentation.lua` (`GetEquippedArtifactArtInfo`, `GetRespecCost`). Retail consumers: `Blizzard_RemixArtifactUI/Blizzard_RemixArtifactUI.lua:79–95,119–137,313–363`, `Blizzard_RemixArtifactTutorialUI/Blizzard_RemixArtifactTutorialUI.lua:49–106`, `Blizzard_FrameXML/ArtifactToasts.lua:20–43`, `Blizzard_Game/Mainline/EventImplementation.lua:526–534`.

INFERRED: the contract projects supplied server/client observations rather than native DB2 or inventory classification algorithms. UNKNOWN: the actual selection lifecycle, whether the spec survives panel close, respec pricing formula and cost units, and the source of equipped-art metadata. Camera identifiers are metadata only; no 3D rendering is implied.
