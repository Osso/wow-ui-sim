# Arena opponent queries

`GetNumArenaOpponents`, `GetNumArenaOpponentSpecs` and `GetArenaOpponentSpec` read the host-supplied arena opponents.

## What it must do

- [ ] Every client profile publishes the three queries. Outside an arena they return `0`.
- [ ] VERIFIED (cached vendor UI): Wrath `FrameXML/UIParent.lua:1927` calls `GetNumArenaOpponents` without a nil check each time it positions the managed frames; Mists, Era and Anniversary `Blizzard_ArenaUI.lua` calls all three without a nil check.
- [ ] `GetNumArenaOpponents` counts all supplied opponents; `GetNumArenaOpponentSpecs` counts those with a known spec; `GetArenaOpponentSpec(index)` returns the spec ID of `arena<index>`, or `0`.
- [ ] `UnitExists`, `UnitGUID` and `UnitClass` resolve a supplied `arenaN` unit on every profile.

## Implementation inventory

- `src/lua_api/globals/unit_misc.rs` — the queries.
- `src/lua_api/state/sim_state.rs` — `arena_opponents` host input.

## Tests asserting this spec

- `tests/arena_opponent_queries.rs` — empty and supplied opponents on Wrath, Mists, Era and Anniversary.
- `tests/wrath_startup_boolean_consumers.rs` — original Wrath startup and frame positioning.
- `tests/arena_host_inputs.rs` — Retail arena frames.

## Known gaps (current cycle)

- [ ] UNKNOWN: whether native Wrath registers the two spec queries. Its UI does not call them.
- [ ] `GetArenaOpponentSpec` returns no gender; Mists, Era and Anniversary `Blizzard_ArenaUI.lua:576` reads a second value.
- [ ] `A_Admin.SetArenaOpponent` exists on Retail, PTR and Forever only.
