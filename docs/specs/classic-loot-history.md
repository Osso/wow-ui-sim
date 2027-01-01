# Classic loot history

`C_LootHistory` of Mists, Era and Anniversary: the group rolls of the session, for the stock `LootHistoryFrame` (`Blizzard_FrameXML/Classic/LootHistory.lua`). Retail, PTR and Forever have a different API ([loot history observations](loot-history-observations.md)). Wrath has no such namespace.

VERIFIED on Mists 5.5.4.70631 (clean room answer 345, part 4), unless a point says INFERRED. Era has the same names and events; its behavior, and all of Anniversary, is INFERRED from Mists.

## What it must do

- [ ] `GetNumItems()` gives the row count. The newest roll is index 1. A new roll for the same roll ID replaces its row.
- [ ] `GetItem(index)` gives roll ID, link (nil without item data), player count, done, winner index (nil without a winner), master loot, currency.
- [ ] `GetPlayerInfo(item, player)` gives name, class file, roll type, roll, winner, is-me. Name and class are nil when the name is not known. The roll is nil until the item is done, and nil for 0. A player without a choice has the roll type nil while the roll is open and 0 when it is done.
- [ ] Players keep their start order while the roll is open. At the end the order is: the player; need, greed, all other types; the higher roll; the start order. INFERRED: the start order is the player, then the party.
- [ ] `SetExpiration(items, seconds)` and `GetExpiration()`; defaults 10 and 600, no range check. The oldest row leaves only if there are too many rows and it is also old enough. The check runs only at a new roll and in `SetExpiration`.
- [ ] A bad index gives zero values. An argument that is not a number is a usage error. INFERRED: the text is `Usage: C_LootHistory.<function>(<arguments>)`.
- [ ] Events of a new roll, in this order: `LOOT_HISTORY_FULL_UPDATE`; the same event once more if rows leave; `START_LOOT_ROLL`; `LOOT_ITEM_AVAILABLE(link, handle)`; `LOOT_HISTORY_AUTO_SHOW(rollID, false)` for a currency or an item that binds on pickup (INFERRED meaning of the item field).
- [ ] With four active rolls, a new roll sends neither `START_LOOT_ROLL` nor `LOOT_ITEM_AVAILABLE`. INFERRED: `START_LOOT_ROLL` follows when an active roll ends.
- [ ] A choice or a roll sends `LOOT_HISTORY_ROLL_CHANGED(item, player)`. INFERRED: the choice of the player is reported at once.
- [ ] The end of a roll sends `LOOT_HISTORY_ROLL_COMPLETE`, unless the row has a winner, then `LOOT_ROLLS_COMPLETE`.

## Host input

[`A_Admin.StartLootRoll` and `A_Admin.EndLootRoll`](../admin-api/loot-journal.md#group-loot-roll-scenarios) supply the rolls and results.

## Known gaps

- No master loot: the loot model has no candidate list. `CanMasterLoot` and `GiveMasterLoot` always give zero values, and the master-loot results are always false.
- No loot handle: the roll ID stands for it in `LOOT_ITEM_AVAILABLE` and `LOOT_ROLLS_COMPLETE`. Without a link, `LOOT_ITEM_AVAILABLE` is not sent; late item data does not arrive.

## Implementation inventory

- `crates/sim-items/src/c_api/classic_loot_history.rs`: the functions.
- `src/c_api/classic_loot_history/model.rs`: rows, sort and expiration.
- `crates/sim-items/src/c_api/classic_loot_history/events.rs`: start, choice, end and wait list.

## Tests asserting this spec

- `tests/classic_loot_history.rs`
