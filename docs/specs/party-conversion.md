# Party conversion to raid

`C_PartyInfo.ConvertToRaid()` changes the represented active group type on Retail and Forever, which declare the member in `PartyInfoDocumentation.lua`. Mists has a cache consumer but no generated declaration and is compile-only for this lane; Wrath retains the legacy global.

## What it must do

- [ ] Publish `C_PartyInfo.ConvertToRaid()` on Retail and Forever. The documented signature has no arguments or returns. Do not add the C API member on Mists or Wrath in this lane.
- [ ] The leader of a party converts the stored group type to raid without changing its roster. `IsInRaid()` and `UnitInRaid()` must read that group type.
- [ ] Do nothing, without a message, when there is no group, when it is a raid already, or when the player is not the leader. Retail, PTR and Forever also need one more member and the level: 10 on Retail and PTR, 1 on Forever.
- [ ] Retail, PTR and Forever refuse a tainted call in combat lockdown with `ADDON_ACTION_BLOCKED`. The other clients have no such check.
- [ ] Mists, Era, Anniversary and Wrath have the global `ConvertToRaid()` in place of the namespace member. All clients share one function.
- [ ] Mists, Era and Anniversary have the global `ConvertToParty()`, which the stock `Classic/UnitPopupButtons_Shared.lua` calls. It shares the function of `C_PartyInfo.ConvertToParty()`. No stock file of Wrath names it.
- [ ] Return no Lua values. A conversion gives, in this order: the system chat line `ERR_PARTY_CONVERTED_TO_RAID`, `RAID_TARGET_UPDATE`, `GROUP_ROSTER_UPDATE`, `PLAYER_ROLES_ASSIGNED`. It gives no `PARTY_LEADER_CHANGED`, `GROUP_JOINED` or `RAID_ROSTER_UPDATE`.
- [ ] Wrath gives only its roster event; the other messages of 3.3.5 are UNKNOWN.

Evidence: clean-room answer 458, item 1 (Mists 70631, Retail 70688, Forever 70707), VERIFIED for the conditions, the chat line and the order. INFERRED: combat lockdown as the refusal state, the check of `ConfirmConvertToRaid` (from `HasRestrictions` in the documentation), the absent `GROUP_JOINED` and `RAID_ROSTER_UPDATE`, and PTR as Retail. ASSUMPTION: Era and Anniversary as Mists. The simulator is also the server, so the group changes at the call.

## How it works

- [Lua API and simulator state](../lua-api.md).
- [Group state](party-connection.md).

## Implementation inventory

- `src/lua_api/globals/group_verbs.rs` — the conversion, its event and the global.
- `src/c_api/c_party_info.rs` — registration of the namespace members.
- `src/lua_api/state/sim_state.rs` — explicit group-kind input; `None` retains the roster-size inference.
- `src/lua_api/globals/unit_api.rs` — shared raid-state query for `IsInRaid`, `UnitInRaid`, and related readers.

## Tests asserting this spec

- `tests/party_convert_to_raid.rs` — selected Retail and Forever `Blizzard_UnitPopup` consumers, exact source path, return count and observable group-reader changes.
- `tests/named_script_functions.rs` — all clients: order of the messages, leader, level, the refusal in combat, and the group queries of a converted party of five.

## Known gaps (current cycle)

- [ ] Retail and Forever send `CONVERT_TO_RAID_CONFIRMATION` in place of the request when a player flag is set, and do nothing when one more group flag is set. The meaning of both flags is UNKNOWN; neither is modeled.
- [ ] `ConvertToParty` (global and namespace member) does not check that the player is the leader, and sends no chat line and no event. The native rules are UNKNOWN.

## Out of scope

`C_PartyInfo.ConvertToRaid` on Mists, Era, Anniversary and Wrath; PartySync confirmation.
