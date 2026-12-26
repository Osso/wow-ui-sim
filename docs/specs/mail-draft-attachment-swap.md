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
- `tests/mail_verbs.rs`: release, locked item, replacement, refused send and send.

## Cancel and tab changes

- [ ] **VERIFIED (R88h201, Retail 70688):** Mailbox close releases selection locks by item identity and clears the outgoing slots. It does not place items into a destination bag slot. Switching from Send Mail to Inbox preserves the draft.
- [ ] **VERIFIED (Retail, Mists; clean room 121):** `ClearSendMail()` clears attachments and amounts. It sends `ITEM_LOCK_CHANGED` and `ITEM_UNLOCKED` for each released item, then `SEND_MAIL_MONEY_CHANGED`, `SEND_MAIL_COD_CHANGED` and `MAIL_SEND_SUCCESS`, also for an empty letter.
- [ ] **VERIFIED (Retail, Mists; clean room 121):** A mailbox close sends `SECURE_TRANSFER_CANCEL`, releases the letter without those three events, then sends `PLAYER_INTERACTION_MANAGER_FRAME_HIDE` for 17 and for 0. Wrath sends only `MAIL_CLOSED` (INFERRED).
- [ ] **INFERRED (simulator mapping), all clients:** A bag item picked up for an outgoing attachment becomes a locked selection of that item at its source. Sending consumes the selected item, but Cancel only releases the selection. A later text-only message cannot send the canceled items.

- [ ] **INFERRED, all clients:** While an item is attached, pickup, split, use and a drop on its slot are refused. `ClearSendMail()`, a mailbox close and a right click need no free bag slot. A refused send keeps the draft and the lock.

- [ ] **INFERRED (R88h248, Forever):** Closing the mailbox cancels the outgoing draft and makes the attached stacks available again. A tab switch keeps them staged. After close and reopen, the compose fields have no stale attachment, and a text-only send cannot deliver a canceled stack.

Forever regression cases: `tests/fixtures/forever_ui_50/mail.lua` via `patch-tests/forever_runtime_contracts.rs`.

## Out of scope

- An item that is not from a bag slot cannot be attached; it stays on the cursor.
- Gap: an attach of an item with refund or trade time left (INFERRED meaning) sends `MAIL_LOCK_SEND_ITEMS` before the first update (VERIFIED, clean room 260). The simulator does not send it: the original dialog answers with `RespondMailLockSendItem`, whose result is UNKNOWN, and without it the letter stays locked.
- UNKNOWN and not sent: `ACTION_USABLE_CHANGED`, `IMMERSIVE_INTERACTION_END`. The unlabeled clients follow Retail and Mists (INFERRED).

UNKNOWN: Updates that move or replace a selected item, delivered-mail item metadata, and server handling.
