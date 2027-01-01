# Spell-identifier autocast

Retail `SpellDocumentation.lua:198,949,1012` and Forever `:239,1023,1086` declare get, set, and toggle. `Blizzard_ChatFrameBase/Mainline/SlashCommandsOverrides.lua:7–24` calls them from the selected pet secure-slash commands; its TOC includes `[Family]\SlashCommandsOverrides.lua`.

## What it must do

- [ ] INFERRED: identify a pet action by spell identifier and report the existing pet action autocast flags; known player spellbook items use the existing spellbook flag model.
- [ ] Enable, disable, and toggle only autocast-eligible spells; notify pet-bar listeners on change.
- [ ] Unknown identifiers return no flags and do not change state.

## Implementation inventory

- `crates/sim-combat/src/c_api/c_spell/autocast.rs`: spell identifier queries and mutations.
- `src/c_api/c_spell_book.rs`: shared player spellbook autocast operations.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: original secure pet commands with eligible Bite and ineligible Growl.

## Out of scope

- Exact native secret-argument behavior, server-side spell enable policy.
