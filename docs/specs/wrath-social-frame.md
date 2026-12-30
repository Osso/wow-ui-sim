# Wrath social frame

## What it must do

The Wrath social frame and the chat commands read and change the shared friend, ignore, who and guild models.

- [x] VERIFIED (FrameXML `FriendsFrame.lua:792`): `GetWhoInfo` returns name, guild, level, race, class, zone, classFileName; `SortWho` sorts by the column and a second call reverses it.
- [x] INFERRED: a who query filters the local rows by name or zone.
- [x] VERIFIED (FrameXML `FriendsFrame.lua:504`): `GetSelectedIgnore` returns 0 without a selection.
- [x] VERIFIED (FrameXML `FriendsFrame.lua:1409`, `StaticPopup.lua:1757`): `RemoveFriend` and `SetFriendNotes` take a list index or a name.
- [x] INFERRED: an accepted friend or ignore change prints the client's `ERR_FRIEND_*` or `ERR_IGNORE_*` line; an empty name does nothing.
- [x] INFERRED: a sent whisper returns as `CHAT_MSG_WHISPER_INFORM`, which the chat frame shows as "To [name]: text". Other chat types still print the raw text.
- [x] VERIFIED (FrameXML `ChannelFrame.lua`): joined channels show as display rows with a selectable roster; `GetChannelRosterInfo` returns name, owner, moderator, muted, active, enabled.
- [x] VERIFIED (FrameXML `RaidFrame.xml:205`): `ConvertToRaid` turns the party into a raid and the roster events follow.
- [x] VERIFIED (FrameXML `FriendsFrame.lua:1101`): the guild status of an online member is text; empty shows "Online".
- [x] INFERRED: a friend added in the session can be selected, although it has no GUID.
- [x] INFERRED: the guild roster sorts by name, rank or online state and keeps the selected member; notes and guild info text persist.
- [ ] VERIFIED (FrameXML `FriendsFrame.lua:1115`): the guild status of an offline member shows the time since the last login; `A_Admin.SetGuildMemberLastOnline` supplies it. Mists, Era and Anniversary use the same function.

## Not modeled

- Who rows are two fixed characters.
- Battle.net character blocks, voice mutes.
- UNKNOWN (also after clean-room 98): whether `SetGuildRosterShowOffline(false)` changes the counts of `GetNumGuildMembers` or the roster rows. VERIFIED on Retail and Forever: it returns two counts, the first count bounds the `GetGuildRosterInfo` index, and neither getter reads the flag directly. The classic clients keep a third count; their native return count is UNKNOWN. The simulator stores the flag and lists all members.
- Member level, class and zone.
- Guild disband, leader change, invite answers.
- Default zone channels and their headers: the list holds only joined channels.
- Channel voice and channel mute.

## Implementation inventory

- `src/lua_api/globals/real/wrath_globals/{social.rs,social_guild.rs,social_quest.rs}`.
- `src/c_api/c_friend_list_edit.rs`: shared list edits.
- `src/lua_api/globals/real/display_channels.rs`: channel rows and roster (`local_channel_api`).
- `src/wrath/compat_bootstrap.lua`: defaults for unmodeled queries.

## Tests asserting this spec

- `tests/wrath_social_frame.rs`, `tests/wrath_friends_legacy_contract.rs`.
