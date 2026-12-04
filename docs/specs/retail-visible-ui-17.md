# Retail visible UI audit 17

The original Blizzard consumers use modeled talent selection, saved loadout records, score ordering, locale catalog, channel membership and service quotes.

## What it must do

- [ ] **INFERRED:** Newly created saved combat loadouts support rename, delete and sharing updates through the original edit dialog. Renaming changes only the name; toggling sharing persists the per-loadout option. Deletion removes the working and committed config, with the base-spec fallback for a selected loadout. The original menu consumes `TRAIT_CONFIG_LIST_UPDATED` and `TRAIT_CONFIG_DELETED` (`Blizzard_ClassTalentsFrame.lua:313–317,414–421`).
- **VERIFIED declaration:** Retail `ClassTalentsDocumentation.lua:58–70,271–284,332–342` specifies boolean responses for deletion/rename and a void sharing setter.
- **UNKNOWN:** Native persistence, action-bar contents, seeded config mutation, rejection policy and event ordering.

- [ ] **INFERRED:** Learning an eligible unlocked PvP talent updates the active talent group's slot and selected-record projection, then refreshes the original PvP slot tray. Moving a selected talent clears its previous position. `PredictedSetting.lua:25–29` consumes the boolean acceptance. Native restrictions and acknowledgement remain UNKNOWN.

- [ ] **INFERRED:** A completed match scoreboard sorts its supplied score rows by the clicked key, descending first and ascending on repeat. Original `PVPMatchTable.lua:29–42,416–420` delegates sorting to the global and consumes `UPDATE_BATTLEFIELD_SCORE`; exact native order and active-match behavior are UNKNOWN.
- [ ] **INFERRED:** Text locale options enumerate the existing simulator locale catalog as separate strings, including all shipped locales. Retail `LocaleDocumentation.lua:25–37` declares optional ignore-restrictions and variadic returns. Native regional restrictions and installed pack state are UNKNOWN.
- [ ] **INFERRED:** `/roll` parses its input via the original `SlashCommands.lua:1188–1206` (default 1–100), and the simulator publishes a local `CHAT_MSG_SYSTEM` result in the requested bounds with `RANDOM_ROLL_RESULT`. Native authority and limits remain UNKNOWN.
- [ ] **INFERRED:** `/chatlist` publishes the local joined channel list in joined order, and `/chatlist <name>` publishes the joined roster with the player first using the existing catalog and `CHAT_MSG_CHANNEL_LIST`. Original `SlashCommands.lua:953–960` dispatches both branches, and `ChatFrameOverrides.lua:436–442` formats the channel list response. Native network and privacy policy are UNKNOWN. The initial General chat-window snapshot includes SYSTEM and CHANNEL groups so the original chat window subscribes to the corresponding events. The no-Discord payload uses user ID zero (`ChatFrameUtil.lua:1085`); these startup defaults are INFERRED.

- [ ] **INFERRED:** The guild registrar quotes 10 silver (1000 copper), without spending money. Source: Blizzard World of Warcraft Game Manual, “Creating a Guild” ([PDF, page 140](https://bnetcmsus-a.akamaihd.net/cms/template_resource/263A8NGR8HLZ1556919642368.pdf#page=140)); the exact pinned Retail native quote remains UNKNOWN.

## How it works

- [Retail audit 17 evidence](../wiki/investigations/retail-visible-ui-audit17.md)
- [Party Sync controls](quest-session-controls.md)

## Implementation inventory

- `src/c_api/class_talent_configs/retail.rs` — saved configuration lifecycle.
- `src/c_api/c_spec.rs` — shared active PvP talent slot and selection projections.
- `src/c_api/pvp_match_type/scoreboard.rs` — match score ordering.
- `src/lua_api/globals/real/locale_info.rs` — locale catalog.
- `src/lua_api/globals/message_verbs.rs`, `channel_verbs.rs` — local chat responses.
- `src/lua_api/globals/guild_verbs.rs` — registrar quote.

## Tests asserting this spec

- `tests/retail_visible_ui_17.rs`

## Known gaps (current cycle)

- [ ] **UNKNOWN:** native timings and policies listed above.

## Out of scope

- Live-server transactions and account persistence.
