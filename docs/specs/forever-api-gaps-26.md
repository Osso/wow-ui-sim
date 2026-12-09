# Forever gamepad, item confirmation, refund, and score-link contracts

These contracts apply to the Forever 1.60.1.70707 game screen. `src/c_api/` implements the modeled namespaces. The stock Blizzard consumers are not changed.

## What it must do

- [x] **VERIFIED (R88h245):** Equip acceptance and cancellation resolve the pending operation index supplied by `EQUIP_BIND*`, not an item slot. The operation is consumed before any popup hide callback can cancel it again. **INFERRED:** Acceptance submits the selected item and retains its request lock; cancel releases that item's held cursor without submitting it.
- [x] **VERIFIED (R88h245):** Binding conversion resolves the separate staged item identity, without an item argument. **INFERRED:** Confirm submits the selected identity and retains its request lock. Cancel clears it without converting the item. Neither action asserts a server acknowledgment.
- [x] **INFERRED:** A grounded gamepad radial stance release toggles sitting without starting descent. Movement and flight restrictions are not established by the native evidence.
- [x] **VERIFIED (R88h245):** In gamepad mode the stored explicit auto-loot choice is used directly; the ordinary path uses `autoLootDefault` XOR the physical `AUTOLOOTTOGGLE` binding. **INFERRED:** An eligible world interaction applies the choice to the existing simulator loot claim model. The host must supply the loot. This does not determine which native items open loot on use.
- [x] **VERIFIED (R88h245):** The merchant confirmation supplies an owned item location, not a price. **INFERRED:** An open merchant settles a live, matching money-only purchase by removing the owned item and crediting its recorded price. A rejected operation leaves inventory and wallet unchanged.
- [x] **INFERRED:** The original action button offers a spell ping for a one-command spell macro only if its body contains an explicit `#showtooltip` directive. This check neither casts the spell nor evaluates macro conditionals.
- [x] **INFERRED:** A dungeon-score chat tooltip uses the supplied color from the greatest lower bound not greater than its score. An empty scenario does not assert an empty native table: Lua uses its own highlight color when no row is supplied.
- [x] **INFERRED:** The hostile targeting button's down action clears the active auto-repeat; its release does not. The checked and flashing states follow the current repeat, not the spell's static capability.

## How it works

- [Original consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md#forever-gamepad-item-confirmations-and-score-links)

## Implementation inventory

- `src/c_api/item_spell/item_equip/dialogs.rs`: accepts or dismisses the selected owned-item request.
- `src/c_api/container_purchase/refund.rs`: validates refund eligibility and settles the supported purchase.
- `src/c_api/c_loot.rs`: resolves the auto-loot choice and claims eligible supplied items.
- `src/c_api/action_macros.rs`, `src/c_api/c_dungeon_score_rarity.rs`, `src/c_api/c_spell/auto_repeat.rs`: spell ping, score colors, and ranged repeat.

## Tests asserting this spec

- `tests/forever_api_gaps_26.rs`: selected stock dialogs, action buttons, radial menu, chat tooltip, and merchant confirmation.

## Out of scope

- Mount equipment: **VERIFIED (R88h245)** the exact Forever base table has zero rows. The Retail item rows do not establish Forever eligibility.
- Item and currency reimbursement: the current purchase display records do not identify the returned tokens or currencies. The refund refuses those records without removing the purchased item.
- Live service outcomes and native event timing. The current tests exercise local simulator state and the original Lua projections.
