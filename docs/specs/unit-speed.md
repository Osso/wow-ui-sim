# Player unit speed

`GetUnitSpeed(unit)` supplies modeled player speed on every client, including the cached Forever Camelot character panel and retail ExwindCore. Source: `crates/sim-combat/src/lua_api/globals/real/unit_speed.rs`. Native Forever probes are unavailable; see [[forever-character-panel]] for the triggering cached-binary investigation.

## What it must do

### Availability and identity

- [ ] Every client has `GetUnitSpeed(unit)`; patch 3.0.2 added it.
- [ ] Resolve `player`, `self`, and aliases resolving to the player GUID from the existing unit snapshots.
- [ ] Do not give a different target, pet, party member, or unknown token the player’s speed.

### Returned values

- [ ] Return four numeric values: current, run, flight, and swim. Wrath (3.3.5a) returns the current speed only: patch 4.2 added the others (warcraft.wiki.gg).
- [ ] Use configured player capabilities. VERIFIED (R88h229, Retail 70688): the constructor clears walk mode and sets walk `2.5`, run `7`, flight `7`, and swim about `4.72222` yards/s. Native Forever constructor defaults remain UNKNOWN.
- [ ] Return current speed `0` at rest. Otherwise, in Retail, prefer flight, then swimming, then ground mode. Ground walk uses `min(walk, run)` (VERIFIED for ordinary finite inputs, R88h229). Forever keeps the existing swimming-before-flight projection.
- [ ] Return `0, 0, 0, 0` for resolved nonplayer and unknown tokens. This is inferred simulator policy, not documented native behavior.
- [ ] Missing or non-string arguments retain existing string-conversion failure behavior.

## How it works

- → [[forever-character-panel]] — cached-binary failure and remaining panel boundary.

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/real/unit_speed.rs` — the global and player-speed selection.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — retail/Forever player speed capabilities and inferred defaults.

## Tests asserting this spec

- `tests/binding_bodies.rs`: `the_walk_key_changes_the_speed_of_the_player` — every client.
- `tests/wowforever_unit_interactions.rs` — unit identity, values, precedence and invalid tokens; not yet verified in this cycle.
- `tests/wowforever_character_panel.rs` — open/close character-panel consumer regression; not yet verified in this cycle.
- `tests/retail_unit_queries.rs` — retail movement, configured speeds, aliases, and nonplayer query behavior; GREEN pending.

## Known gaps (current cycle)

- [ ] Run focused retail and Forever unit-speed regression tests; no GREEN result is recorded for this retail change yet.
- [ ] Native Forever speed semantics, nonplayer values, and default capabilities remain unknown.

## Out of scope

- Persistence, Era/Mists compatibility changes, and complete character-panel replay are not established by this player-speed slice.
