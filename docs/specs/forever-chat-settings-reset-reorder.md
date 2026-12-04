# Forever chat settings reset and channel ordering

VERIFIED: Camelot 70707 `ChatInfoDocumentation.lua:512,579–587` declares `ResetDefaultZoneChannels` and `SwapChatChannelsByChannelIndex`. Selected `Blizzard_ChatFrame.toc:28,32` and `Mainline/ChatConfigFrame.lua:1944–1948,2269–2295,2325–2327` consume these endpoints; selected `Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.lua:1862–1903` also calls the legacy `ResetChatWindows(fontSize)`.

## What it must do

- [ ] **INFERRED:** Accepting Chat Defaults restores modeled default window presentation/layout and replaces custom message subscriptions with the shared Retail R88h165 routing defaults. Custom colors are cleared. It routes available supplied zone memberships to General, without inventing regional memberships or leaving custom joined channels.
- [ ] **INFERRED:** Swap actual joined-channel records at two valid one-based joined indices, preserve selected identity and channel-specific palette, and publish updated channel/window observations. Invalid or identical indices do not change state. The separate group/header display projection follows [R88h137-backed display-channel contract](local-display-channels.md), not the joined-channel order.

## Implementation inventory

- `src/lua_api/globals/chat_window_verbs.rs` — reset persistent local chat-window records.
- `src/c_api/chat_channel_settings.rs` — zone-channel routing and channel reorder.

## Tests asserting this spec

- `tests/forever_visible_ui_12.rs` — original confirmation and both original move helpers with distinct channels and colors.

## Out of scope

VERIFIED (R88h165 §§5–7): both original UIs swap indexed colors before requesting the joined-channel swap, and full reset requests General 1, Combat Log 2 and conditional Voice 3. The Forever 70707 image contains the same 72 named RGB triples as Retail 70688; whether the Forever reset applies them and the Forever routing masks remain UNKNOWN. Zone availability, swap durability and notification order remain UNKNOWN. The existing Forever scenario defaults remain INFERRED.
