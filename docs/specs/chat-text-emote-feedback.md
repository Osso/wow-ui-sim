# Local chat text emote feedback

VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:451` declares `C_ChatInfo.PerformEmote`. Selected `Shared/ChatFrameEditBox.lua` passes the `Mainline/ChatEmoteConstants.lua` token and the text after the command. The edit box treats a true return as restricted. VERIFIED (R88h169): the trailing text is in the target-name slot, not a custom-text field; exact native Boolean outcomes or event contents are UNKNOWN.

## What it must do

- [ ] INFERRED: `/wave` and `/cheer` submit distinct local text through `CHAT_MSG_TEXT_EMOTE`, for the original General chat consumer. Do not append a second line directly to the frame.
- [ ] INFERRED: The local producer respects supplied chat lockdown state.

## How it works

- [Behavioral messaging](../admin-api/behavioral-messaging.md)

## Implementation inventory

- `src/c_api/c_chat_info/emotes.rs`: Recognized token text and ordinary chat notification.

## Tests asserting this spec

- `tests/visible_ui_17_emotes.rs`: Original Enter and General chat output, Retail and Forever.

## Known gaps (current cycle)

- UNKNOWN: Native exact text, token catalog expansion, target resolution and moderation.

## Out of scope

- Other token text, localization, animation and remote delivery.
