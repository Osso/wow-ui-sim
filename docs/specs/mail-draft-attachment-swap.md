# Outgoing mail attachment swap

VERIFIED: Retail `Blizzard_MailFrame.toc:7–8` loads `MailFrame.xml:218–229`, whose click handler calls `ClickSendMailItemButton` in `MailFrame.lua:1165–1167`. `SendMailFrame_Update` reads the item texture, count and quality at `MailFrame.lua:960–985`.

## What it must do

- [ ] INFERRED: A left click with an item on the cursor places it in the selected outgoing slot. If occupied, the displaced item returns to the cursor with its quantity, source and owned payload intact.
- [ ] VERIFIED (Retail, Mists; clean room 122): Right click (`clearItem`) clears the attachment, releases its lock and sends `MAIL_SEND_INFO_UPDATE`. The cursor keeps its payload.
- [ ] VERIFIED (Retail, Mists; clean room 122): A left click with an empty cursor picks the attachment up: `CURSOR_CHANGED`, then `MAIL_SEND_INFO_UPDATE`, and no unlock event.
- [ ] VERIFIED (Retail, Mists; clean room 121): An attach to an empty slot sends `MAIL_SEND_INFO_UPDATE` before and after the cursor clear.
- [ ] VERIFIED (Retail, Mists; clean room 260): A replacement sends `MAIL_SEND_INFO_UPDATE`, `CURSOR_CHANGED` for the cleared cursor, `CURSOR_CHANGED` for the old attachment, `MAIL_SEND_INFO_UPDATE`, and no lock event. `ACTIONBAR_HIDEGRID` and `ACTIONBAR_SHOWGRID` can come before the two cursor events. A later `ClearCursor()` unlocks the source of the old attachment. INFERRED: if the old attachment is no longer in its slot, the cursor is only cleared.
- [ ] VERIFIED (Retail, Mists; clean room 122): `GetSendMailItem` reads the count of the source stack. INFERRED: a split part attaches the whole source stack without an error.
- [ ] VERIFIED (Retail, Mists; clean room 122): A refused item stays on the cursor.
- [ ] INFERRED: Refresh the original mail attachment display and affected carried bag after the transfer.

## Implementation inventory

- `src/lua_api/globals/mail_verbs.rs` — draft transfers and notifications.
- `src/lua_api/state_types/collections.rs` — draft item ownership.

## Tests asserting this spec

- `tests/player_requests.rs::mail_attachment_click_swaps_owned_items`
- `tests/mail_verbs.rs`: release, locked item, replacement, refused send, send, and the refund request.
- `tests/mail_refund_dialog.rs`: the accept and cancel buttons of the stock dialog `CONFIRM_MAIL_ITEM_UNREFUNDABLE`.

## Cancel and tab changes

- [ ] **VERIFIED (R88h201, Retail 70688):** Mailbox close releases selection locks by item identity and clears the outgoing slots. It does not place items into a destination bag slot. Switching from Send Mail to Inbox preserves the draft.
- [ ] **VERIFIED (Retail, Mists; clean room 121):** `ClearSendMail()` clears attachments and amounts. It sends `ITEM_LOCK_CHANGED` and `ITEM_UNLOCKED` for each released item, then `SEND_MAIL_MONEY_CHANGED`, `SEND_MAIL_COD_CHANGED` and `MAIL_SEND_SUCCESS`, also for an empty letter.
- [ ] **VERIFIED (Retail, Mists; clean room 121):** A mailbox close sends `SECURE_TRANSFER_CANCEL`, releases the letter without those three events, then sends `PLAYER_INTERACTION_MANAGER_FRAME_HIDE` for 17 and for 0. Wrath sends only `MAIL_CLOSED` (INFERRED).
- [ ] **INFERRED (simulator mapping), all clients:** A bag item picked up for an outgoing attachment becomes a locked selection of that item at its source. Sending consumes the selected item, but Cancel only releases the selection. A later text-only message cannot send the canceled items.

- [ ] **INFERRED, all clients:** While an item is attached, pickup, split, use and a drop on its slot are refused. `ClearSendMail()`, a mailbox close and a right click need no free bag slot. A refused send keeps the draft and the lock.

- [ ] **INFERRED (R88h248, Forever):** Closing the mailbox cancels the outgoing draft and makes the attached stacks available again. A tab switch keeps them staged. After close and reopen, the compose fields have no stale attachment, and a text-only send cannot deliver a canceled stack.

Forever regression cases: `tests/fixtures/forever_ui_50/mail.lua` via `patch-tests/forever_runtime_contracts.rs`.

## Refund request

An attach of an item with refund time left asks the player first. Evidence: clean room 281. The rules are VERIFIED for Retail and Mists, and INFERRED for Wrath, Era and Anniversary; Forever and PTR show no difference in the request logic.

- [ ] A purchase writes the refund record with the current clock, the price and the extended cost of one item. Retail, PTR and Forever: for an offer with `C_MerchantFrame.IsMerchantItemRefundable`, which the host supplies. INFERRED for Mists, Era, Anniversary and Wrath (patch notes 3.1): for an item that does not stack and has an extended cost. UNKNOWN: when the server sends the record.
- [ ] One flag serves the whole letter. It does not hold a slot.
- [ ] The test uses the refund record and the time of `C_Container.GetContainerItemPurchaseInfo`: `expiration - clock + 7200 > 0`. Trade time does not count.
- [ ] The slot is filled and the bag item is locked when `MAIL_LOCK_SEND_ITEMS(slot, itemLink)` comes, and the cursor still holds the item. Then follow `MAIL_SEND_INFO_UPDATE`, the cursor clear and `MAIL_SEND_INFO_UPDATE`.
- [ ] While the request is open, each attach and each replacement fails with `ERR_CLIENT_LOCKED_OUT`. The slots and the cursor do not change. `SendMail` is not refused.
- [ ] `RespondMailLockSendItem(slot, keepItem)` with a true second value only closes the request. With false or nil it also empties the slot of the caller: `ITEM_LOCK_CHANGED`, `ITEM_UNLOCKED`, `MAIL_SEND_INFO_UPDATE`. An empty or unknown slot gives only the update. `MAIL_UNLOCK_SEND_ITEMS` is last in both cases.
- [ ] Without an open request the function does nothing. A slot that is not a number is always a usage error and keeps the request. A numeric string is accepted (INFERRED), and a fraction is cut toward zero.
- [ ] A right click or a pickup of the item keeps the request open. `ClearSendMail()`, a mailbox close, a sent letter and a UI reload close it without `MAIL_UNLOCK_SEND_ITEMS`.
- [ ] UNKNOWN: whether the native flag clears before or after the events of the answer. The simulator clears it first, so an answer from a handler does nothing.

## Out of scope

- An item that is not from a bag slot cannot be attached; it stays on the cursor.
- The refund of an extended cost gives nothing back: `ContainerRefundItemPurchase` settles only a money price.
- The use of a bag item with the mailbox open does not attach it (the client does; INFERRED, clean room 281).
- UNKNOWN and not sent: `ACTION_USABLE_CHANGED`, `IMMERSIVE_INTERACTION_END`. The unlabeled clients follow Retail and Mists (INFERRED).

UNKNOWN: Updates that move or replace a selected item, delivered-mail item metadata, and server handling.
