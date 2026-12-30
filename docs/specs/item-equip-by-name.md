# Equipping an item

An accepted request from `EquipItemByName`, the secure `item` action, `/equip` or a right click on a bag item moves the item. See [the move](#the-move-all-clients).

## EquipItemByName

`C_Item.EquipItemByName(itemInfo, dstSlot?)` searches owned carried inventory before equipment. Selector 14 covers backpack, carried bags and reagent bag; selector 0 then covers those locations plus player root slots 0–29. Visit slots in increasing order, a bag before its contents, and select the first item-ID match. A later lock or eligibility refusal does not select another copy. Numeric IDs, item links and exact case-folded names resolve to the item ID. VERIFIED (WM57); name-table population remains UNKNOWN.

A text that names no item gives item ID zero, so the call changes nothing and gives no error, on all clients. The original `/equip` command passes the text without a check (VERIFIED: Wrath `ChatFrame.lua:1089`, Mists and Era `SlashCommands.lua:419`). INFERRED for the Classic clients.

The original `/equip <slot>`, `/equip <bag> <slot>` and `/equipslot <slot> <item>` give their numbers as text (VERIFIED: `SecureCmdItemParse`). `GetInventoryItemLink`, `GetContainerItemLink` and the destination of `EquipItemByName` accept a number or numeric text (INFERRED from these callers). `/equip <slot>` with an empty slot passes nil. A nil item is a Lua argument error on Retail (VERIFIED, clean room answer 117) and on the other clients (INFERRED). UNKNOWN: the native result for the old global function and for a macro line. In a macro the simulator ignores nil, so that the user gets no Lua error; a typed line raises it. Tests: `tests/wrath_macro_commands.rs::equip_*`, `tests/classic_pet_aura_commands.rs::typed_equip_lines_request_the_carried_item`.

Without a destination, the selected item must have a player, a resolvable owner and location, native lock flag 2048 clear and lock-reason mask zero. Player equipment slots 0–18 are skipped. The pickup gate accepts enabled pickup control or UnitOnTaxi; UI initialization enables the control. Successful staging clears the previous cursor and installs mode 1 for the owned identity. When automatic processing proceeds, root source slots 19–34 and eligible class-6 items clear with restoration and no request. Otherwise the request is carried out as [the move](#the-move-all-clients). Each sent request sets lock reason 1 before the request goes out and clears the cursor without removing that reason. See [item locks](#item-locks). `C_Item.IsLocked` and `C_Container.GetContainerItemInfo().isLocked` report native flag 2048 or any lock reason. VERIFIED (WM44-B, WM57).

With an explicit numeric destination, subtract one and truncate; the result must be 0–18, else the error is "Invalid inventory dstSlot" (VERIFIED on Forever, clean room answer 393; INFERRED on the other clients). A selected item already in that player destination is a no-op. The direct path does not stage or clear the cursor and does not apply the automatic class-6 or account-conversion branch. Preparation 1 stops, 2 defers and 0 or 3 proceed to confirmation. An actual decoded resident ItemSparse row gives status 0. VERIFIED (WM57).

A refundable owned item takes priority for equip confirmation, also for a character whose level or class does not allow the item. Otherwise the client checks level and class before the binding question: a failed check gives no `EQUIP_BIND_CONFIRM` and the check itself gives no error. The request then goes on, to an account conversion (Retail) or to the request, which the simulated server refuses (INFERRED). VERIFIED for Retail and Mists (clean room answer 163), INFERRED for the other clients. The class limit of Mists is not modeled. Else Bonding 2 or a tradeable bound item, together with item/player eligibility, selects binding or tradeable confirmation. Effective binding depends on the owned bound marker, binding enchantment or species flag 16, not Bonding 1 alone. The native clock basis and the full eligibility rule remain UNKNOWN; tests may supply the predicate inputs. VERIFIED tests, INFERRED state names (WM57).

Each selected confirmation publishes its corresponding `EQUIP_BIND_CONFIRM`, `EQUIP_BIND_REFUNDABLE_CONFIRM`, or `EQUIP_BIND_TRADEABLE_CONFIRM` with exactly two arguments: the zero-based deferred-record token and an `ItemLocationMixin` table containing the item's current location. A lookup miss produces an empty location table. The automatic path retains the staged cursor; the direct path does not stage one. VERIFIED (WM65). Deferred-record release and confirmation completion are UNKNOWN. Wrath sends only the record token: its interface code has no `ItemLocation`, and `UIParent.lua:589-603` reads one value (the native count is **INFERRED** from it). Every client registers the two responses `EquipPendingItem` and `CancelPendingEquip`, which the buttons and the hide of the popup call.

Callback re-entry, exceptional paths and external completion are UNKNOWN (WM44-B, WM57).

### Wrath, Mists, Era and Anniversary

Their `/equip` command and secure `item` action call these functions. Mists, Era and Anniversary register `C_Item.EquipItemByName` and `C_Item.IsEquippedItem` (VERIFIED: `ItemDocumentation.lua:131,839`); Wrath registers the globals `EquipItemByName` and `IsEquippedItem` (VERIFIED: `FrameXML/ChatFrame.lua:850`, `SecureTemplates.lua:358`). The request model is the Retail model (INFERRED). The secure `item` action equips only an item that `IsEquippableItem` reports, from supplied state. Tests: `tests/classic_secure_item_equip.rs`.

### Item locks

VERIFIED (clean room answer 163): a lock sends `ITEM_LOCK_CHANGED`, then `ITEM_LOCKED`; an unlock sends `ITEM_LOCK_CHANGED`, then `ITEM_UNLOCKED`. The arguments are bag ID and one-based slot, or one-based inventory slot and nil. No event fires when the effective lock does not change. One request and its reply therefore send `ITEM_LOCK_CHANGED` two times. The client sets the lock before it sends the request. Retail, PTR, Forever, Mists, Era and Anniversary document `ITEM_LOCKED`. The Wrath interface code does not name it, so Wrath gets only `ITEM_LOCK_CHANGED` for a lock; what that client fires is UNKNOWN.

UNKNOWN: where and in which order the client removes the lock. INFERRED: the simulated server replies at once, the unlock names the old location of the item, and it comes before the change events.

### Account conversion (Retail, PTR, Forever)

VERIFIED for Retail (clean room answer 163), INFERRED for PTR and Forever: an automatic equip, also from a right click on a bag item, asks `CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM` when no equip confirmation applies. The client keeps the pending identity, sets lock reason 1, sends the event and keeps the item on the cursor. `ConvertItemToBindToAccount()` checks the item again, sends the request, forgets the pending identity and clears the cursor, which removes the lock. `ClearPendingBindConversionItem()` only forgets the pending identity: the item stays on the cursor and locked until the cursor is cleared. The reply of the server is not modeled. Mists, Era, Anniversary and Wrath have neither the event nor the functions. Which items convert is a supplied input (`account_conversion`).

### Retail confirmation responses

VERIFIED (R88h240, Retail 70688): `EquipPendingItem(index)` and `CancelPendingEquip(index)` consume the indexed pending operation and return no values. An unknown or already consumed index has no effect. The selected Mainline popup calls cancel again on hide, including after accept. Both conversion functions use a separately staged owned identity, not an inventory slot ([account conversion](#account-conversion-retail-ptr-forever)).

INFERRED: The simulator accepts an equip answer only for the current matching owned item. `CancelPendingEquip` releases the matching staged cursor without changing any unrelated held item. A later popup hide does not undo the request.

VERIFIED (R88h240): `IsItemPreferredArmorType(location)` returns false for missing and non-armor items. Generic armor, cloth cloaks and the armor subclass selected by the cached preference mask are accepted. The original popup does not ask about shields. INFERRED: The simulator derives the preference from the current player's class training. The native producer of the mask is UNKNOWN.

See `tests/api_gaps_83_consumers.rs` for the original popup acceptance, cancellation, and warning cases.

## Use by name (all clients)

`/use <name>`, `/cast <item>` and `/castrandom` call `SecureCmdUseItem`, which calls `C_Item.UseItemByName(name, target)` (VERIFIED: Retail `ChatFrameUtil.lua:1212-1218`, PTR and Forever `:1213-1219`, Mists, Era and Anniversary `:1050-1056`) or, on Wrath, `UseItemByName(name, target)` (VERIFIED: `FrameXML/ChatFrame.lua:1003-1009`). The secure `item` action and `/castsequence` call `EquipItemByName` first for an unworn equippable item. No interface code of a client calls `UseItemByName` to equip.

The call searches the player root slots, then the carried bags. It never equips a carried item (VERIFIED for Retail and Mists, clean room answer 169). For a carried item with an inventory type other than 0:

| Item | Retail, PTR, Forever | Mists, Era, Anniversary, Wrath |
|---|---|---|
| Without a use effect | Nothing: no equip, error or event | The same |
| With a use effect | The [use path](item-use-confirmation.md) | `ERR_MUST_EQUIP_ITEM`, before any use prompt |

Proof level: the rows without a use effect are INFERRED from verified branches. The must-equip error is VERIFIED for Mists, INFERRED for Era, Anniversary and Wrath. A Retail trinket skips the check (VERIFIED); the final result on the server is UNKNOWN. PTR and Forever follow Retail (INFERRED). The use effect is the on-use spell in the client's item data.

Gaps: the Retail conditions for the must-equip check are known only for trinkets, so other Retail inventory types also use the use path (INFERRED). The Retail item predicate that permits processing without a use effect, and the special case that makes a bag click use an equippable item, are not modeled.

Tests: `tests/equip_moves_item.rs::typed_use_line_*`.

## The move (all clients)

The simulator does what the server reply would do. It uses the move of the equipment sets (`c_equipment_set`), so there is one move.

**Right click.** `UseContainerItem` on an item that an equipment slot takes equips it, after the bank, merchant, letter and auction uses. INFERRED. The Camelot bag window sends a bank type also while the bank is closed; the type counts only while `C_Bank.CanViewBank` is true for it (INFERRED from the stock UI). An open bank that is locked takes the click and moves nothing. A locked item does nothing. It asks only equip confirmations, never a use prompt (clean room answer 164).

**Request list.** An accepted request stays readable in `item_equip.requests`. A refused request is not recorded.

**Slot.** The inventory type in the client's item table selects the slots; `IsEquippableItem` is true for every item with an inventory type other than 0. A requested slot must be one of them. Without one, the client sends no slot and the server chooses it after the request (INFERRED, clean room answer 163), so the following rules for rings, trinkets and weapons are the choice of the simulated server (INFERRED): the first empty slot, else the first one. A one-hand weapon takes the off hand only with a known dual wield and no two-hand weapon in the main hand. On Wrath, Mists, Era and Anniversary dual wield is known when the player knows the spell Dual Wield (674, as `IsSpellKnown` reports). Their class and trainer data do not teach that spell, so without it a requested off-hand slot is still accepted. Wrath, Era, Anniversary and Forever have a ranged slot (18) for bows, guns, wands, thrown weapons and relics; slots 16 and 17 refuse them (VERIFIED for the client rule of Forever, answer 393). That the server refuses a requested slot 16 for them, and takes slot 18 without a request, is INFERRED. Test: `tests/wowforever_inventory_slots.rs::a_bow_goes_only_in_the_ranged_slot`.

**Other items.** The old item goes to the source slot, or to the first free general-bag slot when the source bag takes one item family only. A two-hand weapon puts the off-hand item into a bag; an off-hand item does the same with a two-hand weapon. Without space, nothing moves.

**Statistics and binding.** The character statistics follow the equipment. A bind-on-equip item is bound. Without a supplied answer (`confirmation_eligible`), an item that is not bound asks before it binds (INFERRED).

**Events.** First the [lock events](#item-locks). Then, after the whole move is complete: `PLAYER_EQUIPMENT_CHANGED` for each changed slot, `BAG_UPDATE` for each changed bag, `BAG_UPDATE_DELAYED` once, `UNIT_INVENTORY_CHANGED` (`player`). The order is INFERRED from the existing move code.

**Refusals** send `UI_ERROR_MESSAGE` with the client's `ERR_` text and leave the item, without lock events. The client has its results only internally (clean room answer 163), so each text in this table is INFERRED. A refusal comes before a binding dialog. The exceptions are level and class: they stop the binding question without a message, and a refundable item still asks. UNKNOWN: the order of the combat check, the error of a server rejection and the error for a non-equippable item or a profession tool.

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

**Lock end.** Every request that sets lock reason 1 ends it. A refusal sets no lock. An item that no modeled slot takes, such as a bag, gets the lock cycle of a move: the request stays in the list, nothing moves and no change event follows (INFERRED; the native client sets the lock before the request, VERIFIED). Only [account conversion](#account-conversion-retail-ptr-forever) keeps the lock while the request waits for the player.

**Not modeled.** Bag slots and ammunition: the request moves nothing. Weapon and armor proficiency, unique-equipped limits and the class limits of the Classic clients are not checked.

Tests: `tests/equip_moves_item.rs`.
