# Inbox payload claims

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [ ] An attachment claim must transfer the supplied item and count into a player bag; a money claim must credit the supplied copper balance before clearing the source. A failed bag insertion retains the attachment.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/lua_api/globals/mail_verbs.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::inbox_claim_reaches_bag_and_balance`

## Known gaps (current cycle)

- [ ] Exact consumer proof pending.

## Out of scope

Native server validation and exact event timing.
