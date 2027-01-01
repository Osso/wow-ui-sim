# Bank inventory compatibility

VERIFIED: Forever 70707 declares `AutoDepositItemsIntoBank` and `BankBagTypeAndIDToInvSlot` at `BankDocumentation.lua:20,30`, `CanBeRefunded` at `ItemDocumentation.lua:19`, and the two legacy sort verbs at `ContainerDocumentation.lua:550,568`. Pinned Retail declares the same APIs except the bag-slot converter and already modeled bulk deposit and refund eligibility before this change.

## What it must do

- [x] VERIFIED (R88h168): Forever converts a one-based bag slot by subtracting one and adding 63 for Character or 103 for Account. The API returns one nil for Guild, does not check purchased tabs, and accepts numeric zero in the measured arithmetic path. The original Camelot button adds one after the query.
- [ ] VERIFIED (Forever BagIndexConstantsDocumentation.lua): Post-cleanup account-tab constants must still select the Forever account containers; `AccountBankTab_1` is 15, not Retail's 12.
- [ ] INFERRED: The selected account-bank refund warning must distinguish two owned item records by their live refund state. Confirmed bulk deposit applies the existing capacity and item rules, including the saved Include Reagents setting and loss of the moved item's refund eligibility for Account.
- [x] INFERRED: The zero-return `SortBankBags()` and `SortAccountBankBags()` submit character and account requests respectively to the local [bank sort model](forever-bank-sort.md). They never sort the other type as a side effect. Native permission, timing, ordering, and events remain UNKNOWN (R88h168).

## How it works

- [Inventory producer boundaries](../wiki/systems/bank-and-merchant-inventory.md)

## Implementation inventory

- `src/c_api/forever_startup/bank_access.rs`: Forever bank-slot conversion.
- `crates/sim-items/src/c_api/forever_startup/bank_access/item_moves.rs`: shared deposit and owned-item refund eligibility.
- `crates/sim-items/src/c_api/item_spell/c_container/sort.rs`: separate legacy requests over the existing sort model.

## Tests asserting this spec

- `tests/forever_bank_capability.rs`: original Camelot button conversion, original refund warning and confirmation, and separate legacy bank sort requests.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native parser behavior for malformed bank slot arguments; native transaction filters, rejection order and notification sequence.

## Out of scope

Native bank or merchant server transactions and legacy global aliases.
