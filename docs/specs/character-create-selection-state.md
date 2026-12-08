# Character creation race selection

VERIFIED: Retail Glue `Blizzard_CharacterCreate/Blizzard_CharacterCreate.toc:2,5` selects `Blizzard_CharacterCreate.lua:1634–1683`. Forever Glue `Blizzard_CharacterCreate/Blizzard_CharacterCreate.toc:2,6–7` selects `Camelot/Blizzard_CharacterCreate.lua:1770–1783`. Their original `UpdateState` reads the selected race ID and derives the faction from its catalog row. These methods have no matching declaration in either pinned generated API documentation set.

## What it must do

- [ ] INFERRED: Retail and Forever read the supplied current race ID from simulator state. The original UI displays the matching race and faction.
- [ ] INFERRED: A valid `SetSelectedRace` updates that same state, clearing altered form only when the race changes.
- INFERRED: Preserve the existing offline Human selection and first catalog row behavior for unknown requested IDs. Native default and invalid-ID policy are UNKNOWN.

## Implementation inventory

- `src/c_api/c_character_creation.rs`: selection and catalog lookup.
- `src/lua_api/state/sim_state.rs`: supplied race selection.

## Tests asserting this spec

- `tests/glue_character_select.rs`: original race-selection consumer.
- `tests/character_create_altered_form.rs`: altered form transitions.

## Out of scope

Native race eligibility and complete race catalog replacement.
