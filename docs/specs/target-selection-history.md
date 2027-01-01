# Target selection and hostile history

VERIFIED: Retail and Forever `TargetScriptDocumentation.lua` declare `TargetLastEnemy` (85/96), `TargetNearestEnemy` (107/118) and `TargetNearestPartyMember` (147/158). Their selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` handlers call these globals.

## What it must do

- [ ] INFERRED: Advance by GUID through supplied enemy order or connected party members in a stable simulator order, not party-slot rotation. The explicit reverse option reverses traversal. An empty pool leaves the target unchanged.
- [ ] INFERRED: Restore the previous hostile target after selecting a friendly target. Subsequent friendly selections do not replace hostile history.
- [ ] INFERRED: Publish the selected GUID through ordinary target queries and update the original target frame.
- [x] `IsTargetLoose()` is `true` when a soft target became the target. VERIFIED (answer 656, Q9): a target that the player selects, and no target, are not loose. Input `A_Admin.SetTargetLoose(boolean)` for the present target; the choice of soft targets is not modeled.
- [ ] Wrath registers the same nearest and last target functions. VERIFIED consumers: `FrameXML/ChatFrame.lua:1170-1228`.

## How it works

- [Frame data flow](../frame-data-flow.md)

## Implementation inventory

- `crates/sim-input/src/nearest.rs`: Retail spatial ranking, eligibility and list reuse.
- `src/lua_api/globals/targeting_verbs.rs`: Ordered candidates, history and target-change notification.

## Tests asserting this spec

- `tests/visible_ui_17_targeting.rs`: Original chat entry and target frame, Retail and Forever.

## Known gaps (current cycle)

- VERIFIED (R88h169): Native last-enemy resolves a saved identity before targeting; neither declaration lists a Boolean argument. The model retains a GUID and restores it only if it still resolves in modeled state.
- UNKNOWN: Hostile history storage lifetime and the meaning of the unchanged slash argument. See the separate spatial contract for the measured Retail nearest-target path.

- The slash commands give the text after the command, also when it is empty. The model reads a text as the reverse option.

## Out of scope

- Physical key handling and native world enumeration.

## Retail hostile-player binding

- INFERRED: With order-only enemy input, `TargetNearestEnemyPlayer` advances through the supplied hostile-player order. The original next binding uses the default direction; previous passes reverse.

## Retail spatial nearest targeting

- [x] VERIFIED (70688, R88h229): Give priority to angles below 30° or above 330° relative to the reference facing. Admit a squared 3D distance up to 2601 for that group and 100 otherwise. Sort first by group and then by ascending squared distance. In a fresh list of two or three tied entries, input A,B becomes B,A and A,B,C becomes B,C,A.
- [x] VERIFIED (70688): The resolved hostile candidate must pass the attack check and must not be dead, a ghost or feigning death. Friendly candidates need positive raw, non-predicted health and must pass the assist check. The player selectors restrict the corresponding categories to players. The fresh builder omits a creature-type row with flag bit 0 set.
- [x] VERIFIED (70688): Reuse a nonempty list of the same category strictly before 3,000 ms. Reverse wraps from first to last on reuse. A fresh search with no matching comparison identity tries its first ranked entry in either direction. Scan forward if a row no longer resolves or qualifies.
- INFERRED: The host supplies world coordinates, ordered resolved candidates, raw health, released-spirit and feign-death state, creature-type flags and attack/assist results. The model uses the current simulated target as comparison identity and prepares a fresh list at the end of forward traversal. No world observation means the pre-existing order-only scenario, not coordinates inferred from map-pin positions.
- UNKNOWN: Native enumeration, exact scan bounds, large-list tie order, other invalidation triggers, saved-ID paths after clearing a target, and executable parity in 70783. The model does not infer line of sight from resolution.
- VERIFIED (selected Retail 70783 consumer): `Blizzard_FrameXML/Bindings_Standard.xml:990–1025` calls the four selection functions declared in `TargetScriptDocumentation.lua:107–144`. `tests/api_gaps_81_bindings.rs` exercises the stock bindings.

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

## Target priority highlight

- VERIFIED: Retail `TargetScriptDocumentation.lua:167–179` and Forever `:178–190` declare `TargetPriorityHighlightStart(useStartDelay=false)` and `TargetPriorityHighlightEnd()`, both with no returns. Retail `Bindings_Standard.xml:990–998` selects an enemy, then requests highlight start on key down; it ends the request on key up.
- VERIFIED (R88h260, retained Retail 70688): Start records flags, a deadline and the saved target GUID; End clears the flags. Start is not a second target selection. INFERRED: store the active request, requested delay and selection GUID, clear only the active flag on End while preserving the saved GUID and deadline, leave deadline absent until observed. Native 70783 deadline value, visuals, events and taint policy are UNKNOWN (R88h260).

- VERIFIED (R88h260, 70688/70707): no-delay Start arms immediately; a requested nonpositive configured delay clears flags without overwriting previous deadline/ID. Repeat-window equality clears the saved ID. The fallback values 300/1000 are not observed 70783 settings. Exact timing and supplied settings are outside the current local request model.
