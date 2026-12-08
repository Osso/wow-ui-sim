# Forever ping action and world observations

The Forever 70707 declarations in `PingManagerSecureDocumentation.lua:65–112,131–162` define secure player-action and world-hit sends. The simulator receives action and intersection observations instead of deriving unsupported native world geometry.

## What it must do

- [ ] **INFERRED:** `A_Admin.SetPingActionObservation(kind, id, subject)` supplies one action read, separately keyed by `itemID`, `spellID` or `spellCategoryID`, with the action subject from `PingConstantsDocumentation.lua:56–64`. Existing ping eligibility applies before a supplied send; absent positive IDs fail without recording a submission.
- [ ] **INFERRED:** `A_Admin.SetPingWorldHit(x, y, guid)` supplies a unit hit for the exact bottom-left cursor coordinate; nil removes it. `SetHitTestPingTarget` stores a matching pending unit and returns the declared success enum, or returns failure on a miss. A forced-point query is unsupported and fails.
- [ ] **INFERRED:** `SetHitTestTargetAndSendPing` samples the current cursor, selects a supplied hit and invokes the existing pending unit send. A miss returns a generic failure. The original manager displays the appropriate error or ping spot.
- [ ] Keep the API members in the secure namespace and preserve the existing tainted-caller refusal.

## How it works

- [Original Forever consumer routes](../wiki/investigations/consumer-selection-and-red-proof.md#forever-ping-action-and-world-observations)

## Implementation inventory

- `src/c_api/c_ping_secure/forever_actions.rs` — host action selectors and local sends.
- `src/c_api/c_ping_secure/forever_world.rs` — supplied intersection, pending selection and immediate send.
- `src/c_api/c_ping_secure/sends.rs` — shared pending-unit and result model.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — original manager's three action sends, world targeting and contextual send.

## Known gaps (current cycle)

- [ ] UNKNOWN: native action classification/cooldown acquisition, actual world geometry, point sends, nonself suitability and exact default eligibility.

## Out of scope

Real network transport or 3D world geometry.
