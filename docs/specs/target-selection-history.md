# Target selection and hostile history

VERIFIED: Retail and Forever `TargetScriptDocumentation.lua` declare `TargetLastEnemy` (85/96), `TargetNearestEnemy` (107/118) and `TargetNearestPartyMember` (147/158). Their selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` handlers call these globals.

## What it must do

- [ ] INFERRED: Advance by GUID through supplied enemy order or connected party members in a stable simulator order, not party-slot rotation. The explicit reverse option reverses traversal. An empty pool leaves the target unchanged.
- [ ] INFERRED: Restore the previous hostile target after selecting a friendly target. Subsequent friendly selections do not replace hostile history.
- [ ] INFERRED: Publish the selected GUID through ordinary target queries and update the original target frame.

## How it works

- [Frame data flow](../frame-data-flow.md)

## Implementation inventory

- `src/lua_api/globals/targeting_verbs.rs`: Ordered candidates, history and target-change notification.

## Tests asserting this spec

- `tests/visible_ui_17_targeting.rs`: Original chat entry and target frame, Retail and Forever.

## Known gaps (current cycle)

- VERIFIED (R88h169): Native last-enemy resolves a saved identity before targeting; neither declaration lists a Boolean argument. The model retains a GUID and restores it only if it still resolves in modeled state.
- UNKNOWN: Native range and candidate ordering, hostile storage lifetime, and the meaning of the unchanged slash argument.

## Out of scope

- Physical binding dispatch and spatial targeting.
