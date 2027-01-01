# Forever legacy-tree reset

VERIFIED: Camelot 70707 `SharedTraitsDocumentation.lua:687–700` declares `ResetTree(configID, treeID)` returning success; the selected `Blizzard_LegacySystem.toc:3,13–14` and `Blizzard_LegacyTree.lua:131–171` call it from the Reset button and project staged state into Apply/Undo.

## What it must do

- [ ] **INFERRED:** Reset only the selected legacy config/tree, clearing purchased ranks and selections and refunding their modeled shared currency, with node and currency refresh notifications after the mutation.
- [ ] **INFERRED:** Stage the refund against the pre-reset purchased snapshot; Undo restores that snapshot and Apply retains the working state. Other trees remain unchanged. Invalid tree/config pairs return false.

## Implementation inventory

- `crates/sim-combat/src/c_api/forever_talents/legacy_reset.rs` — scoped tree edit and lifecycle.
- `src/c_api/profession_spec_inputs/staging.rs` — dispatch the existing CommitConfig/RollbackConfig lifecycle.

## Tests asserting this spec

- `tests/forever_visible_ui_12.rs` — original Professions Reset for two distinct purchased nodes.

## Out of scope

Exact native staging/event order and legacy purchase availability (native question in the lane handoff).
