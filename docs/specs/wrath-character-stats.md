# Wrath character pane stats

The 12340 character pane shows two columns of six stat rows (`FrameXML/PaperDollFrame.lua`).

## What it must do

- [ ] `playerStatLeftDropdown` and `playerStatRightDropdown` default to an empty string. VERIFIED in vendor source: only an empty value makes `PaperDollFrame.lua:163-173` select the base stats and the melee, ranged or spell column for the class.
- [ ] All 12 rows have a label and a value for each default column.
- [ ] `GetUnitHealthRegenRateFromSpirit(unit)` returns health per second. INFERRED formula: `min(Spirit, 50) * OCTRegenHP + max(Spirit - 50, 0) * RegenHPPerSpt`, with both coefficients per class and level. The result is always 0, because the simulator does not have the coefficients.
- [ ] `GetArmorPenetration()` returns the percentage from the armor penetration rating, and `GetSpellPenetration()` returns the supplied amount. Both are 0 without an input.

- [ ] `UnitAttackBothHands` and `UnitDefense` follow [weapon and defense skills](weapon-defense-skills.md).

## Known gaps

- [ ] `CharacterStats.spirit` is 0 until the host supplies it: the other stats of the simulator are fixed numbers for every class and level, so there is no base value to use. `UnitStat("player", 5)` and the spell texts read it.
- [ ] The simulator has no coefficient tables for the regeneration from Spirit.

## Tests asserting this spec

- `tests/wrath_character_stats.rs`
- `tests/unit_attack_both_hands.rs`
- `src/cvars.rs`: `wrath_vendor_cvars_have_defaults`
