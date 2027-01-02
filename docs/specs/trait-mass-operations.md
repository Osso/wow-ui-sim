# Trait metadata and mass rank operations

INFERRED: `A_Admin.SetTraitOperations(json)` supplies trait-service observations and explicit node paths for otherwise unknown native mass operations. Rank changes use the existing working loadout and its currency totals.

## What it must do

- [x] `CanEditConfig`, `IsReadyForCommit` and `GetTraitSystemWidgetSetID` project distinct supplied configuration and readiness observations.
- [x] Without a supplied readiness a config is ready. INFERRED: a commit of the simulator ends inside its call, so none is in progress.
- [ ] Absent observations deny editing and return no widget ID.
- [x] `GetIncreasedTraitData` returns matching item contributions, and `GenerateInspectImportString` returns the supplied string for the requested unit token.
- [ ] Preserve supplied order for multiple contributions; absent inspect input returns an empty string.
- [x] `TryPurchaseToNode` buys all ranks of each node on the configured path with the [rank limits](talents-panel.md#rank-limits-clean-room-answer-464).
- [ ] It returns false for a missing path or an invalid tree, and when the first path node ends without purchased ranks. It can return true when a later node gets no rank.
- [ ] `RefundAllRanks` follows the [refund rules](talents-panel.md) and needs no supplied path.
- [x] `TryRefundToNode` removes the working purchases of the supplied refund path; `CascadeRepurchaseRanks` restores recorded refunded ranks.
- [ ] Cascade repurchase restores selections only when still unpurchased.
- [x] Retail `ResetTree` removes purchased ranks from the supplied configuration's tree. Forever retains its legacy reset implementation.
- [ ] Reset must not change other trees or commit the working loadout.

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

UNKNOWN: native path search, authorization, history expiration, and import-string serialization. The supplied paths and metadata are explicit scenario inputs, not a claim about native conditions. `ClearCascadeRepurchaseHistory` remains a gap; Retail `TalentButtonUtil.IsCascadeRepurchaseHistoryEnabled` currently returns false.
