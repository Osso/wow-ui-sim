# Local chat text emote feedback

VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:451` declares `C_ChatInfo.PerformEmote`. Selected `Shared/ChatFrameEditBox.lua` passes the `Mainline/ChatEmoteConstants.lua` token and the text after the command. The edit box treats a true return as restricted. VERIFIED (R88h169): the trailing text is in the target-name slot, not a custom-text field; exact native Boolean outcomes or event contents are UNKNOWN.

## What it must do

- [ ] Every emote token shows the text of the `EmotesTextData` table of the client, with or without the target name (`/dance`: "You burst into dance."; `/cheer Vela`: "You cheer at Vela."). An emote without a text shows none. INFERRED: a target makes no difference when the table has no text for it (`HELPME`).
- [ ] INFERRED: the text comes through `CHAT_MSG_TEXT_EMOTE`, for the original General chat consumer. Do not append a second line directly to the frame.
- [ ] Mists, Era and Anniversary use the same request: their edit box and their emote menu call `C_ChatInfo.PerformEmote`. Wrath has the global `DoEmote(token, target)` without a result (`FrameXML/ChatFrame.lua:4055`).
- [ ] Mists, Era and Anniversary change the icon words of a chat line (`{star}`, `{rt1}`) with the same `C_ChatInfo.ReplaceIconAndGroupExpressions` as Retail. INFERRED: the words and the pictures are the same.
- [ ] INFERRED: The local producer respects supplied chat lockdown state.

### World Map emote requests

- [x] Retail and Forever's original World Map show and hide handlers submit distinct `READ` and cancel requests. The simulator records the requests without claiming a player animation or server acknowledgement.
- [ ] The native `READ` animation lifecycle and the outcome of a cancel request are UNKNOWN.

VERIFIED (R88h199): `CancelEmote` submits without checking for an active `READ` token. `ChatInfoDocumentation.lua:36` declares `CancelEmote`; line 460 names the optional Boolean of `PerformEmote` `suppressMoveError`. It does not suppress ordinary chat output. INFERRED: the simulator accepts the map requests while logged into the game and leaves the existing text-emote behavior unchanged. It does not simulate movement errors or reinterpret the existing return policy for chat commands.

## How it works

- [Behavioral messaging](../admin-api/behavioral-messaging.md)

## Implementation inventory

- `crates/sim-system/src/c_api/emotes.rs`: Emote request and ordinary chat notification.
- `crates/sim-system/src/c_api/emotes/emote_texts.rs`, `data/blizzard/emote_texts/*.tsv`: Texts of the player's own emotes, made with `tools/gen_emotes_and_map_groups.py`. The Wrath rows are of build 3.4.3.53788.

## Tests asserting this spec

- `tests/visible_ui_17_emotes.rs`: Original Enter and General chat output, Retail and Forever.
- `tests/classic_chat_mail_pvp.rs`: Emote commands and an icon word at the original window, Mists, Era and Anniversary.
- `tests/wrath_macro_commands.rs`: The emote command at the original window, Wrath.
- `tests/player_requests.rs`: The original World Map handlers record distinct requests on show and hide, Retail and Forever.

## Known gaps (current cycle)

- UNKNOWN: Texts for a female sender (`RelationshipFlags` 8), target resolution and moderation.

## Out of scope

- Localization, animation and remote delivery.
