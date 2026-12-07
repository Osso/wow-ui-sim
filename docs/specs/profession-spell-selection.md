# Profession spell selection

Retail `IsSelectedSpellBookItem(slot, "player")` supplies the original profession book's checked state for represented profession actions.

## What it must do

- **VERIFIED (pinned Retail UI):** `Blizzard_ProfessionsBook.toc:2–7` selects `Blizzard_ProfessionsBook.lua`. Lines 281–290 check the button only when the selected-item query returns true. The generated documentation does not declare the global; R88m.4 supplies the legacy call boundary.
- **VERIFIED (R88h204, Retail 70688):** the profession route requires a first effect of 47 and a matching skill-line ability. With no selection context it checks the base-profession input and then the secondary skill line. With a context it checks only the secondary skill line.
- **VERIFIED (Retail DB2 CSV snapshots):** first-effect rows for 2018 and 2656 have effect 47, with SkillLineAbility links to skill lines 164 and 186. Spell 2575 links to 186 but has effect 33. Source hashes and rows are recorded in the lane's `profession-db2.json` handoff.
- **INFERRED (simulator):** the existing active base profession is the first input; use supplied secondary skill-line and context values. The profession action for a different base skill line is not selected unless the secondary input matches it. Keep the existing R88m.4 parsing and missing-slot/variant behavior.

## How it works

- [R88m.4 evidence and remaining branches](../wiki/investigations/spellbook-r88m4-followups.md)

## Implementation inventory

- `src/lua_api/globals/real/profession_spell_selection.rs` — slot lookup and represented effect/skill-line comparisons.
- `src/lua_api/state_types/crafting.rs` — active base skill line and supplied secondary selection inputs.

## Tests asserting this spec

- `tests/professions_spellbook.rs` — the unchanged Retail profession button checks Blacksmithing for its active skill line, but not for Mining.
- `src/lua_api/globals/real/profession_spell_selection.rs` — the secondary branch, context switch, and effect exclusion.

## Out of scope

- **UNKNOWN:** native writers for the secondary skill line and context, and complete live session transition order.
- Name-variant caches, other spell-effect selection paths, and non-Retail APIs. The selected Forever Camelot profession button does not use this global.
