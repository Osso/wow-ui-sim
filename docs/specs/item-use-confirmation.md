# Item use, confirmation and trade drop

These `C_Item` members are published on Retail (ItemDocumentation.lua:80, :84, :88, :199, :209, :1703): `ConfirmBindOnUse`, `ConfirmNoRefundOnUse`, `ConfirmOnUse`, `DropItemOnUnit`, `EndBoundTradeable(type)` and `UseItemByName(itemInfo, target)`. The original `USE_BIND`, `CONFIM_BEFORE_USE`, `USE_NO_REFUND_CONFIRM` and `END_BOUND_TRADEABLE` popups, `SecureCmdUseItem` and the secure `target` action call them. WM68 does not establish native registration of `ConfirmBindOnUse` and `DropItemOnUnit`; they are published from the documentation declaration.

## UseItemByName

The item argument converts like `EquipItemByName`: numbers, item links and exact names give an item ID, and an unresolved name gives zero. The optional target is read but not modeled. A missing player, a zero ID or an item without a record in the client's item table skips the action. The first match is taken from the player root slots, then from the backpack and carried bags, with each bag before its contents. VERIFIED (WM68).

A carried item that must be worn is [never equipped by name](item-equip-by-name.md#use-by-name-all-clients).

## Use prompts

Equip and use are separate operations: an operation asks only its own confirmations (VERIFIED, clean room answer 164). `UseContainerItem` on an item that a slot takes [equips](item-equip-by-name.md#the-move-all-clients) it and asks no use prompt. A use comes from `UseItemByName`, `UseContainerItem` on any other item, or `UseInventoryItem` (the slot path is INFERRED). It asks only the first prompt that applies:

1. `USE_BIND_CONFIRM`: the item has bonding type 3 and is not bound yet (the bound guard is INFERRED).
2. `CONFIRM_BEFORE_USE`: a flag of the item. The flag is not in the item data, so only a supplied input selects it.
3. `USE_NO_REFUND_CONFIRM`: the item is refundable. The further exclusion checks are UNKNOWN and not modeled.
4. `END_BOUND_TRADEABLE`: only from a supplied input; its condition is UNKNOWN.

A supplied input can also select prompts 1 and 3. On Wrath the item itself selects only prompt 1: no frame handles `USE_NO_REFUND_CONFIRM` (INFERRED gap). The selected prompt saves the item as the pending item and stops. The first three events have no arguments; `END_BOUND_TRADEABLE` has one argument, `itemconsume` (VERIFIED, WM68). Test: `tests/equip_moves_item.rs::a_bag_click_asks_the_first_use_prompt_that_applies`. Without a prompt, the use casts the use spell of the item ([item use](item-use.md)). A confirmed use does not bind the item. The special-item path and the early `END_BOUND_TRADEABLE` path are not modeled.

## Confirmed use

`ConfirmBindOnUse`, `ConfirmOnUse` and `ConfirmNoRefundOnUse` read no arguments. If the pending item resolves to a container slot, the confirmed use enters the same request model and bypasses the four prompts. After dispatch returns, the pending item is cleared, also on a lookup miss or a refusal. VERIFIED (WM44-C, WM68). The item-122284 token prompt, target reselection and restriction notifications are not modeled.

Mists, Era and Anniversary publish `C_Item.ConfirmBindOnUse`, `C_Item.ConfirmNoRefundOnUse` and `C_Item.ConfirmOnUse` (ItemDocumentation.lua:48, :52, :56) with the same behavior; the Accept buttons of their `USE_BIND`, `USE_NO_REFUND_CONFIRM` and `CONFIM_BEFORE_USE` popups call them. On Mists `ConfirmNoRefundOnUse` retries the pending use and `USE_NO_REFUND_CONFIRM` has no arguments (VERIFIED, clean room answer 163). The retry of Mists uses the saved target, which is not modeled; `ConfirmNoRefundOnUse` on Era is UNKNOWN. The pending item comes from a [use](#use-prompts). Test: `tests/classic_confirm_bind_on_use.rs`. Wrath documents no `C_Item`. Its popups call the globals `ConfirmBindOnUse` and `EndBoundTradeable` (FrameXML/StaticPopup.lua:1566, :2401); that they behave like the later functions is INFERRED.

## EndBoundTradeable

Every client has it: `C_Item.EndBoundTradeable`, and the global on Wrath.

`type` is a string. Only `itemconsume` uses the pending item, with the confirmed-use behavior above. The `itemenchant`, `gem` and `spellenchant` branches read pending enchant-target, socket, gem and spell identities that no simulator action produces, so they submit nothing and leave the pending item unchanged. VERIFIED branch split (WM44-D). Behavior for any other `type` is UNKNOWN; the simulator does nothing.

## DropItemOnUnit

The argument is a unit token. Only an owned-item cursor (mode 1) supplies the item, and the unit must resolve. When it identifies the trade partner captured at `InitiateTrade`, the item goes into the first free ordinary trade slot, 1–6 (INFERRED order). The simulator compares unit identity, not the trade window's recipient name or the original token's current selection. Then `TRADE_PLAYER_ITEM_CHANGED` fires with one argument, the one-based slot, and the shared cursor clear runs. When all six slots are full, the cursor is retained and no event fires. VERIFIED (WM68). Staging a new trade target, the special slot 7, duplicate detection and the give branch are not modeled.

## Unpublished members

These stay known gaps in the 10.2.6 sweep:
- `ActionBindsItem`, `ReplaceEnchant`, `ReplaceTradeEnchant` and `ReplaceTradeskillEnchant` are registered, but they act on pending enchant action, spell and target state that the simulator does not model. Their clearing and results are UNKNOWN (WM68).
- The confirmed enchant action of `BindEnchant` is unmodeled (WM68).
- The registration of `EndRefund` is UNKNOWN. Its candidate branches select enchant or socket confirmation; they are not a demonstrated refund request or refund-record deletion (WM68).

The simulator never synthesizes an enchant, socket, trade, refund or server result.
