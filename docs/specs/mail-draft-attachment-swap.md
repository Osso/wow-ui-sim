# Outgoing mail attachment swap

VERIFIED: Retail `Blizzard_MailFrame.toc:7–8` loads `MailFrame.xml:218–229`, whose click handler calls `ClickSendMailItemButton` in `MailFrame.lua:1165–1167`. `SendMailFrame_Update` reads the item texture, count and quality at `MailFrame.lua:960–985`.

## What it must do

- [ ] INFERRED: A left click with an item on the cursor places it in the selected outgoing slot. If occupied, the displaced item returns to the cursor with its quantity, source and owned payload intact.
- [ ] INFERRED (Warcraft Wiki and AddOn Studio, `clearItem`): Right click clears the attachment and only releases its lock. The cursor keeps its payload.
- [ ] INFERRED: Refresh the original mail attachment display and affected carried bag after the transfer.

## Implementation inventory

- `src/lua_api/globals/mail_verbs.rs` — draft transfers and notifications.
- `src/lua_api/state_types/collections.rs` — draft item ownership.

## Tests asserting this spec

- `tests/player_requests.rs::mail_attachment_click_swaps_owned_items`
- `tests/mail_verbs.rs`: release, locked item, replacement, refused send and send.

## Cancel and tab changes

- [ ] **VERIFIED (R88h201, Retail 70688):** Mailbox close releases selection locks by item identity and clears the outgoing slots. It does not place items into a destination bag slot. Switching from Send Mail to Inbox preserves the draft.
- [ ] **INFERRED (simulator mapping), all clients:** A bag item picked up for an outgoing attachment becomes a locked selection of that item at its source. Sending consumes the selected item, but Cancel only releases the selection. A later text-only message cannot send the canceled items.

- [ ] **INFERRED, all clients:** While an item is attached, pickup, split, use and a drop on its slot are refused. `ClearSendMail()`, a mailbox close and a right click need no free bag slot. A refused send keeps the draft and the lock.

- [ ] **INFERRED (R88h248, Forever):** Closing the mailbox cancels the outgoing draft and makes the attached stacks available again. A tab switch keeps them staged. After close and reopen, the compose fields have no stale attachment, and a text-only send cannot deliver a canceled stack.

Forever regression cases: `tests/fixtures/forever_ui_50/mail.lua` via `patch-tests/forever_runtime_contracts.rs`.

## Out of scope

- An item that is not from a bag slot, or a split part of a stack, cannot be attached; it stays on the cursor.

UNKNOWN: Native occupied-slot and event-order policy, updates that move or replace a selected item, delivered-mail item metadata, and server handling.
