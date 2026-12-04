# Slash cast spell identifiers

VERIFIED: `SpellDocumentation.lua:22` (Retail) and `:46` (Forever) declare `C_Spell.DoesSpellExist` with `SpellIdentifier`. The selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` tests the spell first at Retail `:367` and Forever `:368`.

## What it must do

- [ ] INFERRED: Submit a catalog spell by name or numeric text through `/cast`; an absent spell does not take the spell branch. The existence query does not require the player to have learned the spell.

## How it works

- [Spellbook catalog projections](spellbook-catalog-projections.md)

## Implementation inventory

- `src/c_api/c_spell.rs` resolves and verifies catalog identities.
- `src/lua_api/globals/combat_verbs.rs` executes the resolved spell.

## Tests asserting this spec

- `tests/visible_ui_slash.rs::original_cast_submits_spell_name_and_numeric_text`

## Known gaps (current cycle)

- [ ] UNKNOWN: Exact same-build override precedence and secret argument rules for this command.

## Out of scope

Choosing a different target or changing spell execution rules.
