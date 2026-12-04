# Target selection and hostile history

VERIFIED: Retail and Forever `TargetScriptDocumentation.lua` declare `TargetLastEnemy` (85/96), `TargetNearestEnemy` (107/118) and `TargetNearestPartyMember` (147/158). Their selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` handlers call these globals.

## What it must do

- [ ] INFERRED: Advance through supplied enemies or present party members by GUID. The explicit reverse option reverses traversal. An empty pool leaves the target unchanged.
- [ ] INFERRED: Restore the previous hostile target after selecting a friendly target. Subsequent friendly selections do not replace hostile history.
- [ ] INFERRED: Publish the selected GUID through ordinary target queries and update the original target frame.

## How it works

- [Frame data flow](../frame-data-flow.md)

## Implementation inventory

- `src/lua_api/globals/targeting_verbs.rs`: Ordered candidates, history and target-change notification.

## Tests asserting this spec

- `tests/visible_ui_17_targeting.rs`: Original chat entry and target frame, Retail and Forever.

## Known gaps (current cycle)

- UNKNOWN: Native range/order, hostile storage lifetime and last-target Boolean policy.

## Out of scope

- Physical binding dispatch and spatial targeting.
