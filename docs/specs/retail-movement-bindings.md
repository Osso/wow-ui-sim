# Retail movement bindings

Retail dispatches the original `Blizzard_FrameXML/Bindings_Standard.xml` bodies. See [consumer selection and evidence](../wiki/investigations/consumer-selection-and-red-proof.md#retail-quest-glyph-area-query-and-movement-bindings).

## What it must do

- [ ] `StartAutoRun`, `StopAutoRun`, and `ToggleAutoRun` respectively set, clear and invert the same autorun state. VERIFIED native input requests (R88h224); downstream movement priority is INFERRED.
- [ ] Move-and-steer press and release update the held steering input independently of autorun (INFERRED).
- [x] VERIFIED (R88h228): Sit/stand press submits descent input, then requests a stance toggle unless the flight bits are set. Swimming alone does not suppress the stance request. Release clears descent input and does not toggle stance. INFERRED: flight or swimming can turn that input into translation.
- [ ] Effective movement combines the supplied manual input, autorun, steering and descent and emits movement events on transitions (INFERRED).
- [ ] `MouselookStart`/`MouselookStop` and `TurnOrActionStart`/`TurnOrActionStop` each hold their own mouse-look mode; `IsMouselooking` is true while one is held. INFERRED: only a real change sends `PLAYER_STARTED_TURNING` or `PLAYER_STOPPED_TURNING`. No unit is under the cursor, so a short press acts on no unit.
- [ ] `ToggleRun` changes the ground mode even at rest. Walk uses the lesser of walk and run; the mode does not override flight or swimming. See [current speed](unit-speed.md). VERIFIED constructor and ordinary speed selection in R88h229 (Retail 70688); applying the latch immediately is simulator policy.

## How it works

- [Original consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md#retail-quest-glyph-area-query-and-movement-bindings).

## Implementation inventory

- `src/loader/addon.rs` — load the selected Retail binding bodies.
- `crates/sim-quests/src/lua_api/globals/movement_verbs.rs` — input operations and movement transitions.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — independent movement observations.

## Tests asserting this spec

- `tests/api_gaps_80_consumers.rs` — seven original key-binding cases with independent state inputs.
- `tests/movement_verbs.rs` — movement and mouse-look transitions.
- `tests/api_gaps_81_bindings.rs` — original walk/run binding, including toggling at rest.

## Known gaps (current cycle)

- [ ] Native input precedence, event ordering and flight/swim/vehicle eligibility remain UNKNOWN.

## Out of scope

- A 3D movement, collision or camera engine.
