# Combat rating indices

`GetCombatRating`, `GetCombatRatingBonus` and `GetCombatRatingBonusForCombatRatingValue` take a `CR_*` index. Each client uses the constants of the `PaperDollFrame.lua` that it loads.

## Requirements

- [ ] Crit is 9-11 and haste is 18-20 (melee, ranged, spell) on each client. The simulator has one crit and one haste rating, so the three indices of each give the same value.
- [ ] Hit is 6-8. The model has no hit rating, so these give 0. Index 6 gave the haste rating before.
- [ ] Mastery is 26, speed 14, lifesteal 17 and avoidance 21 on Mists, Retail, PTR and Forever.
- [ ] Versatility is 29 (damage done) and 31 (damage taken) on Retail, PTR and Forever. It was 14 and 29 before.

- [ ] The percentage of a rating is the rating divided by the rating for one percent at the level of the unit. On Retail, PTR and Forever that number is a row of the client table `CombatRatings` (`data/blizzard/combat_ratings.tsv`). **VERIFIED:** the table; Retail level 90 has crit 46, haste 44, mastery 46, versatility 54 (damage taken 108); Forever has crit 14 and the others 10 at each level.
- [ ] The player has one percentage for each rating. `GetHaste`, `UnitSpellHaste`, `GetCombatRatingBonus`, the global cooldown, the rune recovery, the tooltips and the character panel read it.
- [ ] `GetVersatilityBonus` has no rating part: the stock character window adds it to `GetCombatRatingBonus`. The model has no aura that changes a stat, so it is a supplied input with the start value 0.
- [ ] The crit chance is 5 % (INFERRED) plus the rating part. On Forever agility (melee, ranged) and intellect (spells) also count: 100 points for 1 %, a GUESS, the same value as in the stat tooltip.
- **GUESS:** Mists, Wrath, Era and Anniversary keep fixed numbers: crit 180, haste 170, mastery 130, versatility 205, others 180. An index without a rating in the model has 180 on each client.
- **UNVERIFIED, not modelled:** the smaller gain of a high rating (diminishing returns). The ratings of the gear are modelled from the item levels, not read from the items.

## Constant sets (VERIFIED in the vendor files)

| Set | Clients | File |
|---|---|---|
| Wrath | Wrath | `FrameXML/PaperDollFrame.lua` |
| Cata | Mists | `Cata/PaperDollFrame.lua` |
| Mainline | Retail, PTR, Forever | `Mainline/PaperDollFrame.lua`, `Camelot/PaperDollFrame.lua` |

- **INFERRED:** Era and Anniversary use the TBC set, which has the Wrath numbers. They load `Vanilla/PaperDollFrame.lua` (`Blizzard_CharacterFrame.toc`, game type `vanilla`), which has no `CR_*` constant and does not call these functions.
- **VERIFIED** (`CombatRatings`): the percentage of index 31 is half of the one of 29 on Retail and PTR, and the same on Forever. The rating is the same.

## Code and tests

- `crates/sim-base/src/combat_ratings.rs`: `Rating` and the percentage. `tools/gen_combat_ratings.py` writes the data.
- `crates/sim-combat/src/lua_api/globals/real/combat_stats.rs`: one table for each set, `RATINGS` selects it.
- `tests/combat_rating_indices.rs` (vendor constants), `tests/character_stats.rs`, `tests/tertiary_stat_inputs.rs`, `tests/wrath_character_pane.rs`.
