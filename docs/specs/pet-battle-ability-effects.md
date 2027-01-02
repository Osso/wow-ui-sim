# Retail battle-pet ability substitutions

The original Pet Journal and floating battle-pet ability tooltip parse the same 70783 descriptions. They read DB2 numeric inputs through `C_PetBattles` rather than a second text formatter.

## What it must do

- [ ] Mists gives the numbers and ability texts of its own tables (5.5.4.71089). Forever, Era and Anniversary have no ability rows (VERIFIED in the local Forever and Era files), so the queries find nothing there.
- [ ] The pet journal lists the abilities of a species from the same tables. A species or an ability without a row has none.
- [ ] Provide authored accuracy, damage points, effect-duration and ability-state values to the original tooltips. Metal Fist and Overtune must show distinct damage; Overtune must also show its speed change and duration.
- [ ] Keep the original tooltip's power scaling and pet-school name selection; the same floating ability at two supplied power values must show different damage.
- [ ] VERIFIED (70688 native, R88h157): `GetAbilityEffectInfo` uses one-based turn and effect indices; nonpositive indices bypass lookup. A matching parameter publishes its signed value, including zero. The simulator returns no values for nonpositive indices and INFERRED nil for an absent parameter.
- [ ] VERIFIED (70688 native, R88h258): the proc selector counts normal turns in a type-0 pass, then type-1 turns, and returns the one-based matching event ordinal. INFERRED for Retail 70783: sort by stored order and row ID within a type, and use the same ordinal for the effect lookup. Unknown live iterator ordering within a type and public missing-proc arity.
- [ ] VERIFIED (70688 native, R88h157): `GetAbilityStateModification(abilityID, stateID)` publishes the matched row value, or numeric zero when no row matches.
- [ ] VERIFIED (70688 native, R88h258): present BattlePetAbility record publishes the mask-2 Flags test as its eighth Boolean. INFERRED for matching-key Retail 70783 data; preserve the explicit supplied battle-runtime result. Stock tooltip hides both family hint rows on truthy eighth result, not based on ability description.
- [ ] VERIFIED (70783 UI, R88h157): `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:1537–1578,1623–1630` uses health and max health 100, power and speed 0 without a pet ID (including Metal Fist and Overtune). With a pet ID it reads the pet's stats. These inputs are not ability stats.
- [ ] Forever has no ability tables (VERIFIED: build 1.60.1.70707), so each ability gives nil for a parameter and zero for a state modification.

## How it works

- [Retail visible UI audit 8](../wiki/investigations/retail-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-housing/src/c_api/pet_battle_effects.rs` — catalog queries.
- `crates/sim-housing/src/c_api/c_pet_journal/abilities.rs` — species and ability lists.
- `data/blizzard/db2/mists-5.5.4.70268/battle-pet-provenance.json` — Mists source files, of the build of the UI files; no row is left out.
- `data/blizzard/db2/retail-12.1.5.70783/pet-ability-effects.provenance.json` — source hashes and generator.

## Tests asserting this spec

- `tests/mists_pet_battle_ui.rs` — Mists numbers of Scratch.
- `tests/pet_info.rs` — the journal list of species 39 and Metal Fist; no abilities on Forever, Era and Anniversary.
- `tests/retail_visible_ui_8.rs` — native Lua journal hover and floating ability tooltip.
- `tests/retail_visible_ui_56.rs` — original chat-link tooltip for Call Lightning and Leech Life. The asserted amounts are simulator output from supplied stats and matching base rows, not native tooltip captures. The Healing Wave and Repair links verify hidden family hints with Metal Fist as the visible damage control.

## Known gaps (current cycle)

- [ ] INFERRED: normal turns and effect rows follow DB2 `OrderIndex`. Ordering of multiple proc rows is not established for the native iterator (R88h258). The simulator selector and effect lookup share one deterministic ordering.
- [ ] UNKNOWN (70688 native, R88h157): missing-parameter return arity and return arity after the unmatched-state zero push. VERIFIED (70783 UI): the parser rejects a missing attribute and accepts numeric zero.

## Out of scope

Pet battle combat simulation, a second Lua text parser, and changing Blizzard tooltip code.
