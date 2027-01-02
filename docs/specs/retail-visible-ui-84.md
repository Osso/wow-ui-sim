# Retail visible UI audit 84: Toy Box catalog, achievement missing-id, Wardrobe slot visibility

Simulator contracts INFERRED from original Retail consumers; native details UNKNOWN where noted. The earlier decompilation session ID citation (623b7b8c) was wrong; the correct session is 623b7b8c-22b8-437c-8327-b9ed1c76b728. No reply was received in lane retail-ui84-toy, so native Toy Box miss semantics remain UNKNOWN.

## What it must do

- [x] INFERRED: `C_ToyBox.GetToyInfo(itemID)` answers only for the seeded toy list (`state_defaults::default_toys`). A seeded but uncollected real toy (211946 Hearthstone Game Table) publishes its identity. A non-toy item (6948 ordinary Hearthstone) and a wholly unknown ID keep the `(0, "", 0, false, false, 0)` miss. Consumer: `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:322` `ToySpellButton_UpdateButton`, reached only via `C_ToyBox.GetToyFromIndex` over the filtered list (line 303). Native catalog-miss shape UNKNOWN.
- [x] INFERRED: `C_AchievementInfo.IsValidAchievement(nil)` returns false and `IsGuildAchievement(nil)` returns false, so `AchievementFrame_SelectAchievement(nil)` (shown frame, Back with empty history) and `ShowAchievementFrameForAchievement(nil)` do not error. `GetSupercedingAchievements` stays strict for a missing/non-number argument (existing probe contract). Consumers: `Blizzard_AchievementUI.lua:2660`, `Blizzard_AchievementUI_Bootstrap.lua:22`. Native nil behavior UNKNOWN.
- [x] INFERRED: DressUpModel `IsSlotVisible(slotID)` answers true for an allowed slot on the default player, so Wardrobe appearance hover (`CollectionsUtil.lua:456` via `Blizzard_Wardrobe.lua:1288`) shows its tooltip instead of a nil-method error. Native slot visibility UNKNOWN.

## Tests asserting this spec

- `tests/retail_ui84_panels.rs` — original-consumer selectors above.

## Known gaps

UNKNOWN: native Toy Box catalog-miss fields, native nil-argument behavior for the validity/guild predicates, native DressUpModel slot visibility values.

Known gap (Toy Box catalog data missing): the repo has no generated Toy DB2 table, no `data/blizzard/db2/**/Toy.csv`, and no sim-data toy catalog. The only toy source is the 10-entry hardcoded seed in `state_defaults::default_toys`. Unowned real toys outside that seed therefore keep the empty miss instead of catalog identity. Do not restore the removed `get_item` fallback: it published identity for any item, turning non-toy items into toys.
