# Wrath character pane stats

The 12340 character pane shows two columns of six stat rows (`FrameXML/PaperDollFrame.lua`).

## What it must do

- [ ] `playerStatLeftDropdown` and `playerStatRightDropdown` default to an empty string. VERIFIED in vendor source: only an empty value makes `PaperDollFrame.lua:163-173` select the base stats and the melee, ranged or spell column for the class.
- [ ] All 12 rows have a label and a value for each default column.
- [ ] The Spirit row shows the health and the mana of [spirit-regeneration.md](spirit-regeneration.md).
- [ ] `GetArmorPenetration()` returns the percentage from the armor penetration rating, and `GetSpellPenetration()` returns the supplied amount. Both are 0 without an input.

- [ ] `UnitAttackBothHands` and `UnitDefense` follow [weapon and defense skills](weapon-defense-skills.md).

## Known gaps

- [ ] The Spirit of the player comes from [base-attributes.md](base-attributes.md). `UnitStat("player", 5)` and the spell texts read it.

## Tests asserting this spec

- `tests/wrath_character_stats.rs`
- `tests/unit_attack_both_hands.rs`
- `crates/sim-base/src/cvars.rs`: `wrath_vendor_cvars_have_defaults`
