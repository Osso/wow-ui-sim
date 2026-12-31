# Single functions of PTR

Functions of the PTR 12.1.7 API documentation that the other clients do not have, and that need no model of their own. The game mode functions are in [talebound.md](talebound.md). Points without a label are VERIFIED by clean-room answer 646.

## What it must do

- [ ] `C_ActionBar.GetSpellTypeRestrictionForAction(actionID)` gives, in WoW Hack, offensive for the slots 1 to 12 and 157 to 168, defensive for 61 to 72 and ultimate for 145 to 156. The stock layout `WoWHack/EditModePresetLayouts.lua` names the last two bars. A slot above the bars gives 0, slot 0 is an error. INFERRED: 0 in other game modes.
- [ ] `C_GameRules.SetAlreadyShownOnce(shown)` sets what `AlreadyShownOnce()` gives. The flag is only in memory. INFERRED: it lives until the client ends.
- [ ] `C_PartyInfo.CanPromoteToLeader()` is false only in a party, raid or scenario instance while the game rule `RestrictPartyLeaderChangeInInstances` is active. It does not test the group.
- [ ] `C_LFGInfo.LeaveInstanceBySpell()` sends its request only while the game rule `InstanceExitSpellEnabled` is active. INFERRED: the server then takes the player out of the instance, and `PLAYER_ENTERING_WORLD(false, false)` follows.
- [ ] `C_Spell.GetConfirmationPromptHideOnEscape(spellID)` reads the spell effects, not an open prompt: the first effect with the aura 394 or 469 decides, and it is false when its second extra value is not 0. A spell without such an effect gives true. `tools/gen_prompts_kept_on_escape.py` writes the spells with false.
- [ ] `C_Spell.PlaceTargetingSpellAtCursor()` (also on Forever) does nothing without a waiting spell. INFERRED: it gives the waiting cast the unit under the pointer, as a click in the world.
- [ ] `UnitHasMouseoverHighlight(unit)` (also on Forever) is true for the unit under the pointer (INFERRED: the client reads two flags of the model, and what sets the second flag is UNKNOWN).
- [ ] `TurnOrActionToggle()` inverts one state. INFERRED: the state of `TurnOrActionStart()` and `TurnOrActionStop()`; two guards of the client are UNKNOWN.
- [ ] `C_CatalogShop.OpenCatalogShopInteractionFromRewards()` opens an interaction that `ValidateOverrideShopInteraction` accepts. While `IsRewardsShopEnabled()` is false, it closes the interaction and gives an empty string.
- [ ] `C_CatalogShop.ConfirmVCProductPurchase(productIDs)` does nothing unless the known products have a price above 0 together. INFERRED: it then keeps the first product for `C_SecureTransfer.GetVCPurchaseProductID()` and sends `SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE`.
- [ ] `C_CatalogShop.IsFinishedLoadingVirtualCurrencies()` is true one time after each requested balance came, and false without a request. `RefreshVirtualCurrencyBalance(code)` requests one; the balances of `A_Admin.SetCatalogShopObservations` answer it on a later frame with `CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE`. INFERRED: a currency without a balance gets no answer.
- [ ] `C_CatalogShop.PurchaseProductWithSelectedProducts` is true for a known product; no purchase follows. `BypassAchievementRequirement` is always false. `C_CurrencyInfo.GetVcBalanceForTalebound` is 0 without a balance.

## What it does not do

- `GetSelectionGroupInfo` is empty for each product: the simulator has no selection groups.
- `ShouldDisplayUsesTemporaryCharactersWarningText` is false for each product: the three product types with the warning are UNKNOWN.
- [ ] `GetGameFamily()` is `"mainline"` and `GetGameType()` is `"standard"`: the names that `AllowLoadGameType` in a TOC file accepts ([warcraft.wiki.gg](https://warcraft.wiki.gg/wiki/API:GetGameFamily)). VERIFIED: both are registered on 70668 (answer 648). INFERRED: the lowercase text.
