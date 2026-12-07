# Inbox payload claims

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [x] An attachment claim must transfer the supplied item and count into a player bag; a money claim must credit the supplied copper balance before clearing the source. A failed bag insertion retains the attachment.

- [ ] INFERRED: Accepting the original COD prompt debits the supplied quote once per message, transfers the selected attachment, and clears the COD amount. Cancel, insufficient money, and failed bag insertion leave the priced attachment and balance unchanged. The original confirmed auto-loot route uses the same settlement policy.
- VERIFIED: The pinned Forever `Blizzard_StaticPopup_Game/GameDialogDefs.lua:960–973` calls `TakeInboxItem` only on Accept; the mailbox presents the price before that call.

## Forever inbox reads

- [ ] VERIFIED (R88h203): a valid unread `GetInboxText(index)` read can set the header's `wasRead` bit before returning. INFERRED: the simulator applies that transition to the selected record on a body read and refreshes its unread-sender projection. Reading headers does not mark mail read. The simulator uses the original click handler's inbox refresh; native `MAIL_INBOX_UPDATE` timing is UNKNOWN.
- VERIFIED (Forever 70707): `Blizzard_MailFrame.toc:5–8` selects `MailFrame.lua:340,370–388,459–472,781–782`, which reads the body and refreshes the selected row through the inbox model.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/mail_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::inbox_claim_reaches_bag_and_balance`
- `tests/visible_ui_cod.rs::original_cod_confirmation_settles_bag_and_wallet`
- `tests/forever_trade_and_letters.rs`: two envelope reads check the selected and untouched rows.

## Known gaps (current cycle)

None identified by the first Forever exact test run; final profile proof is recorded in the lane handoff.

## Out of scope

UNKNOWN: Native sender remittance, multiple-attachment settlement, server validation, and exact event timing.
