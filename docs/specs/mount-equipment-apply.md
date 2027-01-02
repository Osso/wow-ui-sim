# Retail mount-equipment apply

The original Mount Journal previews an owned mount-equipment item until it gets the apply result. The simulator models a request and a separate host reply.

## What it must do

- [ ] Verify that a live bag item resolves to the pinned mount-equipment catalog. The 70783 `MountEquipment.Item` rows are VERIFIED by `MountEquipment.provenance.json`. Native code checks class and subclass (R88h135); using the item records as the local catalog is INFERRED.
- [ ] Accept a valid request only while the slot is unlocked and no other request is pending. Reject duplicate item and invalid location requests; do not consume the item when returning `true`.
- [ ] `A_Admin.CompleteMountEquipment(success)` resolves the pending request. An accepted success consumes one item from the same owned stack, sets the applied ID, and dispatches `MOUNT_EQUIPMENT_APPLY_RESULT(true)`; failure preserves inventory and dispatches `MOUNT_EQUIPMENT_APPLY_RESULT(false)`. This sequencing is INFERRED; the event shape and the original pending/refresh logic are VERIFIED (R88h135).

- [x] INFERRED (R88h247): Dropping a held catalog item on the original slot stages the same bag stack. The slot holds its lock until cancellation or reply. A failed reply or cancelled replacement unlocks without consumption; a successful reply consumes one unit. The exact native lock and notification order is UNKNOWN.

## How it works

- [Collections availability](collections-availability.md)

## Implementation inventory

- `src/c_api/scenario_observations/mount_equipment.rs` — bag-backed request, applied ID, and host completion.
- `data/blizzard/db2/retail-12.1.5.70783/MountEquipment.csv` — item membership.

## Tests asserting this spec

- `tests/startup_collection_regressions.rs` — the original journal stages two bag items; a failed reply preserves the first stack and a successful reply consumes one from the second.

- `tests/ui_fix_70.rs`: original drop, lock, failure, success and cancel with two catalog items.

## Out of scope

- Cast scheduling and native server response timing are UNKNOWN. The host supplies the final result.
- Applied spell effects, suppression, and non-Retail behavior.
