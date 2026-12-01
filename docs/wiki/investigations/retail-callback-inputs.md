# Retail callback data on build 70783

Two original Retail callbacks failed before they could finish updating the UI. Their inputs come from different sources: pinned Covenant display data and supplied inspect replies.

## Sanctum reservoir audio

**VERIFIED:** `Blizzard_CovenantSanctum.toc:3–6` selects the LoD bootstrap and XML. The bootstrap's registered Covenant Sanctum interaction runs `InteractionStarted` and shows the frame. The selected `Blizzard_CovenantSanctumUpgrades.lua:167–181,1068–1077` calls `PlaySound(covenantData.reservoirFullSoundKitID)` when the reservoir is full; the old `C_Covenants.GetCovenantData` table omitted that field. The error is not from the window-opening sound or the NineSlice layout. The four exact-build UI display records supply different numeric kit IDs. The projection follows the matching field names and is **INFERRED** beyond the exercised reservoir calls.

## Inspect Guild realm text

**VERIFIED:** `Blizzard_InspectUI_Mainline.toc:2–11` selects the LoD Mainline original. `InspectGuildFrame.lua:6–8,17–30` formats a fourth result on a matching `INSPECT_READY`, including when the tab is hidden. The old simulator produced at most three results. The four documented result types are **VERIFIED** (R88h133); the no-guild tuple is **INFERRED** and native event timing is **UNKNOWN**.

## Sources

- [Sanctum sounds contract](../../specs/covenant-sanctum-sound.md) — pinned DB2 export provenance and original consumer.
- [Inspect Guild contract](../../specs/inspect-guild-info.md) — result types, supplied observations, and native limits.
- [Character service display catalog](../../specs/character-service-display-catalog.md) — another original Glue consumer of supplied typed rows.
- [Mount-equipment apply](../../specs/mount-equipment-apply.md) — separates request acceptance from host completion.

## See Also

- [[consumer-selection-and-red-proof]] — original consumer selection and proof limits.
