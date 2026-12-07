# Retail character-name validation

The original Retail Glue name-availability widget calls `C_CharacterCreation.IsCharacterNameValid(name)` before it asks the server whether the name is available. On rejection it looks up the returned GlobalString key. VERIFIED (R88h199, Retail 70688): the native function accepts a required string; status zero is accepted with no reason; statuses 1–17 map to named rejection keys; a higher unsigned status maps to `CHAR_NAME_FAILURE`.

## What it must do

- [x] Read the supplied validator status for the exact name. Publish `false` and its mapped key on rejection. The original tooltip must show distinct localized text for `CHAR_NAME_TOO_SHORT` and `CHAR_NAME_INVALID_CHARACTER`.
- [ ] Return `true` and no reason for status zero. With no supplied observation, acceptance is the simulator's default, not evidence of native validation or name availability.

## How it works

- [Original consumer and evidence limits](../wiki/investigations/consumer-selection-and-red-proof.md#broadcaster-world-map-emote-and-character-name-feedback)

## Implementation inventory

- `src/c_api/c_character_creation_naming.rs`: Retail Glue producer and native reason table.
- `src/lua_api/state/sim_state.rs`: Host supplies exact input strings and native numeric statuses.

## Tests asserting this spec

- `tests/blizzard_character_create_loads.rs`: `original_name_availability_shows_the_supplied_rejection_tooltip` uses the original XML widget and timer callback.

## Known gaps (current cycle)

- UNKNOWN: Native name grammar, locale rules, and acceptance arity on every native exit.

## Out of scope

- Server name availability, character submission, guild names, and Forever's different `IsFullNameValid` method.
