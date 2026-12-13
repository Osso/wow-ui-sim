# C_Reincarnation

Modeled in Rust (`src/c_api/reincarnation.rs`) on every profile.
State lives in `SimState::reincarnation` as an active flag plus the
started character's GUID, name, class name and level. At base
`7a83d78d65` the API existed on all seven client profiles: a Lua
workaround (`reincarnation_defaults.rs`, gated
`#[cfg(not(feature = "client-wowforever"))]`) outside Forever, and a
three-member Rust model on Forever. The Rust model now serves every
profile; the Lua workaround is retired. No profile loses the
namespace (keep-models-86b fixed a regression where Mists, Wrath,
Era and Anniversary lost it entirely, breaking the selected Mists
consumer `Classic/GlueParent.lua:125-135` and the optional
`c_namespace_diff_coverage` expectation).

## What it must do

- [x] `StartReincarnation(guid, name, className, level)` stores the
  four fields and marks the session active. A second start while
  active **replaces** the active character (INFERRED policy below).
  Start arity: **zero returns on Forever** (base Forever Rust);
  **one boolean on every other profile** (base Lua lifecycle: true
  when the start took effect from inactive, false when a start
  replaced an active character). No pinned consumer reads the
  result; the split preserves each profile's base arity.
- [x] `GetReincarnatingCharacter()` publishes exactly four values in
  `(guid, name, className, level)` order; when inactive it publishes
  four nils (INFERRED shape; consumers guard with `IsReincarnating()`
  or unpack lazily, so the inactive shape has no consumer).
- [x] `IsReincarnating()` publishes the active flag as one boolean.
- [x] `StopReincarnation()` clears active state and publishes
  whether it cleared (INFERRED return). Registered on every profile
  except Forever, matching base Forever Rust, which registered no
  Stop member; no Forever/PTR/Retail pinned consumer calls Stop,
  and the selected Mists consumer
  (`Vanilla/CharacterCreate.lua:250`) discards the result.

## Base disagreement and chosen policy (INFERRED)

The base Lua workaround and base Forever Rust disagreed:

| Behavior | Base Lua (non-Forever) | Base Forever Rust |
|---|---|---|
| Start input | table `{guid, name}` (or nil for a default character) | four scalars (guid, name, className, level) |
| Getter | one table or nil | four scalars or four nils |
| Second start | keeps first, returns false | replaces, returns nothing |
| Stop | boolean "cleared" | not registered |

**VERIFIED consumer evidence (pinned caches):** every selected
consumer uses the scalar shape — Start with four scalars
(Forever/PTR `GameDialogDefs.lua:3525`, Mists/Era/Anniversary
`Classic/GameDialogDefs.lua:1094` and
`Classic/CharacterSelect.lua:3788`) and the getter unpacking four
scalars (Forever `Shared/HardcoreFrames.lua:76`, Mists
`Classic/HardcoreFrames.lua:88`) or two scalars
(`CharacterCreate_Shared.lua:230-231`). No consumer passes a table
to Start or reads a table from the getter. The table shapes were
simulator inventions with no consumer.

**INFERRED policy:** adopt the scalar shape on every profile;
second start replaces (Forever consumers and the Forever lifecycle
test require replacement; first-start-wins has no selected
consumer); Forever keeps zero-return Start and no Stop member
(its base contract, no consumer reads either); other profiles keep
the base Lua boolean Start/Stop returns. The inactive getter's
four nils and the Stop boolean remain guessed (see Known gaps);
only the shape choices above are consumer-backed.

## Evidence

- VERIFIED (R88ef, Retail 70688 / Forever 70707): native
  registrations; `StartReincarnation` requires the four inputs in
  order with usage text
  `Usage: C_Reincarnation.StartReincarnation(guid, name, className, level)`;
  the admitted callback copies the fields into client state.
- VERIFIED (Forever/PTR glue consumers): `Camelot/Blizzard_CharacterCreate.lua`
  and `Mainline/Blizzard_CharacterCreate.lua` (selected by
  `[Family]`/`[Game]` TOC rules) unpack `(guid, charName)` guarded
  by `IsReincarnating()`; `Shared/HardcoreFrames.lua` unpacks
  `(guid, name, className, level)`; `GameDialogDefs.lua` calls
  Start with four scalars. Retail registers the same members
  (R88ef) but the pinned Retail UI has no glue consumer.
- VERIFIED (Mists/Era/Anniversary Classic consumers):
  `Classic/GlueParent.lua:125-135` branches on `IsReincarnating()`;
  `Classic/GameDialogDefs.lua:1094` and
  `Classic/CharacterSelect.lua:3788` call Start with four scalars;
  `Classic/HardcoreFrames.lua:88` unpacks four scalars;
  `Vanilla/CharacterCreate.lua:250` calls Stop and discards the
  result. Wrath has no pinned consumer but had the Lua provider at
  base and keeps registration.

## Known gaps

- UNKNOWN: inactive getter values (four nils is INFERRED), the Stop
  return value, and lifecycle events. Game-rule-10 gating of
  `IsReincarnating` is admitted in decomp fragments but its
  connection to the public result is unresolved; the simulator
  publishes the active byte directly. Precedence between the
  replacement policy and the boolean Start result on non-Forever
  profiles is INFERRED from the base Lua lifecycle (second start
  reports false yet replaces; see "chosen policy" above).

## Tests asserting this spec

- `tests/keep_models_86.rs`: distinct-field round-trip, replacement,
  stop/clear, Rust-producer checks (Retail/PTR/Forever).
- `tests/reincarnation.rs`, `tests/c_reincarnation_probes.rs`:
  restored base lifecycle probes on every profile, split
  Forever/non-Forever per the policy above.
- `tests/c_namespace_diff_coverage.rs` (optional): requires
  `C_Reincarnation.StartReincarnation` without a profile gate.
