# Wrath globals over shared models

## What it must do

- [ ] A Wrath global reads or changes the same simulator model as the function of the other clients. It keeps no state of its own.
- [ ] Arguments and return order are those of the Wrath FrameXML consumer.
- [ ] A global that has the same arguments and returns as a `C_*` function is an alias of it. A missing `C_*` function stops the start with an error.
- [ ] `ShowingCloak()` and `ShowingHelm()` give 1 or nil. `ShowCloak(value)` and `ShowHelm(value)` accept "1" and "0"; "0" hides the item. VERIFIED consumer: `InterfaceOptionsPanels.xml:588-606`. INFERRED: "0" hides, because the option panel passes it for "off".
- [ ] A change fires `PLAYER_FLAGS_CHANGED` with "player". INFERRED from the consumer at `InterfaceOptionsPanels.xml:601`.
- [ ] `CheckButton:SetChecked` accepts the strings "1", "true", "0" and "false" on Wrath. VERIFIED consumers: `InterfaceOptionsPanels.xml:589,628`, `SpellBookFrame.lua:405-412`. Other clients keep their behavior.
- [ ] `RunMacroText(text, button)` sends each line to the original chat code: see [macro lines](macro-line-callback.md). VERIFIED consumer: `SecureTemplates.lua:378`. A tainted caller is refused: see [protected calls](protected-globals.md).
- [ ] `UseItemByName(item)` and `EquipItemByName(item, slot)` are the functions of `C_Item`. `PetAttack`, `PetFollow` and `PetWait` change the shared pet order. VERIFIED consumers: `ChatFrame.lua:1009,1089,1099,1343-1355`. `PetPassiveMode`, `PetDefensiveMode`, `PetAggressiveMode`, the spell autocast functions, `CancelUnitBuff`, `CancelDuel` and `UseInventoryItem`: see [Classic command globals](classic-command-globals.md).
- [ ] `UnitDefense(unit)` follows [weapon and defense skills](weapon-defense-skills.md). `GetCombatRating` follows the [rating indices](combat-rating-indices.md). `GetMaxCombatRatingBonus` gives 33 (INFERRED resilience cap).
- [ ] `GetTitleName(index)` gives only the name, and `IsTitleKnown(index)` gives 1 or 0. VERIFIED consumers: `PaperDollFrame.lua:2605-2608`. A second return went to `strtrim` as the letters to remove ("he Patien").
- [ ] The game scenario supplies skills, reputation, currency and companions for the character pane (`state/shipped_scenario/wrath.rs`). The skill list has the [professions](classic-professions.md) too.
- [ ] Reputation and skill lists show only the rows that no collapsed header hides. A selection stays on its faction or skill. `SetFactionInactive` moves a faction to an "Inactive" header at the end; `SetFactionActive` returns it. A change fires `UPDATE_FACTION` or `SKILL_LINES_CHANGED` (INFERRED from the consumers).
- [ ] The companion functions follow the shared [companion functions](companion-functions.md). Wrath alone has rows, a critter list and `GetCompanionCooldown`: the host gives the creature data. `CallCompanion` of a critter makes it the active one, `DismissCompanion` ends it, and `COMPANION_UPDATE "CRITTER"` follows a change.
- [ ] The equipment manager names a set by name or list index. `SaveEquipmentSet(name, index)` creates or replaces a set; a positive index is a macro icon, a negative index is the item in that slot. `GetEquipmentSetItemIDs(name)` gives 19 values: item ID, 0 for empty, 1 for ignored. `EQUIPMENT_SWAP_FINISHED` gives the set name. VERIFIED consumers: `PaperDollFrame.lua:1116-1127,2203-2220,2463-2475`, `Constants.lua:234-236`.
- [ ] A set contains locked items while one of its items is on the cursor (INFERRED).
- [ ] The icon pickers offer the question mark and the icons of the spell catalog. INFERRED: the client has more icons in another order.
- [ ] `GetNumMacros`, `GetMacroInfo`, `GetMacroBody` and `CursorHasMacro` read the shared macro records and cursor; `GetMacroInfo` gives an icon path. Account macros use slots 1-36 and character macros 37-54. `CreateMacro` and `EditMacro` take the picker index as icon. VERIFIED consumer: `Blizzard_MacroUI.lua:1-2,79,263-345`. The game scenario has three example macros.
- [ ] A function that returns a texture gives the path that `Texture:GetTexture` returns: `Interface\Icons\Name` for an icon, no extension, nil for a file without a known path. One conversion serves all of them (`lua_api/globals/real/texture_result.rs`). A path that a scenario or an addon supplies keeps its text, except in action, stance, macro, equipment set, guild bank tab and cast results, which get the same form. VERIFIED consumers: `PaperDollFrame.lua:2408,2497`, `Minimap.lua:410`, `Blizzard_MacroUI.lua:292`, `Blizzard_GuildBankUI.lua:737,748`. Exception: `GetStablePetInfo` gives a file ID. The other clients give file IDs.
- [ ] A font string with `text="KEY"` in Wrath XML shows the string of the client's own `GlobalStrings.lua` ([rule for all clients](fontstring-text-limits.md)).
- [ ] The string table of the simulator (`global_strings_wrath.rs`) has the names and texts of that file, and no name of a later client. `tools/gen_forever_global_strings.py --profile wrath` writes it.
- [ ] The achievement panel shows the categories, achievements and statistics of client build 3.4.3.53788 (VERIFIED tables, `data/blizzard/achievements/wrath.tsv`). `GetCategoryNumAchievements` does not count child categories; completed achievements come first in a category (VERIFIED `Blizzard_AchievementUI.lua:1360-1376,1988-2006`). Achievements of the other faction are not listed. `GetPreviousAchievement` and `GetNextAchievement` follow the series of the table.
- [ ] The achievement table is of a later client (3.4.3, 2023), because no 3.3.5a table was available. The panel does not list the 95 achievements that 3.3.5a does not have. INFERRED from the ID gap 4824-15018 and the names; other text or point changes are UNKNOWN. They are:
  - Titan rune dungeons: Defense Protocol Alpha 13, Beta 16, Gamma 16.
  - Arena Seasons 1-8, four ranks each: 32. Also Infernal Gladiator and the arena tournament tracker.
  - Season of Mastery 8, Joyous Journeys trackers 4.
  - Ahead of the Curve: Yogg-Saron, Cutting Edge: Ulduar, The Perfect Pebble, the heirloom tracker.
- [ ] INFERRED: the statistics root and the empty category "BCC" are not listed. Not done: achievement criteria, statistic values, and hiding later steps of a series.
- [ ] The key binding panel lists the commands and headers of the client's `Bindings.xml` in XML order. `GetBinding(index)` gives command, key 1 and key 2 (VERIFIED `Blizzard_BindingUI.lua:84-115`); other clients give a category second. INFERRED: hidden and platform rows are not listed. `GetBindingByKey(key)` gives the command or nil.
- [ ] Bindings have an account set and a character set. The current set changes on `SaveBindings` (VERIFIED `Blizzard_BindingUI.xml:470-486`). INFERRED: saving the account set deletes the character set; without a character set, `LoadBindings(2)` loads the account set.
- [ ] The commands for auto run, walk, sit and move-and-steer change the shared movement state. Not done: camera, vehicle, sheath, interact, iTunes, movie and debug commands. The default keys are those of the simulator, not of the client.
- [ ] `SetCurrencyUnused(index, 1)` moves a currency to an "Unused" header at the end; 0 returns it. VERIFIED arguments: `Blizzard_TokenUI.xml:328-337`. INFERRED: the header and its position.
- [ ] "Reset Tutorials" is active after a tutorial was seen (INFERRED) and clears the seen tutorials. The Battle.net language filter and the CVar `profanityFilter` have one value. `DetectWowMouse()` fires `WOW_MOUSE_NOT_FOUND`: the simulator has no gaming mouse. VERIFIED consumers: `InterfaceOptionsPanels.xml:1078,3368,3669-3677`, `UIParent.lua:1133`.
- [ ] Using a set follows [equipment set use](equipment-set-use.md). `UseEquipmentSet` gives nil when nothing moves.
- [ ] `GetGuildRosterSelection` and `SetGuildRosterSelection` use the shared roster selection, which stays on its member when the list is sorted.
- [ ] `WorldMapBlobFrame:DrawQuestBlob(questID, shown)` draws or removes the quest's areas on the shown map. `UpdateMouseOverTooltip(x, y)` gives the quest log row and the objective count of the drawn quest at that point, or nothing. VERIFIED consumers: `WorldMapFrame.lua:1571-1846,1929`. `GetNumTooltips` gives 0 because the simulator's areas name no objective; the tooltip then lists all objectives (`WorldMapFrame.lua:1893-1901`).

## How we count what is left

`python3 tools/wrath_missing_globals.py --help`. The scan finds capitalized global calls in the Wrath FrameXML and add-ons that no vendor file defines, and checks each name in a running program. It can contain dead vendor code and false names.

## Implementation inventory

- `src/lua_api/globals/real/wrath_globals/mod.rs`: registration, `flag`, `flag_argument`, aliases
- `crates/sim-base/src/lua_api/globals/real/wrath_achievements.rs`: achievement catalog
- `bindings.rs`, `character.rs`, `equipment_sets.rs`, `interface_options.rs`, `macros.rs`, `world_trade.rs`, `social_quest.rs`: one file for each panel group ([world and trade](wrath-world-trade.md))

## Tests asserting this spec

- `tests/wrath_option_toggles.rs`
- `tests/wrath_character_pane.rs`
- `tests/wrath_macro_panel.rs`
- `tests/wrath_macro_commands.rs`
- `tests/wrath_key_bindings.rs`
- `tests/wrath_achievement_catalog.rs`
