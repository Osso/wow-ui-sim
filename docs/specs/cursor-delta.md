# Cursor displacement

Retail and Forever declare `GetCursorDelta()` with two nonnil numeric returns (Retail `InputDocumentation.lua:10`; Forever `InputDocumentation.lua:20`). Native displacement units and lifetime are unknown (R88h117).

## What it must do

- [ ] A new pointer sample accumulates displacement from the previous sample, with positive X rightward and positive Y upward (INFERRED simulator coordinate convention).
- [ ] The first sample or loss of pointer position establishes a new baseline with zero displacement.
- [ ] `GetCursorDelta()` returns the accumulated displacement and clears it (INFERRED consumption policy); a second query without motion returns zero.
- [ ] Original `InputUtil.GetCursorDelta(parent)` scales displacement by the parent's effective scale.

## How it works

- `SimState::set_mouse_position` accumulates movement from GUI and host samples.
- `src/lua_api/globals/real/mouse_probes.rs` exposes the pending movement to Lua.

## Tests asserting this spec

- `tests/api_gaps_40_consumers.rs::original_input_util_scales_consumed_cursor_movement` exercises the original shared input utility with two displacements and a scaled frame.

## Out of scope

- Native raw mouse input, OS pointer warping, and native timing parity.
