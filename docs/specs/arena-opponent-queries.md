# Arena opponent queries

`GetNumArenaOpponents`, `GetNumArenaOpponentSpecs` and `GetArenaOpponentSpec` read the host-supplied arena opponents.

## What it must do

- [ ] Every client profile publishes the three queries. Outside an arena the two counts are `0`.
- [ ] VERIFIED (cached vendor UI): Wrath `FrameXML/UIParent.lua:1927` calls `GetNumArenaOpponents` without a nil check each time it positions the managed frames; Mists, Era and Anniversary `Blizzard_ArenaUI.lua` calls all three without a nil check.
- [ ] `GetNumArenaOpponents` counts all supplied opponents; `GetNumArenaOpponentSpecs` counts those with a known spec; `GetArenaOpponentSpec(index)` returns the spec ID and gender of `arena<index>`, or nothing for an unknown spec. VERIFIED for the Retail 70961 documentation (answer 667); INFERRED for the other clients. `UnitSex` gives the same gender.
- [ ] `UnitExists`, `UnitGUID` and `UnitClass` resolve a supplied `arenaN` unit on every profile.
- [ ] Every client except Wrath publishes `C_PvP.GetArenaCrowdControlInfo`, `GetArenaCrowdControlDuration` and `RequestCrowdControlSpell`. VERIFIED: the generated `PvpInfoDocumentation.lua` of these clients declares them; Wrath has no declaration and no caller.
- [ ] VERIFIED (generated documentation): on Mists, Era and Anniversary, `GetArenaCrowdControlInfo` returns `spellID, itemID, startTime, duration` and `ARENA_CROWD_CONTROL_SPELL_UPDATE` carries `unitTarget, spellID, itemID`. Retail, PTR and Forever have no `itemID` in either.
- [ ] A unit without a supplied spell returns zero values and `RequestCrowdControlSpell` fires no event for it.
- [ ] `A_Admin.SetArenaCrowdControl(unit, spellID[, startTime, duration[, itemID]])` supplies the state. A client without `itemID` rejects a nonzero item.

## Implementation inventory

- `src/lua_api/globals/unit_misc.rs` — the queries.
- `src/c_api/c_pvp_crowd_control.rs` — the crowd-control functions and the host inputs.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — `arena_opponents` and `arena_crowd_control*` state.

## Tests asserting this spec

- `tests/arena_opponent_queries.rs` — empty and supplied opponents on Wrath, Mists, Era and Anniversary.
- `tests/wrath_startup_boolean_consumers.rs` — original Wrath startup and frame positioning.
- `tests/arena_host_inputs.rs` — Retail arena frames.
- `tests/arena_crowd_control_spell.rs` — crowd-control values and event payload, with and without `itemID`.

## Known gaps (current cycle)

- [ ] UNKNOWN: whether native Wrath registers the two spec queries. Its UI does not call them.
- [ ] `A_Admin.SetArenaOpponent` does not exist on Wrath.
