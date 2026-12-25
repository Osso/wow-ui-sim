# Wrath character pane stats

The 12340 character pane shows two columns of six stat rows (`FrameXML/PaperDollFrame.lua`).

## What it must do

- [ ] `playerStatLeftDropdown` and `playerStatRightDropdown` default to an empty string. VERIFIED in vendor source: only an empty value makes `PaperDollFrame.lua:163-173` select the base stats and the melee, ranged or spell column for the class.
- [ ] All 12 rows have a label and a value for each default column.
- [ ] `GetUnitHealthRegenRateFromSpirit(unit)` returns health per second. INFERRED formula: `min(Spirit, 50) * OCTRegenHP + max(Spirit - 50, 0) * RegenHPPerSpt`, with both coefficients per class and level. Wrath models no Spirit, so the result is 0.
- [ ] `GetArmorPenetration()` returns the percentage from the armor penetration rating, and `GetSpellPenetration()` returns the supplied amount. Both are 0 without an input.

- [ ] `UnitAttackBothHands(unit)` returns main base, main modifier, off base and off modifier on Wrath, Mists, Era and Anniversary; the other clients do not have it. VERIFIED: the shape. INFERRED: the player values are the skill line of the equipped weapon, and Unarmed for a hand without a weapon. Without a skill line, and for other units, the base is 5 points per level and the modifier is 0.
- [ ] `UnitDefense(unit)` returns the skill and a modifier on these clients. The unit "pet" uses the level of the pet.

## Known gaps

- [ ] The simulator has no Spirit input and no coefficient tables on Wrath. A Spirit input needs both tables.

## Tests asserting this spec

- `tests/wrath_character_stats.rs`
- `tests/unit_attack_both_hands.rs`
- `src/cvars.rs`: `wrath_vendor_cvars_have_defaults`
