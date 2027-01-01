# Forever collection and character API projections

The Forever profile publishes ten documented APIs from its existing action, collection, stable, item and score models. The pinned Blizzard_APIDocumentationGenerated declarations are for Forever 1.60.1.70707. Native details described as INFERRED remain subject to native measurement.

## What it must do

- [ ] INFERRED: `C_ChallengeMode.GetMapScoreInfo` returns the supplied ordered dungeon rows. `C_MythicPlus.GetSeasonBestMythicRatingFromThisExpansion` returns the supplied expansion-local best score and season. Both share the [score-link contract](mythic-plus-score-links.md). The selected `Blizzard_UIPanels_Game.toc:145–147` loads `Mainline/ItemRef.lua:155–164,302–309`. Declarations: `ChallengeModeInfoDocumentation.lua:144–151`, `MythicPlusInfoDocumentation.lua:188–196`, `MythicPlusInfoSharedDocumentation.lua:37–45`.
- [ ] INFERRED: `C_StableInfo.GetActivePetList` and `GetNumActivePets` read the same current slot as the [Camelot stable](forever-stable-read-state.md). An occupied current slot with nonzero record ID and no stabled flag supplies one documented PetInfo row; an empty current slot supplies an empty list and zero. Declarations: `StableInfoDocumentation.lua:19–25,46–52,215–240`.
- [ ] INFERRED: `C_PetJournal.GetSearchFilter` returns the exact current search text. `ClearSearchFilter` clears that text through the existing [collection search](pet-and-heirloom-search.md) and refreshes changed results. Declarations: `PetJournalInfoDocumentation.lua:15–17,219–225`.
- [ ] INFERRED: `C_MountJournal.SetAllTypeFilters` changes the type filter in both directions, preserving source and ownership filters. Declaration: `MountJournalDocumentation.lua:546–552`.
- [ ] INFERRED: `C_ActionBar.HasSpellActionButtons` reports actual direct spell assignments, excluding slots occupied by macros/outfits. The documented `ActionBarSet` selects Mkb, Gamepad, All (default), or None. Declarations: `ActionBarFrameDocumentation.lua:590–603,1131–1141`.
- [ ] INFERRED: `IsItemPreferredArmorType` reports whether the item at the supplied location belongs to the character's preferred armor classification. The existing class maximum, generic armor and cloak policy applies; native level/training dependence remains UNKNOWN. Declaration: `PlayerScriptDocumentation.lua:1360–1371`.
- [ ] INFERRED: `C_AchievementInfo.IsGuildAchievement` reports the guild classification of the supplied achievement record; no Retail guild ID catalog is used on Forever. Declaration: `AchievementInfoDocumentation.lua:50–61`.

## How it works

- [Stable pet info](../wiki/systems/stable-pet-info.md)
- [Action bar storage](forever-gamepad-player-storage.md)
- [Mythic+ score link data](mythic-plus-score-links.md)

## Implementation inventory

- `src/c_api/c_mythic_plus/score_links.rs`: supplied score projections.
- `src/c_api/c_stable_info/forever.rs`: active current-slot projections.
- `src/c_api/c_pet_journal.rs`: shared search text and mutation.
- `src/lua_api/globals/font_strings_collection/mount_journal.rs`: publication of the existing mount type-mask operation.
- `crates/sim-combat/src/c_api/c_action_bar_spell_slots.rs`: spell membership by action bar set.
- `crates/sim-items/src/lua_api/globals/real/item_dialogs.rs`: existing preferred armor query.
- `crates/sim-quests/src/c_api/c_achievement_info_relations.rs`: supplied guild classification.

## Tests asserting this spec

- `tests/forever_api_gaps_27.rs`: ten independent two-input selectors. The two score-link tests use selected original Lua; the other names have no confirmed selected original call (the Standard stable, housing editor, Mainline armor warning and achievement UI are excluded or overridden for Camelot).

## Known gaps (current cycle)

- [ ] Native source store/order, exact absent score tuple, active pet membership bits, search clear notification, mount mask, spell slot set membership, armor training policy and guild achievement classification remain UNKNOWN.

## Out of scope

- Native acquisition of server records, 3D display, SecureOnly and Glue functions, and unrelated profiles.
