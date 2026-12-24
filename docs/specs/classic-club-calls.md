# Classic C_Club calls

Clients: Mists, Era, Anniversary. Wrath has no caller.

- `C_Club.ShouldAllowClubType(type)` answers as on Retail: Guild yes, Character and BattleNet by supplied state (both yes by default), others no. Callers: `CommunitiesList.lua:236,546`, `CommunitiesAddDialog.lua:10,23,123`. `A_Admin.SetClubTypeAllowed(type, allowed)` supplies it.
- `C_Club.SetAutoAdvanceStreamViewMarker(clubId, streamId)` records the stream of a known club whose view marker advances, as on Retail. Caller: `CommunitiesFrame.lua:1492`.
- INFERRED: the Retail rules hold on these clients.

Test: `tests/classic_club_calls.rs`.
