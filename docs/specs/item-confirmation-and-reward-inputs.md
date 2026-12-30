# Item confirmation and reward inputs

VERIFIED declarations: Forever `ItemDocumentation.lua`:11,15,176,1089,1156,1171,1445,1688,1692,1696; Retail:11,15,154,1067,1119,1134,1408,1651,1655,1659. Both profiles declare the same argument and return shapes for these ten APIs.

- INFERRED: `A_Admin.SetPendingItemConfirmation(kind, target, spellID)` supplies one outstanding request. The kind names are the five C_Item function names; the target is an occupied ItemLocation, or a remote item GUID for ReplaceTradeEnchant. Enchant requests require a nonzero spell ID. The matching zero-argument confirmation consumes the pending request once; it submits only if the owned item still exists, without inferring a server result. A mismatched confirmation does not consume it. Mists, Era and Anniversary have the functions except `ReplaceTradeskillEnchant`; Wrath has the globals `BindEnchant`, `ReplaceEnchant` and `ReplaceTradeEnchant`. Tests: `tests/classic_confirm_bind_on_use.rs`.
- INFERRED: `A_Admin.SetLimitedCurrencyItemInfo(itemID, name, icon, quantity, maxQuantity, totalEarned)` supplies a balance snapshot. An unknown item returns no values. `GetLimitedCurrencyItemInfo` returns the five declared fields for the selected item.
- INFERRED: `A_Admin.SetItemRewardClassification(itemID, anima, artifactPower)` supplies reward classifications. In the absence of observations the existing item classifier data determines results. The WorldMap consumer combines the flags with other reward categories.
- VERIFIED (source): Forever shares the existing owned-item spell-condition and item conversion models; `SetSpellItemConditionMatch` and `SetItemInteractionScenario` supply the two independent eligibility inputs.

UNKNOWN: native action-confirmation effects, cancellation lifecycle, remote trade validity, limited-currency source and refresh semantics, and Forever catalog classifications. These are scenario inputs, not assertions about live native results.
