# Single functions of PTR

Functions of the PTR 12.1.7 API documentation that the other clients do not have, and that need no model of their own. The game mode functions are in [talebound.md](talebound.md). Clean-room question 646 is open for the points marked INFERRED.

## What it must do

- [ ] `C_ActionBar.GetSpellTypeRestrictionForAction(actionID)` gives, in WoW Hack, offensive for the slots 1 to 12 and 157 to 168, defensive for 61 to 72 and ultimate for 145 to 156. The stock layout `WoWHack/EditModePresetLayouts.lua` names the last two bars. INFERRED: 0 for other slots and in other game modes.
- [ ] `C_GameRules.SetAlreadyShownOnce(shown)` sets what `AlreadyShownOnce()` gives. INFERRED: the value lives until the client ends.
- [ ] `GetGameFamily()` is `"mainline"` and `GetGameType()` is `"standard"`: the names that `AllowLoadGameType` in a TOC file accepts ([warcraft.wiki.gg](https://warcraft.wiki.gg/wiki/API:GetGameFamily)). VERIFIED: both are registered on 70668 (answer 648). INFERRED: the lowercase text.
- [ ] `C_PartyInfo.CanPromoteToLeader()` is true for the leader of a group. INFERRED: not in a group that the finder made.
- [ ] `C_LFGInfo.LeaveInstanceBySpell()` takes the player out of the instance while the game rule `InstanceExitSpellEnabled` is active. INFERRED: `PLAYER_ENTERING_WORLD(false, false)` follows, and without the rule nothing happens.
- [ ] `C_Spell.GetConfirmationPromptHideOnEscape(spellID)` is true while a prompt of the spell is open (INFERRED).
- [ ] `C_Spell.PlaceTargetingSpellAtCursor()` (also on Forever) gives the waiting cast the unit under the pointer (INFERRED: as a click in the world).
- [ ] `UnitHasMouseoverHighlight(unit)` (also on Forever) is true for the unit under the pointer (INFERRED).
- [ ] `TurnOrActionToggle()` starts and stops what `TurnOrActionStart()` and `TurnOrActionStop()` do (INFERRED).
- [ ] `C_CatalogShop.OpenCatalogShopInteractionFromRewards()` opens an interaction that `ValidateOverrideShopInteraction` accepts.
- [ ] `C_CatalogShop.ConfirmVCProductPurchase(productIDs)` keeps the first product for `C_SecureTransfer.GetVCPurchaseProductID()` and sends `SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE`. INFERRED: an empty list does nothing.
- [ ] The simulator has no shop service. INFERRED answers of a client that no shop answered: `BypassAchievementRequirement`, `IsFinishedLoadingVirtualCurrencies`, `PurchaseProductWithSelectedProducts` and `ShouldDisplayUsesTemporaryCharactersWarningText` give false, `GetSelectionGroupInfo` an empty list, `C_CurrencyInfo.GetVcBalanceForTalebound` 0.
