# Party conversion to raid

`C_PartyInfo.ConvertToRaid()` changes the represented active group type on Retail and Forever, which declare the member in `PartyInfoDocumentation.lua`. Mists has a cache consumer but no generated declaration and is compile-only for this lane; Wrath retains the legacy global.

## What it must do

- [ ] Publish `C_PartyInfo.ConvertToRaid()` on Retail and Forever. The documented signature has no arguments or returns. Do not add the C API member on Mists or Wrath in this lane.
- [ ] On an active group, convert the stored group type to raid without changing its roster. `IsInRaid()` and `UnitInRaid()` must read that group type.
- [ ] Mists, Era, Anniversary and Wrath have the global `ConvertToRaid()` in place of the namespace member. All clients share one function.
- [ ] Return no Lua values. Retail, PTR and Forever emit no modeled event. The clients with the global send `GROUP_ROSTER_UPDATE` once when a party becomes a raid (INFERRED); a second call and a call without a group send nothing.
- **INFERRED (simulator mapping; native state/event behavior UNKNOWN, R88bk pending):** the ordinary conversion updates the active group immediately. PartySync confirmation and event emission remain UNKNOWN and are not modeled.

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
- `tests/named_script_functions.rs` — the global: group change, one event, no change without a group.

## Known gaps (current cycle)

- [ ] Native PartySync confirmation flow and event emission remain UNKNOWN pending R88bk evidence.

## Out of scope

`C_PartyInfo.ConvertToRaid` on Mists, Era, Anniversary and Wrath; PartySync confirmation. Do not add events without native evidence.
