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

- Physical key handling and spatial targeting.

## Retail hostile-player binding

- [ ] `TargetNearestEnemyPlayer` advances in the supplied enemy pool, restricted to hostile player identities. The original next binding uses the default direction and the previous binding uses reverse. `tests/api_gaps_81_bindings.rs` exercises three player identities and a creature control.
- **VERIFIED (R88h229, Retail 70688):** The native reverse byte is separate from selector 66; the ordinary enemy selector is 64. The pinned 70783 declaration is `TargetScriptDocumentation.lua:117–124`.
- **UNKNOWN:** Native ordering, life-state and visibility filtering, and how range affects the traversal. The simulator uses supplied order and does not infer these filters for Retail.

## Friendly target history and player selection

- VERIFIED (Retail TargetScriptDocumentation.lua:89,137; Forever :100,148): both operations are published. Retail SlashCommands.lua:522,562 submits them via the original chat route.
- INFERRED: track the most recent distinct friendly target GUID independently of hostile history; `/targetlastfriend` resolves it against modeled friendly candidates. `/targetfriendplayer` cycles connected friendly player party candidates using the requested direction.
- UNKNOWN: native ordering, range, and history lifetime. No distance ordering or new eligible world units are assumed.

## Default targeting commands

- VERIFIED: Selected Retail and Forever `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:566–593` call `FocusUnit()` and `AssistUnit()` on empty command input; `:907–910` forwards the empty `/follow` message to `FollowUnit`. `Blizzard_FrameXML/Mainline/ZoneText.lua:135–153` displays the name from `AUTOFOLLOW_BEGIN`.
- INFERRED: Bare `/focus` sets focus to the current target, leaving the existing focus unchanged if no target is selected.
- INFERRED: Bare `/assist` and `/assist target` use the same supplied unit-target GUID relationship. Select the corresponding modeled unit if present; do not fabricate a target for a missing relationship.
- INFERRED: Bare `/follow` uses the current target through the existing name/token and follow-status model.
- UNKNOWN: Native empty/nil/default equivalence, assist with no target, and follow range or server eligibility. No movement simulation is specified here.
- Behavioral proof: `tests/visible_ui_defects.rs`, original chat Enter callback on Retail and Forever.
