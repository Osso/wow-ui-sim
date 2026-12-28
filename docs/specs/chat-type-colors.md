# Chat-type colors

The client's chat-type colors, the events that deliver them to the chat frames, and the user's changes. Rows come from the clean-room request 88 answer (native bytes).

## What it must do

Colors:

- [ ] **VERIFIED** (Retail, Forever, PTR, Mists): rows 0..68 are the same names and RGB bytes on each client. A color is byte/255.
- [ ] **VERIFIED:** Retail, PTR and Forever add `GUILD_DISCORD`, `ENCOUNTER_RAID_BOSS_EMOTE` and `ENCOUNTER_RAID_BOSS_WHISPER`. PTR and Forever add `COLLECTED_APPEARANCE`.
- [ ] **INFERRED:** Wrath, Era and Anniversary use the common rows. Their native tables were not read.
- [ ] **VERIFIED:** `CHANNEL1`..`CHANNEL20` copy the `CHANNEL` color. The loop bound is verified; one record for each slot on each send is **INFERRED**.
- [ ] Retail, PTR and Forever send `DISCORD_PLAYER_NAME` (224, 227, 255) last. **VERIFIED** on PTR; the startup value on Retail and Forever is **INFERRED**.
- [ ] A send has 93 records on Retail, 94 on PTR and Forever, and 89 on Mists, Wrath, Era and Anniversary.

Events:

- [ ] **VERIFIED:** `UPDATE_CHAT_WINDOWS` comes first. Then each record sends `UPDATE_CHAT_COLOR(name, r, g, b)` and `UPDATE_CHAT_COLOR_NAME_BY_CLASS(name, flag)`, in row order, then the channel slots, then the separate record.
- [ ] The UI loader sends one `UPDATE_CHAT_WINDOWS` without colors before `VARIABLES_LOADED` and `PLAYER_LOGIN`. **VERIFIED** on Retail (clean room 121), **INFERRED** on the other clients.
- [ ] With a chat cache the full send comes before `PLAYER_ENTERING_WORLD`. **VERIFIED** on Retail and Mists (clean room 121), **INFERRED** on the other clients. The simulator has no cache file; a UI reload keeps the windows and colors, so it is this case. The place after `PLAYER_LOGIN` is **INFERRED**.
- [ ] Without a chat cache (first login) the native time is **UNKNOWN**. The simulator sends after `UPDATE_BINDINGS` (**INFERRED**).
- [ ] Until the send, the `ChatTypeInfo` entries keep the white that the vendor files set.
- [ ] The class-color flag is false until `SetChatColorNameByClass` sets it (**VERIFIED** default).

User changes:

- [ ] A `ChangeChatColor` color stays through later sends, and `C_ChatInfo.GetColorForChatType` returns it. Without a change it returns the client's color; it returns nil for an unknown type.
- [ ] `C_ChatInfo.GetColorForChatType` exists on every client but Wrath. Mists, Era and Anniversary are **INFERRED** from the call in their stock `Blizzard_PrivateAurasUI.lua`.
- [ ] **INFERRED:** `ChangeChatColor` sends `UPDATE_CHAT_COLOR` for its type. The chat frames recolor the stored lines of that type only.
- [ ] `ResetChatWindows` (every client) restores the client colors and sends all the events again. **VERIFIED** on Mists, **INFERRED** on the other clients.
- [ ] `ResetChatColors` (every client but Wrath) restores the client colors and sends no event, so the chat frames keep their colors until the next send. **VERIFIED** on Mists, **INFERRED** on the others.
- [ ] **UNKNOWN:** whether a reset clears the class-color flags. The simulator keeps them.

Chat-type ids:

- [ ] `GetChatTypeIndex` gives each record its own nonzero id on each client, so one color event recolors one type. Only `SMART_WHISPER` shares an id (with `WHISPER`). The id values are **INFERRED**.
- [ ] Wrath: `BATTLEGROUND`, `BATTLEGROUND_LEADER` and the three `BN_CONVERSATION` types each have their own id (**INFERRED** values).
- [ ] Wrath: `ScrollingMessageFrame:UpdateColorByID(id, r, g, b)` recolors the stored lines with that id. **INFERRED** from the vendor `ChatFrame.lua`.

## Implementation inventory

- `src/lua_api/globals/chat_window_verbs/chat_colors.rs`: rows, publication order, color lookup.
- `src/lua_api/globals/chat_window_verbs.rs`: `ChangeChatColor`, `SetChatColorNameByClass`.
- `src/lua_api/globals/chat_window_verbs/layout.rs`: resets.
- `src/startup.rs`: login send.
- `src/lua_api/globals/real/chat_type_index.rs`: ids.
- `src/lua_api/frame/methods/widgets/message_frame/transform.rs`: Wrath `UpdateColorByID`.
- `src/c_api/chat_type_color.rs`: `GetColorForChatType`.

## Tests asserting this spec

- `tests/chat_type_colors.rs`
- `tests/blizzard_private_auras_ui_loads.rs` (`classic_private_boss_emote_frame_shows_a_boss_message`)
- Unit tests in `chat_colors.rs` (row counts, ids, channel slots)

## Out of scope

- `ResetChatColors` on Wrath: the simulator does not have it.
- Wrath `BATTLEGROUND` and `BATTLEGROUND_LEADER` colors: no native row. They stay white.
