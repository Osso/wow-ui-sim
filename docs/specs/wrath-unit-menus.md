# Wrath unit right-click menus

Client: Wrath 3.3.5a (build 12340, interface 30300). Consumer: `FrameXML/UnitPopup.lua`, `StaticPopup.lua`,
`UIParent.lua`, `BNet.lua`.

## What it does

A right-click on the player, party, target or focus frame opens the menu. Each entry runs
without a Lua error and changes simulator state.

| Entry | Result |
|---|---|
| Dungeon Difficulty, Raid Difficulty | Selection 1-2 and 1-4; `PLAYER_DIFFICULTY_CHANGED`. Leader or solo, outside an instance. |
| Reset all instances | One reset request. Leader or solo, outside an instance. |
| Invite | `ERR_INVITE_PLAYER_S` chat line. The invited player does not answer. |
| Duel | `ERR_DUEL_REQUESTED` chat line for a friendly player. |
| Follow | Follows the unit. |
| Player vs. Player | Enable flags the player. Disable keeps the flag and starts a 5-minute countdown. |
| Loot method, master looter, loot threshold, opt out | Group loot state. Leader only. |
| Promote, assistant, main tank, main assist | Roster state and `RAID_ROSTER_UPDATE`. Leader only. |
| Whisper | The edit box changes to whisper mode. |

- Leaving the group, or an empty roster, ends the raid and clears main tank and main assist.
- `ITEM_QUALITY_COLORS[n].hex` is a complete `|cffRRGGBB` escape.

## Evidence

- VERIFIED (consumer code): argument lists, `GetPVPDesired` compared with 1 and 0,
  `hex` concatenated before item names.
- INFERRED: every native result in the table.

## Not modeled

- The PvP flag does not drop when the countdown ends.
- An invite, a duel request and an instance reset have no answer.
- Raid master looter is only the local player.
- Pet menu actions, voice mute and silence, Recruit-A-Friend, AFK report.

## Tests

`tests/wrath_unit_menu_actions.rs`, `tests/raid_state_reset.rs`
