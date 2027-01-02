# Combat rating indices

`GetCombatRating`, `GetCombatRatingBonus` and `GetCombatRatingBonusForCombatRatingValue` take a `CR_*` index. Each client uses the constants of the `PaperDollFrame.lua` that it loads.

## Requirements

- [ ] Crit is 9-11 and haste is 18-20 (melee, ranged, spell) on each client. The simulator has one crit and one haste rating, so the three indices of each give the same value.
- [ ] Hit is 6-8. The model has no hit rating, so these give 0. Index 6 gave the haste rating before.
- [ ] Mastery is 26, speed 14, lifesteal 17 and avoidance 21 on Mists, Retail, PTR and Forever.
- [ ] Versatility is 29 (damage done) and 31 (damage taken) on Retail, PTR and Forever. It was 14 and 29 before.

## Constant sets (VERIFIED in the vendor files)

| Set | Clients | File |
|---|---|---|
| Wrath | Wrath | `FrameXML/PaperDollFrame.lua` |
| Cata | Mists | `Cata/PaperDollFrame.lua` |
| Mainline | Retail, PTR, Forever | `Mainline/PaperDollFrame.lua`, `Camelot/PaperDollFrame.lua` |

- **INFERRED:** Era and Anniversary use the TBC set, which has the Wrath numbers. They load `Vanilla/PaperDollFrame.lua` (`Blizzard_CharacterFrame.toc`, game type `vanilla`), which has no `CR_*` constant and does not call these functions.
- **INFERRED** (player guides): the percentage of index 31 is half of the one of 29. The rating is the same.

## Code and tests

- `src/lua_api/globals/real/combat_stats.rs`: one table for each set, `RATINGS` selects it.
- `tests/combat_rating_indices.rs` (vendor constants), `tests/character_stats.rs`, `tests/tertiary_stat_inputs.rs`, `tests/wrath_character_pane.rs`.
