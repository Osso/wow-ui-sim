# Retail visible UI audit 84: Toy Box catalog, achievement missing-id, Wardrobe slot visibility

Simulator contracts INFERRED from original Retail consumers; native details UNKNOWN where noted pending decompilation reply (session 623b7b8c).

## What it must do

- [x] INFERRED: `C_ToyBox.GetToyInfo(itemID)` for a catalog toy absent from the seeded owned list publishes the catalog itemID/name/icon (6948 Hearthstone, 18705 Mature Black Dragon Sinew). A wholly unknown ID keeps the `(0, "", 0, false, false, 0)` miss. Consumer: `Blizzard_Collections/Mainline/Blizzard_ToyBox.lua:322` `ToySpellButton_UpdateButton`. Native catalog-miss shape UNKNOWN.
- [x] INFERRED: `C_AchievementInfo.IsValidAchievement(nil)` returns false and `IsGuildAchievement(nil)` returns false, so `AchievementFrame_SelectAchievement(nil)` (shown frame, Back with empty history) and `ShowAchievementFrameForAchievement(nil)` do not error. `GetSupercedingAchievements` stays strict for a missing/non-number argument (existing probe contract). Consumers: `Blizzard_AchievementUI.lua:2660`, `Blizzard_AchievementUI_Bootstrap.lua:22`. Native nil behavior UNKNOWN.
- [x] INFERRED: DressUpModel `IsSlotVisible(slotID)` answers true for an allowed slot on the default player, so Wardrobe appearance hover (`CollectionsUtil.lua:456` via `Blizzard_Wardrobe.lua:1288`) shows its tooltip instead of a nil-method error. Native slot visibility UNKNOWN.

## Tests asserting this spec

- `tests/retail_ui84_panels.rs` — original-consumer selectors above.

## Known gaps

UNKNOWN: native Toy Box catalog-miss fields, native nil-argument behavior for the validity/guild predicates, native DressUpModel slot visibility values.
