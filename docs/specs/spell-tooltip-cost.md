# Costs and range in a spell tooltip

`C_TooltipInfo.GetHyperlink` and `GetSpellByID` share resource-cost eligibility.
WM98 native control-flow evidence covers Forever 1.60.1.70707, Retail 12.1.5.70688
and PTR 12.1.7.70668. It rejects an unconditional hyperlink-cost exclusion.
[The historical audit](../wiki/investigations/patch-6-2-0-api-audit.md) explains
why the older frame-method note is not a modern data-getter oracle.

## What it must do

- [x] Use one cost producer for all profiles and both spell-data getters.
  `isLink` and `dontOverride` do not exclude cost text.
- [x] Exclude cost text when mode is 1, content suppression is set, or
  SpellMisc attribute group 9 mask 32768 is set. Other modes and masks alone
  must not suppress the existing eligible cost fixture.
- [x] Read supplied context first, otherwise normal mode 0 with content
  suppression clear. Normal getter defaults are source-backed by WM98.
- [ ] Without a context the attribute comes from the client table (`data/blizzard/spell_ranges/`). A spell
  without a record has clear bits.
- [ ] Without a host text the costs come from `data/blizzard/spell_power/`. An empty host text hides them.

Clean room answers 321 and 325. VERIFIED on Retail, Mists and Forever unless a rule names a client. INFERRED:
PTR does as Retail, Era and Anniversary as Forever, Wrath as Mists.

### Costs

- [ ] All shown costs are one left text with a line feed between them, in the order of the table:
  `1 Blood`, `1 Frost`, `1 Unholy`. The color is always the highlight color.
- [ ] A cost with a required aura shows only while the player has the aura. The hidden passive spell of
  the active specialization is such an aura: Flash of Light has the cost of 137028 for Protection.
  An amount of 0 or less without a part per second has no text. A spell that the player does not know
  shows its costs also.
- [ ] The global string is the cost string of the `PowerType` row of the client, not a name from the
  token: type 5 is `RUNES` but `RUNE_COST`. A part per second adds `_PER_TIME`, or
  `_PER_TIME_NO_BASE` with only that part without a base cost. The `_LARGE` strings are not used. A string that the
  client does not have gives no text (INFERRED).
- [ ] A cost with a `PowerDisplay` row uses `POWER_DISPLAY_COST` with the amount and the name of that row.
  With a part per second it is always `POWER_DISPLAY_COST_PER_TIME`, also for a base amount of 0:
  `0 Steam Pressure, plus 20 per sec`. No client uses `POWER_DISPLAY_COST_PER_TIME_NO_BASE`.
- [ ] A cost of an alternate power is the amount, a space and the cost text of its `UnitPowerBar` row:
  `8 Willpower` (122395). Without such a row there is no text.
- [ ] Retail, PTR and Forever: both percentages of an alternate power use `MaxPower` of the bar that the
  player has now, not the maximum of the `PowerType` row (VERIFIED, clean room answer 329, C). Without a
  bar the amount is 0 and there is no line. The bar of the cost row gives only the text; the client does not
  compare the two bars. The host supplies the bar ([catalog](unit-alternate-power-catalog.md)). Retail and
  PTR have four of these spells (texts INFERRED, with a bar of 100): 207099 `33 Holy Wrath`, 228032 and
  228300 `100 ` with an empty name, and 218813 without a line, because its row names no bar. The
  simulator has no bar for the types 23, 24 and 25, so their percentages are 0.
- [ ] Mists: below the last cast-time level the whole price has the factor of the
  [cast time](spell-cast-times.md), and is rounded to the nearest whole number again (VERIFIED, clean room
  answer 323, E1).
- [ ] An optional part gives a spread: `1 to 5 Combo Points`. The row on screen has the
  [plural word](plural-words.md) of the last number.
- [ ] A part of the maximum health gives `HEALTH_COST_PCT`. Retail, PTR and Forever: the whole cost with a
  flat part, divided by the maximum health, times 100, in 32-bit floats. The number has one decimal, or
  none if the value is exactly whole. 15 percent is not exactly whole: `15.0% of Maximum Health`
  (1454). Mists: the rounded number of the table, `15%`. INFERRED: no cost line while the maximum health
  is 0.
- [ ] Amounts have digit groups and no abbreviation: `1,250 Mana`. Wrath has plain digits (INFERRED).
- [ ] Forever: Warriors and Mages do not see combo points. The client tests 8388608 in their
  `ChrClasses.Flags`; the name of the flag is UNKNOWN.
- [ ] `Uses 100% mana` is a row of its own for a spell that uses all power (`SpellMisc` attribute group 1,
  0x2) and has a mana cost row. Without any cost row only Mists shows it. INFERRED: Wrath does as Mists.
  The row is after the cooldown rows (VERIFIED on Mists).

### Range

- [ ] The texts are `40 yd range`, `8-25 yd range`, `Melee Range` and, from 50,000 yards,
  `Unlimited range`. A maximum of 0 has no text.
- [ ] Different ranges for an enemy and a friend give two texts: `Enemy: 20 yd range`, then
  `Friendly: 40 yd range`.
- [ ] The last range is the right text of the costs. The first of two ranges is the right text of a
  row above it with an empty left side. Without a cost each range is a left text. The ranges that a
  host supplies have the same places.
- [ ] Retail, PTR and Forever: the entry of the costs and the range is always in `lines` of the data, after the
  name, with `""` for each text that is absent: also for a passive spell and for a button without details. Its
  type is 0, both colors are the highlight color and it does not wrap (VERIFIED on Retail and Forever, INFERRED
  on PTR, clean room answer 400). The other clients have only entries with a text.
- [ ] An entry without a text has no row: `NumLines()` does not count it
  ([row rule](tooltip-layout-timing.md)). VERIFIED (answer 400).
- [ ] A spell for the next swing and a spell with bit 30 of attribute group 3 have no range text. `$r` of a text has
  their number.
- [ ] Retail, PTR and Forever: the range modifiers of the talents, the passive spells and the buffs of the player change
  the largest range, first the yards, then the percentages; the row rounds the result and `$r` cuts it. A melee range
  with a modifier is a number of yards (VERIFIED, clean room answers 321, F and 501, 2). INFERRED: the smallest
  range and `Unlimited range` do not change.
- [ ] `C_Spell.GetSpellInfo` has the smallest and the largest range as `minRange` and `maxRange`. The modifiers change only
  `maxRange`, without a round result (VERIFIED on Retail and Forever, clean room answer 720; INFERRED on PTR). INFERRED:
  it is the range for an enemy, and for a spell without one the range for a friend.

### Buttons

- [ ] The data of a stance button while `UberTooltips` is 0 has the name (type 13, with the subtext on the right) and
  the empty entry of the costs and the range: VERIFIED on Retail (answer 401, f), INFERRED on PTR and Forever.
- [ ] While CVar `UberTooltips` is 0, an action button, its macro spell, a stance button and a
  possession button show no cost, no range and no `Uses 100% mana`. They also show no cast row (answer 314) and no
  description (VERIFIED for a stance button, INFERRED for the others).
- [ ] A pet action, the spell book, a trainer, a talent, a link and a query by ID always show both.

## How it works

- [Historical tooltip audit and WM98 correction](../wiki/investigations/patch-6-2-0-api-audit.md)
- [Lua API environment](../lua-api.md)

## Implementation inventory

- `src/c_api/spell_tooltip_cost.rs`: shared mode/content/attribute gates and the text of each cost.
- `src/lua_api/globals/missing_surface/tooltip_info/spell_cost_range.rs`: the range texts and the rows,
  also for the Wrath spellbook.
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`: shared DTO producer; which rows a
  button shows.
- `crates/sim-combat/src/c_api/spell_affordability.rs`: the costs that apply and their amounts.
- `src/spell_power.rs`: `SpellPower` and `PowerType` of each client (`tools/gen_spell_recovery.py`).
- `src/spell_ranges.rs`: the ranges, the attribute rules (`tools/gen_spell_ranges.py`) and the
  modifiers of the player (`tools/gen_range_modifiers.py`).
- `crates/sim-base/src/spell_description_resolver/amount_text.rs`: the digit groups.
- `src/lua_api/state{,/sim_state}.rs`: supplied per-spell cost context.

## Tests asserting this spec

- `src/c_api/spell_tooltip_cost_tests.rs`: both public getters, positive and
  negative gate controls for a host text and a table cost, the empty host text, the
  Forever classes without combo points, the costs with their own name, and the percentage of the health.
- `tests/tooltip_spell_r81.rs`: the entry without texts, and that it has no row.
- `crates/sim-combat/src/spell_description_resolver/talent_tests.rs`: the range modifiers of a talent.
- `tests/spell_cost_range_rows.rs`: the costs, the ranges, the CVar and `GetSpellPowerCost`.
- `tests/tooltip_spell_cooldown_lines.rs`: the rows before and after the cast row.
- `tools/test_gen_spell_ranges.py`, `tools/test_gen_spell_recovery.py`: the tables.
- `tests/wrath_spellbook_catalog.rs`: the row in the Wrath spellbook.
- `src/loader/tests/wow_api_tooltip.rs`: item/spell link payload, cost, cast text.
- `tests/patch_6_2_0_behavior.rs`: short/full links, cost retention, direct-query
  restoration and frame spell identity through the shared simulator producer.

Only the ticked points have a proof, from runtime `d4fde71d1`, before the costs and ranges came from the
client tables. The points without a tick have no run yet.

## Known gaps (current cycle)

- [ ] PTR native evidence is build 70668, not pinned simulator UI 70493.
- [ ] The amounts are those of `C_Spell.GetSpellPowerCost`; their gaps are in
  [spell-recovery](spell-recovery.md#known-gaps).
- [ ] The simulator has no modifiers of costs, no reach of the units and no range factor of a ranged weapon.
  The other clients have no range modifiers.
- [ ] UNKNOWN: the number in the bar text `%d Chi` of Mists (97818). The client supplies only the amount, so
  its text starts with `40 `. The simulator shows `40 Chi`.
- [ ] No Forever spell of the table has a cost with a part of the maximum health (1454 has none there), so
  only the unit test uses that rule on Forever.
- [ ] `Uses 100% mana` has no texts of the other powers. No spell of the tables needs them.
- [ ] The current power display of the player does not change the name of a cost.
- [ ] Mists has a rule for a friendly minimum range that has no model.
- [ ] A mount on an action button shows its rows also while `UberTooltips` is 0.
- [ ] `C_TooltipInfo` keeps the plural code: `1 |4Rune:Runes;` and `1 to 5 Combo |4Point:Points;`.
- [ ] WM98 is native local control-flow evidence, not observed client Lua output.

## Out of scope

Cast text rules, override selection, special effect-215 rewards and historical 6.2.0 frame-method conformance remain
separate contracts. The current frame presentation delegates to the shared DTO;
these tests do not claim independently observed native frame behavior.
