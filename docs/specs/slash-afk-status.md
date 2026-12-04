# Slash AFK status and rated match warning

VERIFIED: Retail and Forever `PvpInfoDocumentation.lua:969–977` declare `C_PvP.IsInRatedMatchWithDeserterPenalty`. The selected `Blizzard_ChatFrameBase/Mainline/SlashCommandsOverrides.lua:172–179` checks it before sending an AFK status change.

## What it must do

- [ ] INFERRED: `/afk` toggles the local AFK state and requests a player flags refresh. In an active rated match with a supplied deserter penalty, the original command opens the leave confirmation without changing AFK.

## How it works

- [PvP match completion](pvp-match-completion.md)

## Implementation inventory

- `src/c_api/pvp_match_type.rs` projects the supplied `ratedDeserterPenalty` flag. VERIFIED (R88h174): the native predicate reads the flag directly and native completion clears it.
- `src/lua_api/globals/message_verbs.rs` settles the local AFK status.
- `src/lua_api/globals/unit_misc.rs` returns the local AFK flag.

## Tests asserting this spec

- `tests/visible_ui_slash.rs::original_afk_toggles_outside_a_rated_deserter_match`

## Known gaps (current cycle)

- [ ] UNKNOWN: Native penalty qualifications and automatic AFK clearing.

## Out of scope

Remote player status and server penalty settlement.
