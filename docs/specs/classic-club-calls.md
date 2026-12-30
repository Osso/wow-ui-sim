# Classic C_Club calls

Clients: Mists, Era, Anniversary. Wrath has no caller.

- `C_Club.ShouldAllowClubType(type)` answers as on Retail: Guild yes, Character and BattleNet by supplied state (both yes by default), others no. Callers: `CommunitiesList.lua:236,546`, `CommunitiesAddDialog.lua:10,23,123`. `A_Admin.SetClubTypeAllowed(type, allowed)` supplies it.
- `C_Club.SetAutoAdvanceStreamViewMarker(clubId, streamId)` records the stream of a known club whose view marker advances, as on Retail. Caller: `CommunitiesFrame.lua:1492`.
- `ToggleGuildFrame()` opens and closes the Communities window without a Lua error. For this the clients also have, with the Retail functions: `C_GuildInfo.AreGuildEventsEnabled` and `IsGuildReputationEnabled` (both `false` until supplied, see [guild](../admin-api/guild.md)), `C_ClubFinder.GetRecruitingClubInfoFromClubID`, `C_Club.SetAvatarTexture`, and the stream and presence calls `FocusStream`, `UnfocusStream`, `FocusCommunityStreams`, `UnfocusAllStreams`, `SetClubPresenceSubscription`, `ClearClubPresenceSubscription`, `ClearAutoAdvanceStreamViewMarker`, `Flush`.
- The clients have the Retail functions for creating, editing and leaving communities, streams, [invitations](club-self-invitations.md), [tickets and settings](club-ticket-settings.md), favorites, notification filters and message deletion, over the same state. `SendTitleFriendRequest` stays modern.
- VERIFIED (`ClubDocumentation.lua`): `Enum.ClubStreamType.Other` is 3 here and 4 on the modern clients. A created stream has this type.
- INFERRED: the Retail rules hold on these clients.

Tests: `tests/classic_club_calls.rs`, `tests/api_gaps50_communities.rs`.
