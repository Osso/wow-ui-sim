# LFG role check and suspension presentation

The Retail Role Check popup and Queue Status panel read supplied role and queue observations.

## What it must do

- [ ] INFERRED: `GetLFGInviteRoleRestrictions(roleID)` returns the ordered reason codes supplied for that role in the active check, or an empty table. `A_Admin.SetLfgInviteRoleRestrictions(roleID, reasonsJSON)` writes the list.
- [ ] INFERRED: `GetLFGRoleUpdateBattlegroundInfo()` returns the supplied name for an active battleground role check, or nil. `A_Admin.SetLFGRoleCheck` accepts the name as its optional ninth argument.
- [ ] VERIFIED (Retail 70688, R88h197): `GetLFGSuspendedPlayers(category)` returns one array of resolved nonlocal names for an existing queue, even if empty; it returns no values when no queue exists. INFERRED simulator behavior: `A_Admin.SetLfgSuspendedPlayers(category, namesJSON)` supplies the resolved names. A nonempty list moves the queue to joined but not currently queueing; an empty list clears the suspension. Leaving the queue clears the observation.
- [ ] VERIFIED selection: `Blizzard_GroupFinder_Mainline.toc:14–15` selects `Mainline/LFDFrame.lua:762–783` and its hover binding. `Blizzard_QueueStatusFrame_Mainline.toc:7–8` selects `Mainline/QueueStatusFrame.lua:965–975,1079–1082` and its entry template. The pinned generated docs do not declare the legacy names.

## How it works

- [Queue access](group-finder-queue-availability.md)

## Implementation inventory

- `src/lua_api/globals/real/lfg_role_check.rs`: read supplied role and queue state.
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes/queue.rs`: suspended server-info flags and queue cleanup.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original disabled-role tooltip and queue text cases.

## Known gaps (current cycle)

- [ ] UNKNOWN: native reason selection and live suspension policy.

## Out of scope

- Matching and party readiness transitions not supplied by the host.
