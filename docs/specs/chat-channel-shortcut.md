# Server channel shortcut

VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:131–143,239` declares distinct server-channel shortcut and General channel ID queries. Retail `Blizzard_ChatFrameBase.toc:33` selects `Mainline/ChatFrameUtilOverrides.lua:114–125`.

## What it must do

- [ ] INFERRED: The host supplies a shortcut per server channel identifier. Unsupplied identifiers return an empty string.
- [ ] INFERRED: A known General server channel ID does not require the player to have joined it. The original graduation message shows the supplied channel's shortcut.

## Implementation inventory

- `src/c_api/c_chat_info/channel_observations.rs`: host catalog.
- `src/lua_api/globals/channel_verbs.rs`: separate local-ID and server-ID publishers.
- `tests/social_restriction_consumers.rs`: original consumer proof.

## Known gaps

- UNKNOWN: native catalog inputs, default shortcuts and invalid-ID behavior.
