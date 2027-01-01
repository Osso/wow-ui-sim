# Away (AFK) and Busy (DND) status

VERIFIED: Retail and Forever `PvpInfoDocumentation.lua:969–977` declare `C_PvP.IsInRatedMatchWithDeserterPenalty`. The selected `Blizzard_ChatFrameBase/Mainline/SlashCommandsOverrides.lua:172–179` checks it before sending an AFK status change.

## What it must do

`SendChatMessage(text, "AFK"|"DND")` (also `C_ChatInfo`) is the input. The labels are those of clean-room 264 (static reading of the Retail image). The other clients use the Retail rules (INFERRED).

- [ ] INFERRED (simulator answers the server at once): the call changes the local flag and the player flag together.
- [x] VERIFIED: empty text while off turns the status on with `DEFAULT_AFK_MESSAGE` or `DEFAULT_DND_MESSAGE`; empty text while on turns it off; other text turns it on.
- [x] VERIFIED: new text while Busy prints `MARKED_DND` again; new text while Away prints nothing.
- [x] VERIFIED: Away always clears Busy, with `CLEARED_DND` before `MARKED_AFK_MESSAGE`. Busy clears Away only when CVar `autoClearAFK` is not zero, with `CLEARED_AFK` before `MARKED_DND`.
- [x] INFERRED: the lines are `CHAT_MSG_SYSTEM` inside the call. `PLAYER_FLAGS_CHANGED` follows, once for each unit token that is the player (`player`, `target`, `focus`, `mouseover`, `raid1`), only when a flag changed. AFK and DND text is not echoed as a chat line.
- [x] VERIFIED: `UnitIsDND` is false for a nonexistent unit and an NPC. `IsChatDND` and `IsChatAFK` read the local flags.
- [ ] INFERRED: in an active rated match with a supplied deserter penalty, the original `/afk` command opens the leave confirmation without changing Away.

## How it works

- [PvP match completion](pvp-match-completion.md)

## Implementation inventory

- `src/c_api/pvp_match_type.rs` projects the supplied `ratedDeserterPenalty` flag. VERIFIED (R88h174): the native predicate reads the flag directly and native completion clears it.
- `crates/sim-combat/src/lua_api/globals/chat_status.rs` changes the two flags, sends the system lines and the events, and answers `IsChatAFK`/`IsChatDND`.
- `src/lua_api/globals/unit_misc.rs` answers `UnitIsAFK`/`UnitIsDND`.

## Tests asserting this spec

- `tests/message_verbs.rs::a_dnd_message_turns_busy_on_and_an_empty_one_turns_it_off`
- `tests/message_verbs.rs::away_and_busy_exclude_each_other_and_report_each_own_unit`
- `tests/visible_ui_slash.rs::original_afk_toggles_outside_a_rated_deserter_match` (Retail, Forever)

## Known gaps (current cycle)

- [ ] UNKNOWN: Native penalty qualifications, automatic AFK clearing (idle and movement), whether the server makes the two flags exclusive, and `IsChatAFK`/`IsChatDND` on Wrath (not registered).
- [ ] Not modeled: the missing-argument usage error of `UnitIsDND` (INFERRED natively; the other unit queries here answer false), the DND flag of other players, and the Battle.net presence update.

## Out of scope

Remote player status and server penalty settlement.
