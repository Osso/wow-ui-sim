# Trait metadata and mass rank operations

INFERRED: `A_Admin.SetTraitOperations(json)` supplies trait-service observations and explicit node paths for otherwise unknown native mass operations. Rank changes use the existing working loadout and its currency totals.

## What it must do

- [ ] `CanEditConfig`, `IsReadyForCommit` and `GetTraitSystemWidgetSetID` project supplied configuration and readiness observations. Absent observations deny editing and return no widget ID.
- [ ] `GetIncreasedTraitData` returns matching item contributions in supplied order, and `GenerateInspectImportString` returns the supplied string for the requested unit token (empty when absent).
- [ ] `TryPurchaseToNode` increments one rank on each configured purchase-path node, rejecting missing paths, invalid trees and maxed entries without partial changes.
- [ ] `RefundAllRanks` and `TryRefundToNode` remove working purchases for one node or the supplied refund path; `CascadeRepurchaseRanks` restores recorded refunded ranks and selections only when still unpurchased.
- [ ] Retail `ResetTree` removes purchased ranks from the supplied configuration's tree, without changing other trees or committing the working loadout. Forever retains its legacy reset implementation.

## How it works

- [Talent system](../wiki/systems/talent-system.md)

## Implementation inventory

- `src/c_api/scenario_observations/trait_operations.rs`: typed supplied metadata, paths, rank snapshot and working-loadout mutations.
- `src/lua_api/talent_state.rs`: existing working purchases and currency totals.

## Tests asserting this spec

- `tests/blizzard_progression_lane.rs`: selected original SharedTalentUI, PlayerSpells and RemixArtifactUI consumers.
- `tests/class_talents_config.rs`: shared metadata queries.

## Declaration evidence

VERIFIED: pinned `SharedTraitsDocumentation.lua` lines (Retail / Forever): CanEditConfig 11/11; CascadeRepurchaseRanks 61/61; GenerateInspectImportString 137/137; GetIncreasedTraitData 281/312; GetTraitSystemWidgetSetID 458/521; IsReadyForCommit 549/612; RefundAllRanks 591/654; ResetTree 624/687; TryPurchaseToNode 725/788; TryRefundToNode 741/804.

## Out of scope

UNKNOWN: native path search, authorization, cost/partial-success policy, history expiration, and import-string serialization. The supplied paths and metadata are explicit scenario inputs, not a claim about native conditions. `ClearCascadeRepurchaseHistory` remains a gap; Retail `TalentButtonUtil.IsCascadeRepurchaseHistoryEnabled` currently returns false.
