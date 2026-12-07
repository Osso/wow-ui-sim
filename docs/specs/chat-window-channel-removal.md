# Chat window channel removal

VERIFIED: Both pinned `Blizzard_ChatFrameBase/Shared/ChatFrame.lua:171–194` consumers call `RemoveChatWindowChannel` to unsubscribe a chat window. Retail secure publication CSV lists the global at line 6231. The selected chat window refresh in `Mainline/ChatFrameOverrides.lua:118–131` reads `GetChatWindowChannels`.

## What it must do

- [ ] INFERRED: Unchecking a subscription removes that channel from the selected chat window, without leaving the joined channel or removing the other subscriptions.
- [ ] INFERRED: A subsequent `UPDATE_CHAT_WINDOWS` refresh preserves the changed subscriptions in the original channel settings.

## Tests asserting this spec

- `tests/auction_chat_consumer_regressions.rs`: `original_channel_unsubscribe_survives_refresh` removes two distinct channels from ChatFrame1 in separate fixtures, then refreshes the original settings.

## Out of scope

- UNKNOWN: Native case normalization, event ordering and persistence across game sessions.
