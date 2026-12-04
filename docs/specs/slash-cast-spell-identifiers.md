# Slash cast spell identifiers

VERIFIED: `SpellDocumentation.lua:22` (Retail) and `:46` (Forever) declare `C_Spell.DoesSpellExist` with `SpellIdentifier`. The selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` tests the spell first at Retail `:367` and Forever `:368`.

## What it must do

- [ ] INFERRED: Submit a catalog spell by name through `/cast`; an absent spell does not take the spell branch.
- [ ] VERIFIED (R88h174, Forever): Numeric text and numeric IDs use the same existence lookup; `CastSpellByName` does not reparse the original bare numeric text as an ID. The existence query does not require the player to have learned the spell.

## How it works

- [Spellbook catalog projections](spellbook-catalog-projections.md)

## Implementation inventory

- `src/c_api/c_spell.rs` resolves and verifies catalog identities.
- `src/lua_api/globals/combat_verbs.rs` executes the resolved spell.

## Tests asserting this spec

- `tests/visible_ui_slash.rs::original_cast_submits_two_named_spells`

## Known gaps (current cycle)

- [ ] UNKNOWN: Exact same-build override precedence and secret argument rules for this command.

## Out of scope

Choosing a different target or changing spell execution rules.
