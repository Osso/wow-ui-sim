# Retail battle-pet ability substitutions

The original Pet Journal and floating battle-pet ability tooltip parse the same 70783 descriptions. They read DB2 numeric inputs through `C_PetBattles` rather than a second text formatter.

## What it must do

- [ ] Provide authored accuracy, damage points, effect-duration and ability-state values to the original tooltips. Metal Fist and Overtune must show distinct damage; Overtune must also show its speed change and duration.
- [ ] Keep the original tooltip's power scaling and pet-school name selection; the same floating ability at two supplied power values must show different damage.
- [ ] INFERRED: Normal turn and effect lookup follows the authored indices. Return no value for an absent parameter rather than treating it as an authored zero.

## How it works

- [Retail visible UI audit 8](../wiki/investigations/retail-visible-ui-audit8.md)

## Implementation inventory

- `src/c_api/pet_battle_effects.rs` — catalog queries.
- `data/db2/retail-12.1.5.70783/pet-ability-effects.provenance.json` — source hashes and generator.

## Tests asserting this spec

- `tests/retail_visible_ui_8.rs` — native Lua journal hover and floating ability tooltip.

## Known gaps (current cycle)

- [ ] Procedural event-to-turn index rules and missing-value native parity are UNKNOWN (R88h157).

## Out of scope

Pet battle combat simulation, a second Lua text parser, and changing Blizzard tooltip code.
