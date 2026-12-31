# Rows of an aura tooltip

The tooltip of a buff or debuff, from each getter that selects an aura.

## What it must do

- [ ] The rows are the name, the aura text and the time that is left, in this order. INFERRED from public tooltips of Retail, Mists and Era.
- [ ] The name has the default yellow color. The dispel type, for example `Magic`, stands on its right. INFERRED.
- [ ] The aura text is white and wraps. An aura without a text has no such row.
- [ ] The time is one whole unit, rounded up, in `SPELL_TIME_REMAINING_DAYS`, `_HOURS`, `_MIN` or `_SEC`. The limits of the units are those of the remaining cooldown of a spell. INFERRED.
- [ ] An aura without an end, or past its end, has no time row.
- [ ] The buffs that the simulator starts with have the dispel type of the client tables.

## Known gaps

- UNKNOWN: the line type of the time row. The simulator uses `SpellName`.
- A buff that `A_Admin.AddBuff` adds has no dispel type.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/aura_lines.rs`: the rows.
- `src/lua_api/game_data/seeded_auras.rs`: the dispel types of the first buffs.

## Tests

- `tests/tooltip_item_spell/aura_lines.rs`: order, units, no end, dispel type.
- `tests/tooltip_item_spell.rs::test_set_unit_aura_colors_its_rows`: colors.
