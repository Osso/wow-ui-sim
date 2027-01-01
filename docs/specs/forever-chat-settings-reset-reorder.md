# Forever chat settings reset and channel ordering

VERIFIED: Camelot 70707 `ChatInfoDocumentation.lua:512,579–587` declares `ResetDefaultZoneChannels` and `SwapChatChannelsByChannelIndex`. Selected `Blizzard_ChatFrame.toc:28,32` and `Mainline/ChatConfigFrame.lua:1944–1948,2269–2295,2325–2327` consume these endpoints; selected `Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.lua:1862–1903` also calls the legacy `ResetChatWindows(fontSize)`.

## What it must do

- [ ] **INFERRED:** Accepting Chat Defaults restores modeled default window presentation/layout and replaces custom message subscriptions with the shared Retail R88h165 routing defaults. Custom colors are cleared. It routes available supplied zone memberships to General, without inventing regional memberships or leaving custom joined channels.
- [ ] **INFERRED:** Swap actual joined-channel records at two valid one-based joined indices, preserve selected identity and channel-specific palette, and publish updated channel/window observations. Invalid or identical indices do not change state. The separate group/header display projection follows [R88h137-backed display-channel contract](local-display-channels.md), not the joined-channel order.
- [x] Mists, Era and Anniversary declare the swap (`ChatInfoDocumentation.lua:417`), `IsChatLineCensored` (`:217`), `IsValidCombatFilterName` (`:292`) and `UncensorChatLine` (`:427`), but not `ResetDefaultZoneChannels`. They use the same model. **INFERRED:** the palette moves with the channel there also; the classic vendor Lua does not swap the colours itself. Wrath has none of these functions.

## Implementation inventory

- `src/lua_api/globals/chat_window_verbs.rs` — reset persistent local chat-window records.
- `crates/sim-social/src/c_api/chat_channel_settings.rs` — channel reorder, all clients except Wrath.
- `crates/sim-quests/src/c_api/default_zone_channels.rs` — zone-channel routing, Retail, PTR and Forever.
- `crates/sim-social/src/c_api/chat_lines.rs` — censored lines and combat filter names, all clients except Wrath.

## Tests asserting this spec

- `tests/forever_visible_ui_12.rs` — original confirmation and both original move helpers with distinct channels and colors.
- `tests/classic_chat_settings.rs` — the same at the classic channel settings, combat filter names and the reveal link.

## Out of scope

VERIFIED (R88h165 §§5–7): both original UIs swap indexed colors before requesting the joined-channel swap, and full reset requests General 1, Combat Log 2 and conditional Voice 3. The Forever 70707 image contains the same 72 named RGB triples as Retail 70688; whether the Forever reset applies them and the Forever routing masks remain UNKNOWN. Zone availability, swap durability and notification order remain UNKNOWN. The existing Forever scenario defaults remain INFERRED.
