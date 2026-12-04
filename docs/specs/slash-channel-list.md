# Slash channel lists

VERIFIED (R88h174 §7, Retail 70688 and Forever 70707): Both builds register `ListChannels()` and `ListChannelByName(channel)`. The selected Forever `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:953–959` calls them for `/chatlist`. The named function accepts a string or numeric text and submits a request on a connection; it does not return a roster synchronously.

## What it must do

- [ ] INFERRED: Bare `/chatlist` displays the simulator's joined channels; the named route displays the modeled members of the chosen channel via chat output, not Lua return values.

## How it works

- [Chat channel roster](forever-chat-channel-roster.md)

## Implementation inventory

- `src/lua_api/globals/channel_verbs.rs` reads the existing channel model and publishes the visible list.

## Tests asserting this spec

- `tests/visible_ui_slash.rs::original_chatlist_lists_joined_and_named_channels`

## Known gaps (current cycle)

- [ ] UNKNOWN: Native server response timing, roster visibility and disconnected behavior. The simulator publishes a local response from a supplied channel snapshot.

## Out of scope

Native server transport and membership privacy policy.
