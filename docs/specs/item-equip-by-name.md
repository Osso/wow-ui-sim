# Equipping an item

An accepted request from `EquipItemByName`, the secure `item` action, `/equip`, `/use` or a right click on a bag item moves the item. See [the move](#the-move-all-clients).

## EquipItemByName

`C_Item.EquipItemByName(itemInfo, dstSlot?)` searches owned carried inventory before equipment. Selector 14 covers backpack, carried bags and reagent bag; selector 0 then covers those locations plus player root slots 0–29. Visit slots in increasing order, a bag before its contents, and select the first item-ID match. A later lock or eligibility refusal does not select another copy. Numeric IDs, item links and exact case-folded names resolve to the item ID. VERIFIED (WM57); name-table population remains UNKNOWN.

A text that names no item gives item ID zero, so the call changes nothing and gives no error, on all clients. The original `/equip` command passes the text without a check (VERIFIED: Wrath `ChatFrame.lua:1089`, Mists and Era `SlashCommands.lua:419`). INFERRED for the Classic clients.

The original `/equip <slot>`, `/equip <bag> <slot>` and `/equipslot <slot> <item>` give their numbers as text (VERIFIED: `SecureCmdItemParse`). `GetInventoryItemLink`, `GetContainerItemLink` and the destination of `EquipItemByName` accept a number or numeric text (INFERRED from these callers). `/equip <slot>` with an empty slot passes nil. A nil item is a Lua argument error on Retail (VERIFIED, clean room answer 117) and on the other clients (INFERRED). UNKNOWN: the native result for the old global function and for a macro line. In a macro the simulator ignores nil, so that the user gets no Lua error; a typed line raises it. Tests: `tests/wrath_macro_commands.rs::equip_*`, `tests/classic_pet_aura_commands.rs::typed_equip_lines_request_the_carried_item`.

Without a destination, the selected item must have a player, a resolvable owner and location, native lock flag 2048 clear and lock-reason mask zero. Player equipment slots 0–18 are skipped. The pickup gate accepts enabled pickup control or UnitOnTaxi; UI initialization enables the control. Successful staging clears the previous cursor and installs mode 1 for the owned identity. When automatic processing proceeds, root source slots 19–34 and eligible class-6 items clear with restoration and no request. Otherwise the request is carried out as [the move](#the-move-all-clients). A request that keeps a lock (a conversion prompt, or an item that no modeled slot takes) sets lock reason 1, emits `ITEM_LOCK_CHANGED` followed by `ITEM_LOCKED` on an effective unlocked-to-locked transition, and clears the cursor without removing that reason. Container event arguments are bag ID and one-based slot; equipment arguments are one-based inventory slot and nil. `C_Item.IsLocked` and `C_Container.GetContainerItemInfo().isLocked` report native flag 2048 or any lock reason. VERIFIED (WM44-B, WM57).

With an explicit numeric destination, subtract one and truncate; the result must be 0–18. A selected item already in that player destination is a no-op. The direct path does not stage or clear the cursor and does not apply the automatic class-6 or account-conversion branch. Preparation 1 stops, 2 defers and 0 or 3 proceed to confirmation. An actual decoded resident ItemSparse row gives status 0. VERIFIED (WM57).

A refundable owned item takes priority for equip confirmation. Otherwise Bonding 2 or a tradeable bound item, together with item/player eligibility, selects binding or tradeable confirmation. Effective binding depends on the owned bound marker, binding enchantment or species flag 16, not Bonding 1 alone. The native clock basis and the full eligibility rule remain UNKNOWN; tests may supply the predicate inputs. VERIFIED tests, INFERRED state names (WM57).

Each selected confirmation publishes its corresponding `EQUIP_BIND_CONFIRM`, `EQUIP_BIND_REFUNDABLE_CONFIRM`, or `EQUIP_BIND_TRADEABLE_CONFIRM` with exactly two arguments: the zero-based deferred-record token and an `ItemLocationMixin` table containing the item's current location. A lookup miss produces an empty location table. The automatic path retains the staged cursor; the direct path does not stage one. VERIFIED (WM65). Deferred-record release and confirmation completion are UNKNOWN. Wrath sends only the record token: its interface code has no `ItemLocation`, and `UIParent.lua:589-603` reads one value (the native count is **INFERRED** from it). Every client registers the two responses `EquipPendingItem` and `CancelPendingEquip`, which the buttons and the hide of the popup call.

Callback re-entry, exceptional paths and external completion are UNKNOWN (WM44-B, WM57).

### Wrath, Mists, Era and Anniversary

Their `/equip` command and secure `item` action call these functions. Mists, Era and Anniversary register `C_Item.EquipItemByName` and `C_Item.IsEquippedItem` (VERIFIED: `ItemDocumentation.lua:131,839`); Wrath registers the globals `EquipItemByName` and `IsEquippedItem` (VERIFIED: `FrameXML/ChatFrame.lua:850`, `SecureTemplates.lua:358`). The request model is the Retail model (INFERRED). The secure `item` action equips only an item that `IsEquippableItem` reports, from supplied state. Tests: `tests/classic_secure_item_equip.rs`.

### Retail confirmation responses

VERIFIED (R88h240, Retail 70688): `EquipPendingItem(index)` and `CancelPendingEquip(index)` consume the indexed pending operation and return no values. An unknown or already consumed index has no effect. The selected Mainline popup calls cancel again on hide, including after accept. `ConvertItemToBindToAccount()` submits using a separately staged owned identity, not an inventory slot, and clears its pending identity and cursor. `ClearPendingBindConversionItem()` discards the identity without submitting.

INFERRED: The simulator accepts an equip or conversion answer only for the current matching owned item. Cancel releases the matching staged cursor and its restoration lock without changing any unrelated held item. An accepted equip moves the item; an accepted conversion keeps the request lock. A later popup hide does not undo the request.

VERIFIED (R88h240): `IsItemPreferredArmorType(location)` returns false for missing and non-armor items. Generic armor, cloth cloaks and the armor subclass selected by the cached preference mask are accepted. The original popup does not ask about shields. INFERRED: The simulator derives the preference from the current player's class training. The native producer of the mask is UNKNOWN.

See `tests/api_gaps_83_consumers.rs` for the original popup acceptance, cancellation, and warning cases.

## Use by name (all clients)

`/use <name>` of a carried item calls `SecureCmdUseItem`, which calls `C_Item.UseItemByName(name, target)` (VERIFIED: Retail `ChatFrameUtil.lua:1212-1218`, PTR and Forever `:1213-1219`, Mists, Era and Anniversary `:1050-1056`) or, on Wrath, `UseItemByName(name, target)` (VERIFIED: `FrameXML/ChatFrame.lua:1003-1009`).

The call searches the player root slots, then the carried bags. A bag item that an equipment slot takes is equipped as by a right click, so it asks the equip confirmations and not the use prompts. A selected equipped item is used. INFERRED. The client's item table says which items exist.

Tests: `tests/equip_moves_item.rs::typed_use_line_*`.

## The move (all clients)

The simulator does what the server reply would do. It uses the move of the equipment sets (`c_equipment_set`), so there is one move.

**Right click.** `UseContainerItem` on an item that an equipment slot takes equips it, after the bank, merchant, letter and auction uses. INFERRED. The Camelot bag window sends a bank type also while the bank is closed; the type counts only while `C_Bank.CanViewBank` is true for it (INFERRED from the stock UI). An open bank that is locked takes the click and moves nothing. A locked item does nothing.

**Request list.** An accepted request stays readable in `item_equip.requests`. A refused request is not recorded.

**Slot.** The inventory type in the client's item table selects the slots; `IsEquippableItem` is true for every item with an inventory type other than 0. A requested slot must be one of them. Else INFERRED: the first empty slot, else the first one. A one-hand weapon takes the off hand only with a known dual wield and no two-hand weapon in the main hand. On Wrath, Mists, Era and Anniversary dual wield is known when the player knows the spell Dual Wield (674, as `IsSpellKnown` reports). Their class and trainer data do not teach that spell, so without it a requested off-hand slot is still accepted. Wrath, Era and Anniversary have a ranged slot (18) for bows, guns, wands, thrown weapons and relics.

**Other items.** The old item goes to the source slot, or to the first free general-bag slot when the source bag takes one item family only. A two-hand weapon puts the off-hand item into a bag; an off-hand item does the same with a two-hand weapon. Without space, nothing moves.

**Statistics and binding.** The character statistics follow the equipment. A bind-on-equip item is bound. Without a supplied answer (`confirmation_eligible`), an item that is not bound asks before it binds (INFERRED).

**Events**, each after the whole move is complete: `ITEM_LOCK_CHANGED` (source location), `PLAYER_EQUIPMENT_CHANGED` for each changed slot, `BAG_UPDATE` for each changed bag, `BAG_UPDATE_DELAYED` once, `UNIT_INVENTORY_CHANGED` (`player`). The order is INFERRED from the existing move code.

**Refusals** send `UI_ERROR_MESSAGE` with the client's `ERR_` text and leave the item. INFERRED choice of text; they come before a binding dialog.

| Cause | Text |
|---|---|
| Not equippable | `ERR_NOT_EQUIPPABLE` |
| Wrong requested slot | `ERR_WRONG_SLOT` |
| Off-hand weapon without dual wield | `ERR_2HSKILLNOTFOUND` |
| Profession item without the profession | `ERR_CANT_EQUIP_SKILL` |
| Class not allowed (Retail, PTR, Forever item data only) | `ERR_CANT_EQUIP_EVER` |
| Level too low | `ERR_CANT_EQUIP_LEVEL_I` |
| In combat, a slot other than 16–18 | `ERR_NOT_IN_COMBAT` |
| No bag space | `ERR_INV_FULL` |

A locked item in an involved slot refuses without a message.

**Not modeled.** Bag slots and ammunition keep only the request. Weapon and armor proficiency, unique-equipped limits and the class limits of the Classic clients are not checked. A right click does not ask for an account conversion.

Tests: `tests/equip_moves_item.rs`.
