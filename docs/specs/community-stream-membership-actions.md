# Community stream, preference and membership actions

Retail and WoW Forever community panels manage subscribed clubs, incoming invitations and streams through `C_Club`. Both profiles declare the same signatures in pinned `Blizzard_APIDocumentationGenerated/ClubDocumentation.lua`.

## What it must do

- [x] `CreateStream` (line 141), `EditStream` (301), and `DestroyStream` (213) change the subscribed club's own stream records. Each new custom stream has a distinct ID; nil edit arguments preserve fields; destruction removes that stream and its notification/focus state. The original stream dialog and delete confirmation read these records.
- [x] `SetClubStreamNotificationSettings` (1108) updates the supplied stream filters. `SetSocialQueueingEnabled` (1143) updates the club's `socialQueueingEnabled` field. The original notification settings dialog saves both and reads them again.
- [x] `GetInvitationInfo` (546) returns the supplied incoming invitation for its club ID or nil. `AcceptInvitation` (11) removes it and joins that club; `DeclineInvitation` (174) removes it without joining. The original invitation frame displays and acts on either result.
- [x] `SetFavorite` (1131) sets or clears the club's `favoriteTimeStamp`, which the original `CommunitiesListMixin:IsClubFavorite` reads. `LeaveClub` (894) removes a subscribed non-owner community; `DestroyClub` (186) removes an owned community. Both original confirmation dialogs act on the selected club.
- [x] `C_Club.AddClubStreamChatChannel` (ClubDocumentation.lua:23) registers the selected stream's channel in the shared chat channel list; `C_ChatInfo.GetClubStreamIDs` (ChatInfoDocumentation.lua:209) enumerates registered stream channels for the club. The original chat window add and club-removal handlers route and remove these channels. The query remains available during `CLUB_REMOVED` before channel membership is discarded. `AddChatWindowChannel` returns the modeled zone-channel ID, and `GetChatWindowChannels` returns alternating name and zone-channel ID values as consumed by `ChatFrame:RegisterForChannels`.
- [ ] Restricted membership and stream-management mutations must not change state. Documented events use the specified club, stream or invitation ID; the updated state is available from the corresponding queries before the event.

**INFERRED:** The simulator completes supplied invitation and management actions locally; acceptance uses the inviter and leaders already present in the snapshot plus the local member. Owner and leader roles manage custom (`ClubStreamType.Other`) streams; the owner destroys the club and non-owners can leave. Notification writes update only supplied stream IDs. Favorites use server-time seconds and streams use the existing simulated creation-time microsecond convention. Native service completion, exact privilege and timestamp behavior, and event order are not established.

## How it works

- [Club membership contract](club-membership.md)
- [Club unread state contract](club-unread.md)
- [Self-invitations](club-self-invitations.md)

## Implementation inventory

- `src/c_api/club_changes.rs` — actions on the existing club, stream and incoming invitation snapshots.
- `crates/sim-social/src/c_api/club_chat_channels.rs` — registered community chat channels and cleanup.
- `src/c_api/c_chat_info.rs` — publishes the chat stream ID query.
- `src/lua_api/globals/chat_window_verbs.rs` — returns the modeled zone channel ID for the original chat-window consumer.
- `crates/sim-base/src/c_api/club_model.rs` — stream ID allocation, management privileges, club metadata.
- `crates/sim-social/src/c_api/club_members.rs` — club query projection and shared mutation/event boundaries.
- `src/c_api/club_self_invitations.rs` — shared invitation projection.

## Tests asserting this spec

- `tests/api_gaps50_communities.rs` — original notification dialog, invitation frame, favorite predicate, confirmation callbacks and chat window routing/removal, with distinct clubs and stream rows.

## Known gaps (current cycle)

- [ ] Native timing, policy and invalid-input semantics are unverified.

## Out of scope

- External community service requests, text validation, delivery of chat messages and server-side membership discovery.
