# Inbox attachment previews

The original Retail and Forever Inbox reads `GetInboxHeaderInfo` when it displays an envelope and when the pointer moves over it.

## What it must do

- [x] VERIFIED (R88h198): On Retail and Forever, a valid header returns 15 values. Return 8 is `nil` for no attachments, or the number of occupied attachment slots otherwise. The original tooltip omits the attachment heading for a plain letter and for a letter with money only.
- [x] VERIFIED (pinned consumer contract): Return 14 is the first attachment's stack quantity, not the number of attachments. Return 15 supplies the first attachment's item link to the same consumer's item-quality lookup. Empty mail has no preview quantity or link.
- [ ] INFERRED: `CanComplainInboxItem(index)` is true for the letter of another player: one that accepts a reply, was not returned and is not an auction invoice. The open letter then shows the button that reports it (`MailFrame.lua:520`).

## How it works

- [Inbox and mail-state boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/mail_probes.rs`: Inbox header projection from stored mail attachments.

## Tests asserting this spec

- `tests/mail_verbs.rs::only_the_letter_of_a_player_can_be_reported`
- `tests/forever_visible_ui_15.rs::original_inbox_hover_omits_attachment_heading_without_items`: plain letter and money-only letter.
- `tests/forever_visible_ui_15.rs::original_inbox_envelope_shows_first_attachment_stack_count`: first stacks of eight and 17, with one and two attachments respectively.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native link normalization.

## Out of scope

Mail delivery, claim settlement, and header changes for untested profiles.
