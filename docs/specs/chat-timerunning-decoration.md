# Timerunning chat decoration

- INFERRED (R88h123): `A_Admin.SetChatTimerunningPlayer(playerGUID, enabled)` supplies the per-sender chat decoration membership for Retail and Forever. The query returns false for unsupplied GUIDs; the local active season does not decide this observation. Native GUID validation, secret handling and membership policy are UNKNOWN.
- VERIFIED (both pinned Retail and Forever caches): `ChatInfoDocumentation.lua:406–418` declares the query, and selected `Blizzard_ChatFrameBase/Shared/ChatFrameUtil.lua:1095–1099` in both profiles adds the timerunning icon on true.
- Test: `social_restriction_consumers::original_chat_sender_decoration_reads_supplied_timerunning_membership` checks the icon, another GUID, and removal.
