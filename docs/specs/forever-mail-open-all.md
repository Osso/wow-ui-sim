# Forever Open All mail

VERIFIED declaration: `MailInfoDocumentation.lua:51–57,118–121`; original consumer `MailFrame.lua:1526–1699`.

## What it must do

- [x] VERIFIED declaration: `MailInfoDocumentation.lua:25` of Mists, Era and Anniversary has the same function. `Classic/MailFrame.lua:1216` asks it before each retrieval, thus the Classic Open All button uses the same model.
- [x] INFERRED: `C_Mail.IsCommandPending` is true during synchronous retrieval and its notifications; it is false once that command returns.
- [x] The Open All button claims the supplied money and item stacks and returns to its enabled label.
- [ ] INFERRED: closing an active mailbox cancels the bulk operation via `MAIL_OPEN_ALL_CANCELED`.

## Implementation inventory

- `crates/sim-items/src/c_api/c_mail.rs`: retrieval lifecycle and query.
- `src/lua_api/globals/mail_verbs.rs`: existing inbox settlement calls.
- `crates/sim-event/src/valid_events.rs`: Forever event inventory.

## Tests asserting this spec

- `tests/forever_visible_ui_13.rs`: `original_open_all_mail_claims_money_and_distinct_stacks`.
- `tests/classic_chat_mail_pvp.rs`: `open_all_mail_takes_the_money_and_items_of_two_letters` (Mists, Era, Anniversary).

## Out of scope

- UNKNOWN: native asynchronous command latency and event order.
