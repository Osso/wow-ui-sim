# Rows of an aura tooltip

The tooltip of a buff or debuff, from each getter that selects an aura.

## What it must do

- [x] The rows are the name, the aura text and the time that is left, in this order. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 582, also for the next four points). INFERRED for Wrath, Era and Anniversary.
- [ ] The name has the default yellow color. The dispel type, for example `Magic`, stands on its right in the same color. All rows but the caster have the line type `None`.
- [ ] The aura text is white and wraps. An aura without a text has no such row.
- [ ] The time is one whole unit in `SPELL_TIME_REMAINING_DAYS`, `_HOURS`, `_MIN` or `_SEC`. The limits of the units are those of the remaining cooldown of a spell. It is rounded up; but Retail, PTR and Forever count full seconds in the last minute.
- [ ] With the console variable `tooltipShowAuraCasterNames` on, Retail, PTR and Forever show `AURA_CAST_BY` with the name of the caster after the aura text and before the time. The row has the line type 51, the default yellow color and the field `casterGUID`. VERIFIED (clean room answer 681, part 9). A caster that does not exist has no row.
- [x] An aura without an end has no time row. An aura past its end shows 0 seconds.
- [ ] The buffs that the simulator starts with have the dispel type of the client tables.

## Known gaps

- The row with the ID of the spell for developers. The caster row shows no realm and no class color. UNKNOWN: the further conditions of the client for the caster row (a target context, private auras).
- The client adds a description row also without a text. UNKNOWN: if an empty row is visible.
- A buff that `A_Admin.AddBuff` adds has no dispel type.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/aura_lines.rs`: the rows.
- `crates/sim-base/src/lua_api/game_data/seeded_auras.rs`: the dispel types of the first buffs.

## Tests

- `tests/tooltip_item_spell/aura_lines.rs`: order, units, no end, dispel type, caster.
- `tests/tooltip_item_spell.rs::test_set_unit_aura_colors_its_rows`: colors.
