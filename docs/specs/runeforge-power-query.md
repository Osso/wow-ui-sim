# Runeforge powers

`Blizzard_EncounterJournal/Mainline/Blizzard_LootJournal.lua` and `Blizzard_RuneforgeUI` list the runeforge powers.

## What it must do

- [ ] Retail and PTR have the 261 rows of `RuneforgeLegendaryAbility` with the texts, icons, slots and the source of each. WoW Forever has no such table, so its lists are empty without an input.
- [ ] `GetRuneforgePowersByClassSpecAndCovenant([classID, specID, covenantID, filter])` gives IDs. VERIFIED on Retail and Forever (clean room 657, 12): the specialization is tested before the class; a covenant rejects only the powers of another covenant; a filter outside 0 to 3 rejects all; owned powers come first, then those of no or the own covenant, then the smaller specialization set, the set ID and the power ID. INFERRED: the filter `Relevant` rejects only the state `Invalid`.
- [ ] `GetRuneforgePowerInfo(powerID)` and `GetRuneforgePowerSlots(powerID)` give the record of a row. INFERRED: a power of one specialization has its name as `specName`, a power of several has none. The state is `Available` for an owned power, otherwise `Unavailable`.
- [ ] The shipped character owns no power. `A_Admin.SetRuneforgeAvailability` gives the owned ones in `ownedPowers`; `powers` replaces the rows of the client ([quotes](runeforge-catalog-quotes.md)).

## Implementation inventory

- `src/c_api/c_legendary_crafting/catalog.rs`, `data/blizzard/runeforge_powers.tsv`, `tools/gen_runeforge_powers.py`

## Tests asserting this spec

- `tests/runeforge_crafting.rs`
