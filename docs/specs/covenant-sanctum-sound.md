# Retail Covenant Sanctum sounds

The original Sanctum retrieves the active Covenant's display data on opening. The upgrades tab uses that data when the anima reservoir is full.

## What it must do

- [ ] Opening the original full reservoir requests the corresponding Covenant's sound kit without an argument error. VERIFIED (70783 UI, R88h157): the panel-open sound is `SOUNDKIT.UI_COVENANT_SANCTUM_OPEN_WINDOW`; the full-reservoir alert uses the selected Covenant's `reservoirFullSoundKitID` and the deposit button calls `DepositAnima()`. Do not use the open-window sound as a fallback for either path.
- [ ] For each Covenant with a display row, return the ten sound fields declared by `CovenantsDocumentation.lua:63–77` from the matching 70783 `UiCovenantDisplayInfo` row. The source columns and values are VERIFIED; the field projection is INFERRED from the matching names and original consumer at `Blizzard_CovenantSanctumUpgrades.lua:1074`.

## How it works

- [Covenant Sanctum original callbacks](../wiki/investigations/retail-callback-inputs.md)

## Implementation inventory

- `crates/sim-quests/src/c_api/covenant_display.rs` — publishes the pinned Retail fields.
- `data/blizzard/db2/retail-12.1.5.70783/covenant-display.provenance.json` — source hashes, join inputs, and sound column order.

## Tests asserting this spec

- `tests/blizzard_covenant_sanctum_loads.rs` — opens the original full reservoir with Kyrian and Venthyr supplied as the active Covenant.

## Out of scope

- Actual audio device playback and sound handles.
- A Sanctum interaction without a chosen Covenant: UNKNOWN (70688 native, R88h157) whether the full or deposit paths are reached, and what sound or spell, if any, is used. There is no verified fallback.
- NineSlice data.
