# Shared character services

The popup, purchase and class trial functions of `C_SharedCharacterServices`. See also the [promotional upgrade](free-promotional-character-upgrade.md) and the [upgrade distributions](shared-upgrade-distributions.md). All clients except Wrath have the same rules: VERIFIED on Mists, Forever and Retail (clean room answer 345, part 5); INFERRED on PTR, Era and Anniversary, which have the same names.

## What it must do

- [ ] `GetLastSeenCharacterUpgradePopup` and `GetLastSeenExpansionTrialPopup` give one number from the CVars `seenCharacterUpgradePopup` and `seenExpansionTrialPopup` (default 6).
- [ ] `SetCharacterUpgradePopupSeen(expansionID)` and `SetExpansionTrialPopupSeen(expansionID)` write the CVar without a range check, give zero values and send no event of their own. An argument that is not a number is a usage error.
- [ ] `IsPurchaseIDPendingUpgrade` does not read its argument. Without a new shop purchase it gives zero values. The simulator has no shop purchase, so that is the only result.
- [ ] `QueryClassTrialBoostResult` gives zero values. The simulator has no server, so no `CLASS_TRIAL_CHARACTER_CREATE_RESULT` follows.

## Implementation inventory

- `src/c_api/c_shared_character_services.rs`

## Tests asserting this spec

- `tests/glue_character_select.rs`: `seen_upgrade_popups_are_cvars_of_every_client`, `shop_and_trial_queries_have_no_result_without_a_purchase`, `original_glue_popup_dismissal_records_seen_expansion`
- `tests/glue_login_classic_characters.rs`: `classic_upgrade_popup_records_the_expansion_when_it_closes`
