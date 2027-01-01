# Retail Pet Journal mutations and filters

The original Retail Pet Collection consumes owned-pet GUIDs and state from `C_PetJournal`. All behavior below is session-local; native constraints and event timing are not claimed.

## What it must do

- [ ] Dragging an owned journal row places its GUID on the shared cursor; `GetCursorInfo()` returns `"battlepet", petID`. `SetPetLoadOutInfo(slot, petID)` assigns an eligible owned battle pet to one of the three slots. Moving an already-slotted pet exchanges the slot contents. The loadout query returns that GUID and the configured initial ability IDs from the verified species catalog. Clearing a battle-pet cursor emits `BATTLE_PET_CURSOR_CLEAR`.
- [ ] The Rename popup updates the owned pet's custom name. An empty name restores the species name. Set Favorite and Remove Favorite update the same owned record that row and card queries read.
- [ ] Collected, not collected, battle, and non-combat filter selections are per-environment. Both membership categories initially show; the flag selection composes with search and controls the displayed count and index mapping. Reset restores the defaults.
- [ ] A changed name, favorite, loadout or collection selection triggers `PET_JOURNAL_LIST_UPDATE`, so the original panel refreshes from the same state. No new pet identity is created by these mutations.

## Evidence

**VERIFIED:** selected Retail `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:20–32,172–173,262–270,527–529,612–623,930–934,1001–1002,1050–1059,1481–1509` and `Blizzard_PetCollection.xml:571–603` call these producers and refresh the list and loadout. `PetJournalInfoDocumentation.lua:182–198,228–233,389–395` declares the loadout query, favorite aggregate and journal event. `CursorConstDocumentation.lua:142` defines BattlePet cursor mode 16; `CursorDocumentation.lua:25` declares the clear event. The other legacy calls are present in the selected consumer and Retail secure-publication data.

**VERIFIED (R88h159, Retail 70688):** a successful battle-pet journal pickup publishes exactly `"battlepet", petGUID`; placing it on an action slot reads back `"summonpet", petGUID`. The stable-pet cursor is distinct. The original ActionButton pet-icon update checks `summonpet`.

**INFERRED:** ownership eligibility, initial visibility, local event timing, and loadout exchange behavior. The original UI chooses the lower three abilities from the catalog when no ability is selected; no synthetic ability IDs are used. Native rename validation and favorite sort order remain unknown.

## How it works

- [Retail visible UI audit 10](../wiki/investigations/retail-visible-ui-audit10.md)

## Implementation inventory

- `src/c_api/c_pet_journal/mutations.rs` — owned-pet mutations, loadout and filter selections.
- `crates/sim-housing/src/c_api/c_pet_journal/abilities.rs` — catalog abilities for new loadout assignments.
- `src/c_api/c_pet_journal.rs` — shared filtered journal projection.
- `crates/sim-base/src/lua_api/globals/real/cursor_model.rs` — battle-pet cursor mode and clear notification.

## Tests asserting this spec

- `tests/retail_ui_audit10.rs`: original pet drag fills two slots, original Rename dialog accepts two names, favorite menu toggles both values, and collected filter changes the displayed count and toggles back.

## Known gaps (current cycle)

- [ ] Native rename validation, favorite ordering, initial checkbox state, loadout lock/eligibility and event order remain unknown.

## Out of scope

Native battle simulation, release/cage and server persistence are not modeled by this contract.

## Release, sort and additional filters

- VERIFIED: original Retail `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:65–76,129–152,192–212,940–947,1513–1521` invokes release, sort, family and source operations. R88h175 verified name lookup of catalog-only pets returns species ID and nil.
- INFERRED: permitted unslotted release invalidates the owned GUID, clears its owned attributes, preserves the species catalog and publishes a journal update. An explicit later collection obtains a new simulator GUID.
- INFERRED: sort choices project stable name ascending, level/rarity descending, family ascending; 0 retains original scenario order. Family/source flags start checked, reset with the other filters, and control membership independently. Unknown source metadata remains included when any source is selected; no native classifications are fabricated.
- UNKNOWN: native tie order, favorites precedence, sort/filter defaults, source classification, release server settlement and notification order.
