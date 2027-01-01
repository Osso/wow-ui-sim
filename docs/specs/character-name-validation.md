# Character-name validation

The character create, paid service and in-game store screens check a name in the client, then ask the server whether it is free. Source: clean-room answer 278, static read of PTR 70668, Forever 70707 and Retail 70688. Nothing in this spec was compiled or run yet.

## What it must do

### `IsCharacterNameValid(name)`

- [ ] The Glue screens of Retail, PTR, Mists, Era and Anniversary publish it, and Forever on every screen. INFERRED for the Classic clients. It returns `true, nil`, or `false` and the name of a global string. VERIFIED (Retail, PTR, Forever); the `nil` is INFERRED.
- [ ] A string is required; a number converts to text. Otherwise it raises the usage error. VERIFIED; the error for a table, boolean or function is INFERRED.
- [ ] The first failure wins (VERIFIED):

| Order | Condition | Reason |
| --- | --- | --- |
| 1 | not UTF-8 | `CHAR_NAME_FAILURE` |
| 2 | empty | `CHAR_NAME_NO_NAME` |
| 3 | per character, left to right; the first one selects the script: letter of another script, or no letter | `CHAR_NAME_MIXED_LANGUAGES`, `CHAR_NAME_INVALID_CHARACTER` |
| | three equal letters in sequence, case ignored | `CHAR_NAME_THREE_CONSECUTIVE` |
| | Cyrillic: hard or soft sign first, or hard sign last | `CHAR_NAME_RUSSIAN_SILENT_CHARACTER_AT_BEGINNING_OR_END` |
| | Cyrillic: two signs together | `CHAR_NAME_RUSSIAN_CONSECUTIVE_SILENT_CHARACTERS` |
| | Han: a Bopomofo character | `CHAR_NAME_INVALID_CHARACTER` |
| 4 | fewer than 2 characters; Forever permits 1 for Hangul and Han | `CHAR_NAME_TOO_SHORT` |
| 5 | on a profanity list | `CHAR_NAME_PROFANE` |
| 6 | on a reserved list | `CHAR_NAME_RESERVED` |
| 7 | more than 12 characters; Hangul 8; Han 6 | `CHAR_NAME_TOO_LONG` |

- [ ] Spaces and apostrophes are invalid characters.

### `IsFullNameValid(name, surname)`

- [ ] PTR and Forever Glue screens publish it; Retail does not. Both arguments are required. VERIFIED.
- [ ] PTR checks the name only. VERIFIED.
- [ ] Forever checks the name, then the surname, then both joined without a separator, first letter upper case and the rest lower case. The joined name has no three-letter check and double length limits. VERIFIED.

### `IsGuildNameValid(name)`

- [ ] Retail, PTR and Forever Glue screens publish it. The paid guild name change of the store reads it. It returns `true, nil`, or `false` and the name of a global string; a value that is no text raises an error. VERIFIED (Retail, Forever).
- [ ] An empty name gives `CHAR_NAME_NO_NAME`, one letter `CHAR_NAME_TOO_SHORT`, more than 24 letters `CHAR_NAME_TOO_LONG`. The checks for one script and for three equal letters are the same as for a character name. VERIFIED.
- [ ] One space between words is permitted. A space first or last gives `CHAR_NAME_INVALID_SPACE`, two spaces together `CHAR_NAME_CONSECUTIVE_SPACES`. INFERRED from the reasons and from guild names with spaces.

### `RequestCheckNameAvailability`

- [ ] Retail takes `(name)`; PTR and Forever take `(name, surname)`. It returns nothing and does not run the checks above. VERIFIED; no return is INFERRED, as is the Retail usage text.
- [ ] `CHECK_CHARACTER_NAME_AVAILABILITY_RESULT` comes later with `(true, name, "CHAR_NAME_SUCCESS")` or `(false, name, "CHAR_CREATE_NAME_IN_USE")`. `name` is exactly as requested. VERIFIED.
- [ ] A newer request replaces an open one; only the newest gives an event. VERIFIED.
- [ ] Without a connection, or with game rule 14 (CharacterlessLogin) active, nothing is sent and no event comes. VERIFIED for the send; no event is INFERRED.
- [ ] A name is in use when a character of the simulator's roster has it, ignoring case. This stands for the server answer.

### Classic create request

- [ ] `CreateCharacter` rejects a name with the reason of `IsCharacterNameValid`, then `CHAR_CREATE_NAME_IN_USE`, then `CHAR_CREATE_ACCOUNT_LIMIT`. INFERRED.

## Inferred or unknown

- INFERRED: the letter ranges. Latin: A–Z, a–z, À–ÿ without × and ÷, Œ, œ, Ÿ. Cyrillic: А–я, Ё, ё. Hangul: U+AC00–U+D7A3. Han: U+3400–U+4DBF, U+4E00–U+9FFF; Bopomofo U+3105–U+312F and U+31A0–U+31BF.
- INFERRED: every script is permitted (realm mask 0). The mask of a real realm is UNKNOWN.
- INFERRED: the Classic clients use the same rules, with a minimum of 2.
- UNKNOWN: whether the server compares the surname when it decides that a name is in use.

## Known gaps

- The simulator has no `NamesProfanity`, `NamesReserved` or `NamesReservedLocale` table, so no name is profane or reserved unless the host supplies it (`SimState.character_create_name_validation`).
- Some names of the Classic random-name data fail these checks, for example `Alu-manor` and `Catr!ona` (4 of 1404 Era, 14 of 12971 Mists).

## Implementation inventory

- `crates/sim-housing/src/c_api/c_character_creation_naming.rs`: registration and the validity methods.
- `src/c_api/c_character_creation_naming/validator.rs`: the checks.
- `crates/sim-housing/src/c_api/c_character_creation_naming/availability.rs`: the request and its event.
- `src/c_api/c_character_creation/classic_glue/submit.rs`: the Classic create request.

## Tests asserting this spec

- `tests/character_name_validation.rs`
- `tests/blizzard_character_create_loads.rs`: the original Retail widget shows rejection and availability tooltips ([consumer](../wiki/investigations/consumer-selection-and-red-proof.md#broadcaster-world-map-emote-and-character-name-feedback)).
- `tests/glue_login_classic_characters.rs`: `classic_character_create_reports_why_it_rejects_a_name`

## Out of scope

- Character submission on Retail, PTR and Forever; guild names; the server's own name rules.
