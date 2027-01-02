# Tools, worn items, form and reagents in a spell tooltip

## What it must do

- [ ] After the cast row and before the cooldown rows come, in this order: tools (`SPELL_TOTEMS`), worn item (`SPELL_EQUIPPED_ITEM`), form (`SPELL_REQUIRED_FORM`). A spell without the need has no row.
- [ ] Tools: the names in one row, separated by ", ", highlighted. A missing tool is red. A tool of the same category with more abilities also fits.
- [ ] Worn item: the name of the group in `ItemSubClassMask`, such as "Melee Weapon", else the names of the item types, separated by ", ". The row is red when the player wears no such item.
- [ ] A spell with an item as its target, such as an enchantment or an oil, has no row for a worn item.
- [ ] Form: the names of the needed forms, red outside of them. A spell that also works without a form has no row.
- [ ] Reagents (`SPELL_REAGENTS`) on Mists, Wrath, Era and Anniversary: one highlighted row with line wrap directly before the description. The names are separated by ", ", a number above 1 follows in brackets, and an entry that the player lacks is red. Retail, PTR and Forever have no such row.
- [ ] A button tooltip while CVar `UberTooltips` is 0 has none of these rows.

`tools/gen_spell_requirements.py` writes the tools, the worn items and the reagents of each client, and the items that a spell takes as its target ([cursor](spell-targeting-cursor.md)).

## Best-guess basis

- VERIFIED on Retail, PTR, Forever and Mists (clean room answer 592): the strings, and the order tools, worn item, form after the cast row.
- VERIFIED on Retail: the separator and the highlight of the tools. VERIFIED on Mists: the separator, the highlight, the red entries and the line wrap of the reagents.
- INFERRED: the red of a missing tool, worn item and form; the group names; the spells without a row; the place of the reagents before the description; the numbers in brackets; the line type 0; the place before the cooldown rows; all rules on Wrath, Era and Anniversary.

## Known gaps

- The client also has `SPELL_EQUIPPED_ITEM_NOSPACE` and `SPELL_REQUIRED_FORM_NOSPACE`. When it uses them is UNKNOWN; their text is the same.
- No reagent row was found on Retail, PTR and Forever, but the search was not complete.
- Only the spells of the spellbooks have a form row (`data/blizzard/shapeshift_forms/needed_forms.tsv`).

## Implementation

- `src/lua_api/globals/missing_surface/tooltip_info/spell_requirement_lines.rs`, `src/spell_requirements.rs`, `crates/sim-base/src/lua_api/state/shapeshift_forms.rs`, `tools/gen_spell_requirements.py`, `data/blizzard/spell_requirements/`.

## Tests

- `tests/tooltip_item_spell/spell_requirements.rs`, `tools/test_gen_spell_requirements.py`.
