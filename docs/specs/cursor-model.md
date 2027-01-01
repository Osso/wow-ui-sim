# Cursor model (Retail and PTR ActionBar)

Retail uses one shared clear and placement model for cursor payloads (`crates/sim-base/src/lua_api/globals/real/cursor_model.rs`). PTR 12.1.7 uses the native cursor projection for modeled payloads and the shared transitions for `PickupAction` / `PlaceAction`; other profiles keep their earlier behavior. See the [cursor model system](../wiki/systems/cursor-model.md) for implementation details.

## What it must do

### Native modes

| Simulator payload | Producer | Mode |
|---|---|---|
| Owned bag or equipped item | `PickupContainerItem`, `SplitContainerItem`, `PickupInventoryItem`, `EquipCursorItem` | 1 Item |
| Money | `PickupPlayerMoney` | 2 Money |
| Spell, or an action slot holding a spell | `PickupSpell`, `C_Spell.PickupSpell`, `C_SpellBook.PickupSpellBookItem`, `PickupAction` | 3 Spell |
| Pet action | `PickupPetAction` | 4 PetAction |
| Merchant row | `PickupMerchantItem` | 5 Merchant |
| Item ID | `C_Item.PickupItem` | 6 ActionBar |
| Macro | `PickupMacro`, `PickupAction` | 7 Macro |
| Equipment set | `C_EquipmentSet.PickupEquipmentSet` | 12 EquipmentSet |
| Currency | `C_CurrencyInfo.PickupCurrency` | 13 Currency |
| Transmog outfit | `C_TransmogOutfitInfo.PickupOutfit`, `PickupAction` | 21 Outfit |

VERIFIED (WM46): the mode names and the PickupAction rule that the slot's content selects the setter.

### PTR 12.1.7 ActionBar contract (R29)

- [x] After `PickupAction(slot)` from a spell slot, `GetCursorInfo()` returns five values: `"spell"`, book slot or 0, `"spell"`, spell ID, and related ID or nil. The spell ID is the fourth value; an empty cursor returns zero values.
- [x] `PickupAction(slot)` removes the action before notifying its source slot. `PickupAction(slot, true)` copies it without removing the source.
- [x] Pickup event order is `ACTIONBAR_SHOWGRID`, `CURSOR_CHANGED`, `ACTIONBAR_SLOT_CHANGED(sourceSlot)`, then one queued/coalesced `ACTIONBAR_UPDATE_COOLDOWN`; no `ACTIONBAR_UPDATE_STATE` post is sent.
- [x] Placing into an empty slot hides the grid, clears the cursor, notifies the target slot, then queues `ACTIONBAR_UPDATE_COOLDOWN`.
- [x] A place onto another action follows [the swap order](#place-into-an-action-slot-answer-353). Answer 353 replaces the R29 statement that a spell-to-spell swap has no `CURSOR_CHANGED`: the clear sends one first. The queued `ACTIONBAR_UPDATE_COOLDOWN` of R29 stays.
- [x] During combat lockdown, a tainted caller's pickup is blocked before any change. A blocked place reports `ADDON_ACTION_BLOCKED`, clears the cursor as `ClearCursor` does (held copper and a part of a stack go back), and does not assign the target.
- [x] Action-bar lock settings are checked by the Lua drag consumer, not by `PickupAction` or `PlaceAction`; the receive-drag consumer has no lock check.
- [x] PTR action slots are 1–360; see answer 353 below for the other clients.
- [x] PTR PetAction categories 6 and 7 return a book index or 0 as the third value and nil as the fourth. Retail returns nil as the third value for these categories.

### Place into an action slot (answer 353)

`PlaceAction(slot)`, `C_ActionBar.PutActionInSlot(slotID)` and `PickupAction(slot)` with a held action use one place function. VERIFIED for Retail, PTR, Forever and Mists, except where a client is named. Era and Anniversary: INFERRED from Mists, because answer 353 could not read their code. Wrath: UNKNOWN; a replaced action is lost there, as before.

- [ ] The replaced action goes to the cursor. An empty slot leaves an empty cursor.
- [ ] The order is: clear (`ACTIONBAR_HIDEGRID`, `CURSOR_CHANGED(true, 0, placed)`), then the replaced action ([placement](#placement) events), then the slot is written, then `ACTIONBAR_SLOT_CHANGED(slot)`. Until that last event the slot has the old action.
- [ ] A replaced item always sends its own `CURSOR_CHANGED(false, 6, 0)`. A replaced spell or macro sends it only when the type differs from the placed one.
- [ ] The same action (kind and ID) only clears the cursor: no slot write and no `ACTIONBAR_SLOT_CHANGED`.
- [ ] A deleted macro or equipment set in the slot leaves an empty cursor, and the new action is stored.
- [ ] Content that cannot be an action, for example money, changes nothing and stays on the cursor.
- [ ] A slot out of range changes nothing: 1–180 on Retail and Mists, 1–360 on PTR and Forever.
- [ ] `PickupAction` with a held action swaps too. VERIFIED for Retail; PTR and Forever have the same call; Mists UNKNOWN.
- [ ] Mists has no branch for a held pet ability: it stays on the cursor.
- [ ] `C_ActionBar.PutActionInSlot` takes one slot and gives no result. **Do not add it on Mists, Era, Anniversary or Wrath:** the name is absent from the Mists and Era clients (VERIFIED) and from the wowless lists of Mists, Era and Anniversary, and no stock Wrath file uses `C_ActionBar` (VERIFIED). The stock `ActionButton.lua:1371` of Mists, Era and Anniversary calls it only in the quick keybind mode with something on the cursor, and the real client then has the same error.

### Merchant cursor contract (R37, answer 130)

The pickup, sale and drop rules of all clients are in [offers on the cursor](classic-merchant.md#offers-on-the-cursor).

- [ ] A successful `PickupMerchantItem(index)` returns no usage error and `GetCursorInfo()` returns exactly two values: `"merchant"` and the 1-based merchant index. There is no item ID or item link in this tuple. VERIFIED (R37, PTR and Retail; answer 130, Mists). INFERRED for the other clients.
- [ ] Omitted, nil, non-number, zero and past-end indexes clear the cursor. Numeric fractions truncate toward zero. Signed 32-bit overflow raises `integer overflow attempting to store %f`. VERIFIED (R37, PTR).
- [ ] A successful PTR merchant pickup fires `CURSOR_CHANGED(false, 5, 0, …)` and does not show the action-bar grid. VERIFIED (R37).
- [ ] INFERRED (R37): in the normal state, `PlaceAction(slot)` ignores a merchant cursor, leaves the cursor and slot unchanged, and fires no events. A tainted or insecure call is blocked and then clears the cursor. VERIFIED for the block-and-clear exception (R37, PTR).
- [ ] INFERRED (R37): no available merchant row clears the cursor. The simulator uses the supplied `merchant_items` rows; it has no separate merchant-open state.

### Currency pickup (Retail and Forever)

VERIFIED (R88h314, Retail 70688 and Forever 70707): `C_CurrencyInfo.PickupCurrency` takes a required signed currency ID, not a row index. Only a matching live node invokes pickup. A miss does not invoke the setter.

INFERRED: The simulator uses character currencies and projected account currencies before header collapse. Metadata alone does not qualify. A miss leaves the cursor unchanged. The simulator returns no values and uses the mode 13 projection below on both profiles. Forever retains its existing cursor transitions. Native return count, occupied-cursor behavior and Forever events and projection are UNKNOWN.

### Stored ID and grid

- The shared stored item ID S is written by the merchant (its item ID) and ActionBar (its item ID) setters. Clearing zeros S only when the old mode is 5, 6, 10, 18, 19 or 20; other modes keep it. VERIFIED (WM46).
- The grid flag is set by pickups of modes 3, 4, 6, 7, 12, 13, 14, 16, 17 and 21, after `ACTIONBAR_SHOWGRID`. VERIFIED (WM46).
- An owned item (mode 1) shows the grid unless its class is 17, and only if it has a nonzero use spell (the `GetItemSpell` effect route, trigger 0) or its base Item record has a nonzero InventoryType; a missing record gives zero. VERIFIED (WM54 Q4). The inputs come from `crates/sim-data/data/item_cursor_grid.rs`, generated from `Item.csv`. Cursor items carry no enchantments in this model, so the enchantment use-spell route does not apply.

### Clear

`ClearCursor`, `DeleteCursorItem`, `PlaceAction`, `DropCursorMoney`, `PutItemInBackpack`/`PutItemInBag` and dropping an owned item into an empty bag or equipment slot run the shared clear:

1. If the grid flag is set, `ACTIONBAR_HIDEGRID`, then the flag is reset.
2. For a nonempty cursor, `CURSOR_CHANGED(true, 0, oldMode, S before the clear)`. An empty cursor emits nothing.

VERIFIED (WM46, WM44-A).

### Placement

Every producer above first runs the shared clear, even from an empty cursor, then stores the payload. VERIFIED (WM54 Q2). It then emits `ACTIONBAR_SHOWGRID` when the pickup shows the grid, then `CURSOR_CHANGED(false, mode, previous, id)`:

| Setter | previous | id | Fires when |
|---|---|---|---|
| Typed: money, spell, pet action, macro, outfit | Mode saved before the clear | 0 | previous ≠ mode |
| Owned item (mode 1) | Mode saved after the clear | 0 | previous ≠ 1 |
| Item ID: merchant, ActionBar | Mode saved after the clear | S saved after the clear | previous ≠ mode |

VERIFIED (WM54 Q1; WM46 and WM44-A for the item-ID row). A same-mode typed replacement, such as spell to spell, emits only the clear's event. An owned item replacing an owned item still emits both, because the clear empties the cursor first.

The first two `CURSOR_CHANGED` arguments, for both the clear and the set-side events, are read from the cursor when the event fires, so a handler that changes the cursor changes them. The third and fourth are the saved values. VERIFIED (WM54 Q1).

A swap with a bag or equipment slot only clears the cursor; see [held item and lock](cursor-item-transfer.md#held-item-and-lock).

### Predicates and projections

- `CursorHasItem()` is true only for mode 1, so merchant and ActionBar cursors fail it. `CursorHasMoney()` tests mode 2, `CursorHasSpell()` mode 3 and `CursorHasMacro()` mode 7. VERIFIED (WM46; Retail 12.1.5.70688). R37 does not specify the PTR merchant result.
- `GetCursorInfo()` returns these tuples. VERIFIED (WM46) unless marked.

  | Mode | Values |
  |---|---|
  | 1 Item | `"item"`, item ID, item link or nil. The cursor carries no owned modifiers, so the link is the one built from the item ID. |
  | 2 Money | `"money"`, amount |
  | 3 Spell | `"spell"`, main-book slot or 0, `"spell"`, spell ID, nil. VERIFIED (WM46, WM56): a spell in neither book projects slot 0 and `"spell"`. |
  | 4 PetAction | `"petaction"`, the packed word's low 24 bits, then 0 and nil when the category `(word >> 24) & 63` is 1, otherwise nil and nil. VERIFIED (WM46, WM56). PTR categories 6 and 7 return a book index or 0, then nil (R29); Retail returns nil for the third value. The word is the pet-bar slot's supplied `packed_action`, zero when unsupplied. |
  | 5 Merchant | `"merchant"`, the 1-based merchant row index (R37, PTR and Retail) |
  | 6 ActionBar | `"item"`, item ID, link; zero values without item metadata |
  | 12 EquipmentSet | `"equipmentset"`, the set's name (INFERRED: WM46 verifies "the selected record's text"); zero values when the set no longer exists |
  | 13 Currency | `"currency"`, currency ID, icon file ID or nil when zero (INFERRED: WM46 verifies "a metadata integer"); zero values without a `currency_info` record |
  | 21 Outfit | `"outfit"`, outfit ID |

- A missing record projects zero values but does not change the mode or clear the cursor. VERIFIED (WM46).
- VERIFIED (R72): PTR ordinary Spell and spell-valued Action cursors use the five-position tuple, with selected spell ID at position 4 and an optional related ID at position 5. The simulator uses its main-book slot or 0, emits `"spell"`, and returns nil at position 5 because it has no pet-book slot ordering or related-ID data; it does not claim native parity for a non-nil related ID. `PetAction`, Retail, and Forever projections do not change.

### Forever pet action cursor

- **VERIFIED (R88h241):** `GetCursorInfo()` for a held pet spell or command returns four values: `"petaction"`, the held word's low 24 bits, a one-based pet-book position or zero on a miss, and a resolved spell ID or nil. A command has nil in the fourth position. The original `PetActionBar.lua:249–255` drop callback reads only the kind. The simulator reads the supplied word; its unordered pet book cannot supply a position or resolved override.
- **INFERRED (simulator transfer):** An occupied pet-action drop exchanges the supplied slots and clears the cursor. The simulator refreshes the pet bar. Retail keeps its existing projection and transfer. **UNKNOWN:** Forever's live drop outcome and event order for occupied and empty destinations.

### Hovered items (Retail, PTR and Forever)

VERIFIED: pinned `Blizzard_APIDocumentationGenerated/GameCursorDocumentation.lua:14–16,136–153` declares the three hover actions, with no return values. Retail `Blizzard_UIPanels_Game_Mainline.toc:20–21,35–36` selects the equipment and trade tooltip handlers. Forever `Blizzard_UIPanels_Game.toc:53,60,116–117` selects the Camelot equipment and Mainline trade handlers.

INFERRED: the simulator must retain the current hover context independently of the held cursor payload:

- `SetCursorHoveredItem(itemLocation)` copies the supplied bag/slot or equipment slot location; later hover input replaces that location.
- `ClearCursorHoveredItem()` clears the reported location without picking up or dropping any item.
- `SetCursorHoveredItemTradeItem(enabled)` records whether the original recipient trade tooltip is under the pointer.

UNKNOWN: native invalid-location behavior, hover interaction with the display selector, and any native notifications. Rendering changes and native secret-argument policy are not part of this contract.

## Original consumers

- `Blizzard_MainMenuBarBagButtons/Shared/MainMenuBarBagManager.lua` reads `CURSOR_CHANGED`'s new cursor type and expands the bag bar for Item, Merchant and GuildBank cursors.
- `Blizzard_ActionBar/Shared/ActionBar.lua` (`ActionBarMixin`) shows and hides all action buttons on `ACTIONBAR_SHOWGRID` and `ACTIONBAR_HIDEGRID`.
- PTR `ActionButton.lua` checks `C_ActionBar.SpellMatchesActionSpellTypeRestriction` before `PlaceAction`; see the [action spell restriction contract](action-spell-type-restriction.md).
- Retail `Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua:1761–1786`, Forever `Camelot/PaperDollFrame.lua:2255–2280`, and both `Mainline/TradeFrame.xml:102–114` report tooltip pointer entry and exit.

## Implementation inventory

- `crates/sim-base/src/lua_api/globals/real/cursor_model.rs` — native cursor transitions, hover context and supported projections.
- `src/lua_api/globals/real/cursor_presentation.rs` — cursor presentation and hover actions.
- `src/lua_api/globals/inventory_verbs.rs` — action-slot pickup, placement, and slot notifications.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — pending PTR cooldown-update state.
- `src/lua_api/env_runtime.rs` — coalesced cooldown event delivery after OnUpdate.

## Tests asserting this spec

- `tests/cursor_model_api.rs` — Retail cursor modes, projections, and clear/place events.
- `tests/tooltip_hover.rs` — original equipment tooltip reports two slot locations, its leave handler clears the current location, and recipient trade hover scripts switch the trade hover flag.
- `tests/action_swap.rs` — place, swap, same action, deleted macro, refused content and slot range on six clients.
- `tests/c_action_bar_slot_mutation.rs` — `PutActionInSlot` is absent on the classic clients.
- `tests/action_bar_drag.rs` — PTR ActionButton drag, swap, security, locking, tuple, and slot-range behavior.
- `tests/merchant_cursor.rs` — PTR and Retail merchant pickup projection, index handling, clear behavior, and PTR PlaceAction behavior.

## Known gaps

- Forever, Mists, Era and Anniversary send one `CURSOR_CHANGED` without arguments and no grid events, for every pickup. A place follows this: the content of cursor and slot is right, but the event order of answer 353 is absent. An `ACTIONBAR_SHOWGRID` from a place alone would leave the grid on, because no later clear would hide it. The order is VERIFIED for Forever and Mists and UNKNOWN for Era; it needs the native cursor model for all pickups.
- UNKNOWN: whether a pickup or a place also sends `ACTIONBAR_UPDATE_COOLDOWN` on a client other than PTR. The simulator sends it only on PTR. The event list of answer 353 does not have it, but does not exclude it, and answer 384 does not name it. No test covers this.
- A pet ability in an action slot is stored as its spell. So it comes back as a spell, and `PET_BAR_HIDEGRID` and `PET_BAR_SHOWGRID` are not sent.
- Answer 353 compares a held spell with the current override of the slot's spell; the simulator compares the stored IDs.
- Assisted combat is no action kind here. Natively it gives spell 1229376 to the cursor when the player has that spell, and otherwise does not touch the cursor (Retail, PTR, Forever).
- Three native refusals are not checked on a place: the spell restrictions of slots 133–144, the bar restriction of PTR, and the refused passive spell of Mists.
- A valid kind whose cursor setter refuses (no spell icon, no pet for a pet ability): natively the new action is stored and the cursor keeps it too. VERIFIED on Retail, INFERRED on PTR, Forever and Mists (answer 353, section 2). Here the setter never refuses, so the old action always comes to the cursor. Normal data should not reach this (INFERRED).
- Talent and PvP-talent pickups keep their payload without a native mode. WM54 Q3 selects Flyout 14 or a gated Spell 3 from talent-list membership, the talent's spell attributes, spell relationships and flyout records; the build 70391 export has no talent, PvP-talent, spell-relationship or flyout tables. Clearing a talent cursor emits the argument-less `CURSOR_CHANGED`.
- Mode 1's item-action eligibility sub-branch (appearance selection, class/subclass and native flags) is not modelled; only the use-spell and InventoryType disjuncts are.
- `PickupPlayerMoney(0)` returns before the setter. The setter's zero-amount branch (clear only when the mode is already Money, install nothing) is therefore not reached; the public wrapper's guards are UNKNOWN.
- The Spell setter's supplied clear-notification control is not modelled; its clear always notifies.
- PTR R29 establishes the `PickupAction`/`PlaceAction` event order above; callback re-entry and queued-event delivery timing remain unverified.
- A flyout action goes to the cursor with mode 14 and returns to a slot on each client (mode and pickup: VERIFIED, answer 353). `GetCursorInfo` gives `("flyout", flyoutID)`, INFERRED.
- Trade, mail and auction drops still release the cursor without the shared clear or its events.
- `C_EquipmentSet.PickupEquipmentSet` accepts any ID: the wrapper guards are UNKNOWN. `PlaceAction` does not place currency cursors on action slots.
- The simulator's pet book is an unordered set, so pet-book searches are misses: a spell only in the pet book projects slot 0 and `"spell"` instead of its pet slot and `"pet"`, and a category-1 pet action projects 0. Overrides are identity-only, so the override value is nil. Companion classification (the three-value `"companion"` tuple) is not modelled.
- `PickupPetAction` installs the slot's supplied word even when it is zero; native entry guards are UNKNOWN. The autocast writers that change the word's high flags (WM56) are not modelled.
- Macro 7 projects the picked-up index. Native matches a macro handle and follows the macro when slots move; the simulator has no handles.
- Modes 8, 10–11, 14–16 and 18–20 and their projections, guild-bank pickups, and the money storage read by `GetCursorMoney` are not modeled here.
- R37's shared merchant-cursor setter gate is UNKNOWN and is not modeled.

### R37 unknown paths

- UNKNOWN (R37; PTR 12.1.7.70668): `CursorHasItem()` on a merchant cursor is not specified and is not asserted.
- INFERRED (R37; PTR 12.1.7.70668): when the cursor already holds an owned item, the wrapper takes a separate route that is probably a sale. UNKNOWN (R37): its transaction, final cursor state and events are not established. The simulator's existing behavior is unchanged; no native-parity assertion is added.
- UNKNOWN (R37; PTR 12.1.7.70668): the same-item guard's final cursor state and events are not established. The simulator's existing behavior is unchanged; no native-parity assertion is added.

## Out of scope

- Do not model the R37 owned-item and same-item cases above or the native restriction error for action slots 133–144; the restriction-error details are not established.

### Retail mount pickup

VERIFIED pinned `MountJournalDocumentation.lua:504` declares `Pickup`; `CursorConstDocumentation.lua:144` declares `UICursorType.Mount` as 17. The values of the cursor and the action, the random favorite and the clients that hold a spell instead: see [mount journal lifecycle](mount-journal-lifecycle.md). An addon that calls `PlaceAction` in combat only empties the cursor: VERIFIED on Retail and Mists (clean room answer 315, A), INFERRED on Forever, Era and Anniversary, UNKNOWN on Wrath, which has no check here.
