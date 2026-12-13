# C_Reincarnation

Modeled in Rust (`src/c_api/reincarnation.rs`) for Retail, PTR and Forever.
State lives in `SimState::reincarnation` as an active flag plus the last
started character's GUID, name, class name and level.

## What it must do

- [x] `StartReincarnation(guid, name, className, level)` stores the four
  fields and marks the session active. A second start while active keeps
  the first character (INFERRED).
- [x] `GetReincarnatingCharacter()` publishes exactly four values in
  `(guid, name, className, level)` order; when inactive it publishes four
  nils (INFERRED shape).
- [x] `IsReincarnating()` publishes the active flag as one boolean.
- [x] `StopReincarnation()` clears active state and publishes whether it
  cleared (INFERRED return).

## Evidence

- VERIFIED (R88ef, Retail 70688 / Forever 70707): native registrations;
  `StartReincarnation` requires the four inputs in order with usage text
  `Usage: C_Reincarnation.StartReincarnation(guid, name, className, level)`;
  the admitted callback copies the fields into client state.
- VERIFIED (Forever glue consumers): `Camelot/Blizzard_CharacterCreate.lua`
  unpacks `(guid, charName)` guarded by `IsReincarnating()`;
  `Shared/HardcoreFrames.lua` unpacks `(guid, name, className, level)`;
  `GameDialogDefs.lua` calls `StartReincarnation(guid, characterName,
  className, level)`. Retail registers the same members (R88ef) but the
  pinned Retail UI has no glue consumer.

## Known gaps

- UNKNOWN: inactive getter values, second-start policy, Stop return and
  lifecycle events. Game-rule-10 gating of `IsReincarnating` is admitted
  in decomp fragments but its connection to the public result is
  unresolved; the simulator publishes the active byte directly.

## Tests asserting this spec

- `tests/keep_models_86.rs`: distinct-field round-trip, second-start
  stability, stop/clear, Rust-producer checks.
- `tests/reincarnation.rs`, `tests/c_reincarnation_probes.rs`: inactive
  defaults and lifecycle probes.
