# Covenant renown rewards

`C_CovenantSanctumUI.GetRenownRewardsForLevel(covenantID, renownLevel)` returns supplied covenant reward rows. INFERRED behavior based on `CovenantSanctumDocumentation.lua:89–104,201–220`. See the [Covenant Renown model](../wiki/systems/covenant-renown-rewards.md).

## What it must do

- [ ] Retail without a supplied reward catalog returns an empty table, not an invented reward.
- [ ] Supplied reward lists are independent for each covenant and level pair and support all documented fields.
- [ ] The selected Retail and Forever toast consumers display the supplied reward description and icon availability.
- [ ] Preserve the existing non-Retail simulator reward scenario, not a native-parity claim.

## How it works

- [Covenant Renown model](../wiki/systems/covenant-renown-rewards.md)
- [Host input](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/c_api/scenario_observations/covenant_renown.rs` — Retail and Forever reward catalog.

## Tests asserting this spec

- `tests/api_gaps_33_covenant.rs::covenant_reward_toast_uses_supplied_level_rows`
- `tests/blizzard_covenant_toasts_loads.rs::retail_renown_tooltip_does_not_invent_the_path_of_ascension_reward`
- `tests/c_campaign_covenant_defaults_probes.rs::covenant_sanctum_starts_without_progress`

## Known gaps (current cycle)

- [ ] Native reward catalog and player-condition filtering remain unsupplied.

## Out of scope

- The independent `C_MajorFactions.GetRenownRewardsForLevel` model.
