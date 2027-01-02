# Inbox payload claims

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] An attachment claim must transfer the supplied item and count into a player bag; a money claim must credit the supplied copper balance before clearing the source. A failed bag insertion retains the attachment.

- [ ] INFERRED: Accepting the original COD prompt debits the supplied quote once per message, transfers the selected attachment, and clears the COD amount. Cancel, insufficient money, and failed bag insertion leave the priced attachment and balance unchanged. The original confirmed auto-loot route uses the same settlement policy.
- VERIFIED: The pinned Forever `Blizzard_StaticPopup_Game/GameDialogDefs.lua:960–973` calls `TakeInboxItem` only on Accept; the mailbox presents the price before that call.

## Retail single attachment

- [x] **INFERRED (R88h243):** A valid attachment claim with no space leaves the attachment available and reports `ERR_INV_FULL` through `UI_ERROR_MESSAGE`. After the player frees one general bag slot, clicking the same attachment transfers the item and clears it from the message.
- **VERIFIED:** Retail `Blizzard_MailFrame.toc:5–8` selects `MailFrame.xml:252–258` and the non-COD click in `MailFrame.lua:913–924`. `SystemDocumentation.lua:189–197` declares `UI_ERROR_MESSAGE`. R88h243 verifies the click and existing error metadata, not the error produced by the server or the native retry outcome.
- `tests/ui_fix_69.rs` uses the original sword and helm attachment buttons. Outgoing mail retains its existing behavior.

## Failure event

- `MAIL_FAILED` comes from the server's mail result, never from a refusal by the client itself. VERIFIED: Retail, Forever, PTR and Mists. UNKNOWN: Wrath, Era and Anniversary.
- [ ] A refused `SendMail` sends `MAIL_FAILED(nil)`; Wrath sends no argument. VERIFIED: `MailInfoDocumentation.lua` declares one optional `itemID` on the six documented clients, and the Wrath `FrameXML/MailFrame.lua:72` reads no argument. INFERRED: a refused send has no item.
- [ ] `SendMail` does not test the price in the client (VERIFIED: Mists and Retail, clean room request 109). INFERRED: the server refuses a price above the balance. Mists then sends the `ERR_NOT_ENOUGH_MONEY` error and `MAIL_FAILED(nil)`; Retail, Forever and PTR send them in the opposite order. The money and the draft stay. UNKNOWN: the error on Wrath, Era and Anniversary; the simulator sends none there.
- [ ] A claim that the full bags refuse sends `MAIL_FAILED(itemID)` with the attachment item, for `TakeInboxItem` and `AutoLootMailItem`, also with a COD price, except on Wrath. VERIFIED: the server refuses it for `TakeInboxItem`; INFERRED for `AutoLootMailItem`. VERIFIED: the Open All handlers (Retail `MailFrame.lua:1339-1343`, Mists `Classic/MailFrame.lua:1203`) skip the item with that ID. INFERRED: the argument for a refused claim.
- [ ] Order: Retail, Forever and PTR send `MAIL_FAILED` and then `UI_ERROR_MESSAGE`; Mists sends `UI_ERROR_MESSAGE` first (VERIFIED). INFERRED: the error is `ERR_INV_FULL`. UNKNOWN: the error on Wrath, Era and Anniversary; the simulator sends none there.
- [ ] A COD claim without enough money sends only the `ERR_NOT_ENOUGH_MONEY` error. VERIFIED: Mists for both functions, Retail for `AutoLootMailItem`. INFERRED: Forever, PTR, and `TakeInboxItem` on Retail; there a refusal by the server is `MAIL_FAILED(itemID)` (VERIFIED), which the simulator does not produce. UNKNOWN: Wrath, Era and Anniversary; the simulator sends nothing there.
- Tests: `tests/mail_verbs.rs`.

## Money of a letter

VERIFIED on Mists and Retail (clean room request 109) unless a line says otherwise, INFERRED on the other clients.

- [ ] `SetSendMailMoney(amount)` with an amount above the balance sends the `ERR_NOT_ENOUGH_MONEY` error, returns false and keeps the stored amount. It sends no `MAIL_FAILED` and no `SEND_MAIL_MONEY_CHANGED`. The postage is not a part of this test.
- [ ] Another amount is stored, sends `SEND_MAIL_MONEY_CHANGED` and returns true. INFERRED on Retail. VERIFIED: the Wrath `StaticPopup.lua:839` reads the result.
- [ ] An affordable amount of 10,000,000,000 copper or more returns false without an event. On Retail, Forever and PTR the limit is 100,000,000,000 (INFERRED: that amount itself is refused).
- [ ] `GetSendMailPrice()` is the stored money plus 30 copper per attachment, and at least 30. `SendMail` takes that price.
- [ ] INFERRED: the vendor Send button ignores a refused amount (VERIFIED: Retail `MailFrame.lua:929-947`), so the letter leaves with its items, without money, and costs only the postage.
- Gap: on PTR and the four Classic clients the stored money stays after the mailbox closes. Native behavior: UNKNOWN.
- The Lua error number is 43 on Mists (VERIFIED), Era and Anniversary, and 48 on Retail ([game error numbers](game-error-numbers.md)).
- Not modeled: `SECURE_TRANSFER_CONFIRM_SEND_MAIL` before the send to an untrusted recipient.
- Tests: `tests/mail_verbs.rs`.

## Close

- [ ] `CloseMail()` does nothing without an open mailbox, also on a second call. VERIFIED: Retail, Forever, PTR and Mists. INFERRED: Wrath, Era and Anniversary.
- [ ] `CloseMail()` and `C_PlayerInteractionManager.ClearInteraction(MailInfo)` use one close path. Before the event, each client clears the draft and its item locks (VERIFIED on Retail, INFERRED on the others); Forever also cancels Open All.
- [ ] A real close ends the `MailInfo` interaction and sends `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(17)`; the vendor `PlayerInteractionFrameManager` hides the frame from it. VERIFIED on Mists (5.5.4.70631); INFERRED on the other clients except Wrath.
- [ ] On Mists `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(0)` follows it on each close path (VERIFIED). The vendor manager has no row for type 0 and ignores it. Opening sends `MAIL_SHOW()`, then `PLAYER_INTERACTION_MANAGER_FRAME_SHOW(17)` (VERIFIED). INFERRED: Era and Anniversary do the same; they load the same manager file.
- [ ] On Wrath a real close sends `MAIL_CLOSED`. VERIFIED: `FrameXML/MailFrame.lua:30,79` is the only vendor file that listens to it. INFERRED: the other clients never send it.
- [ ] INFERRED: a `CloseMail()` call from the close event sends no second event.
- `CloseInbox` is not a native function (VERIFIED on the same four builds), so the simulator does not publish it.
- Tests: `tests/mail_verbs.rs`.

## Forever inbox reads

- [x] VERIFIED (R88h203): a valid unread `GetInboxText(index)` read can set the header's `wasRead` bit before returning. INFERRED: the simulator applies that transition to the selected record on a body read and refreshes its unread-sender projection. Reading headers does not mark mail read. The simulator uses the original click handler's inbox refresh; native `MAIL_INBOX_UPDATE` timing is UNKNOWN.
- VERIFIED (Forever 70707): `Blizzard_MailFrame.toc:5–8` selects `MailFrame.lua:340,370–388,459–472,781–782`, which reads the body and refreshes the selected row through the inbox model.

## Forever Copy Letter

- [x] VERIFIED (R88h203): return 11 of `GetInboxHeaderInfo` reflects successful copying; return 4 of `GetInboxText` reflects eligibility and is false after copying. Only the selected record changes. Copy does not clear the body, claim money or attachments, or delete the inbox entry. The original reader may delete a payload-free copied letter when it closes (`MailFrame.lua:573–588`).
- [x] INFERRED host contract: a supplied eligible, nonempty letter can create one nonstacking, readable Plain Letter in a free general bag slot. Store the selected body, sender and subject with that item.
- [ ] INFERRED: if no slot is free, leave the inbox and inventory unchanged. Exact server eligibility, delivery timing, full-bag response and native item identity are UNKNOWN.
- VERIFIED (Forever 70707): `MailFrame.lua:766–784,987–992` consumes the flags and `MailFrame.xml:1245–1258` binds `TakeInboxTextItem(index)`. The selected `Blizzard_UIPanels_Game.toc:131–132` loads the original `Mainline/ItemTextFrame.lua:3–7,31–36,83–132,174–211` and XML; these call the existing legacy item-text APIs. No matching names occur in Forever's generated API documentation. Pinned `Item.csv` and `ItemSparse.csv` row 8383 identify the simulator's Plain Letter item (CSV SHA-256 `8b30348d54e54b6ee3ce4ff1ff46ac600f9b5c07290944330aa1d26045515539` and `618874efe2230345931ed7fd1937e42673f0b1135d2f3f9c1c9289be30512359`).

## Retail Copy Letter

- VERIFIED (R88h214): `GetInboxHeaderInfo` positions 9 and 11 are independent Boolean flags; 11 reports copied text, not body presence. `GetInboxText` position 4 reports takeability. Retail publishes `TakeInboxTextItem` (`data/project/secure-publication/retail-12-1-5-70688.csv:6511`); the selected `Blizzard_MailFrame.toc:5–8`, `MailFrame.lua:403–426,530–546,752–756`, and `MailFrame.xml:1224–1239` consume these flags.
- INFERRED: reading marks the selected letter read without copying it; an eligible uncopied letter survives Close. Copy creates a readable owned Plain Letter, sets copied state only after insertion, and refreshes the reader; Close may then delete a payload-free copied letter. Ineligible text remains distinct from copied text and attachments. The Retail catalog identity for the copied letter and server settlement timing are UNKNOWN; reuse the existing Forever Plain Letter model.
- Tests: `tests/retail_visible_ui_43.rs` exercises the original Close and Copy actions with distinct letters and attachment controls.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/mail_verbs.rs` and `mail_probes.rs`: settlement and the inbox Lua reads.
- `src/lua_api/globals/real/interaction_dialogs/item_text.rs`: copied text tied to the owned item and read through the existing reader.

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::inbox_claim_reaches_bag_and_balance`
- `tests/visible_ui_cod.rs::original_cod_confirmation_settles_bag_and_wallet`
- `tests/forever_trade_and_letters.rs`: two envelope reads check the selected and untouched rows; two copy routes preserve distinct body text and reject money-only and ineligible text mail.

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

UNKNOWN: Native sender remittance, multiple-attachment settlement, server validation, and exact event timing.

## Letter stationery

Source: clean-room answer 447 (static analysis of Retail, PTR, Mists and Forever). Era, Anniversary and Wrath follow it (ASSUMPTION) unless a line says otherwise.

- [ ] Each mail keeps one stationery number. The `Stationery` table of the client gives its item and two images (`tools/gen_stationery.py`). For Wrath the table is that of 3.4.3: INFERRED for 3.3.5a.
- [ ] `GetInboxText` gives the file IDs of the left and the right image of the row (VERIFIED). Wrath gives a name.
- [ ] A letter with number 61 is that of a game master: `isGM` is true, `canReply` and `isTakeable` are false. The number decides, not a flag of the row (VERIFIED).
- [ ] A normal letter has number 41, mail of the auction house 62. The numbers are those of AzerothCore's `MailStationery`; INFERRED for the native clients.
- [ ] `A_Admin.AddMail` takes the number as its last argument and refuses one that the table of the client does not have.

## Inbox reads

Same source and labels. Wrath keeps its own return lists.

- [ ] `packageIcon` is nil without an attachment, the icon of the only attachment, or the icon of item 6253 for two or more (VERIFIED). Wrath too.
- [ ] `GetInboxHeaderInfo` gives 15 values on each client except Wrath. `textCreated` reports copied text (VERIFIED). The last value is a link on Retail, PTR and Forever, and an item ID on the Classic clients (INFERRED from the name `firstItemID` in their `MailFrame.lua:174`).
- [ ] An index without a mail gives nil x4, 0, 0, 0, nil x8 (VERIFIED). `GetInboxText` gives no values there, and an error for an index that is no number.
- [ ] `GetInboxText` marks the mail read. `isTakeable` is true for text that is not copied yet.
- [ ] `TakeInboxTextItem` exists on each client: the letter button of each vendor `MailFrame.xml` calls it. It puts a Plain Letter (8383) in a free bag slot and sets `textCreated`. Gap: on the Classic clients and Wrath that letter cannot be read, because they have no item text model.
- Tests: `tests/test_mail.rs`, `tests/wrath_world_trade/mail.rs`.
