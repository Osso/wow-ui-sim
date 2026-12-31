# Documented client functions

Functions of the Retail, PTR and Forever API documentation that need only the state that the simulator has. Evidence: clean-room answer 508, except where a line says something different.

## What it must do

- [ ] VERIFIED: `C_AddOnProfiler.MeasureCall(func, ...)` gives the results of the function and then one table with `elapsedMilliseconds`, `elapsedTicks`, `allocatedBytes`, `deallocatedBytes` and `events`, also with the profiler off. An error of the function goes to the caller.
- [ ] VERIFIED (API documentation): `C_AddOnProfiler.AddMeasuredCallEvent(name)` adds a snapshot to each running measured call, and does nothing without one.
- [ ] VERIFIED: `C_PlayerInfo.GetPlayerCharacterData()` gives the race data of the player: `name` (of the race), `fileName`, `createScreenIconAtlas`, `sex` and `alternateFormRaceData`. The icons are the rows of `ChrRacesCreateScreenIcon`. INFERRED: the other forms of Worgen (Gilnean) and Dracthyr (Visage), and the Human icon of the Gilnean, which has no row.
- [ ] VERIFIED: `IsJailersTowerLayerTimeLocked(layer)` gives the lock text of the second row (layers 4 to 6) or of the third row (7 and above). INFERRED: no value without a lock, and no lock at the start.
- [ ] VERIFIED: `RestartGx()` sends `GX_RESTARTED` after the call. Mists, Era and Anniversary have it too, with `UpdateWindow`, `ToggleWindowed`, `ClearOutage`, `IsUsingFixedTimeStep` and `MouseOverrideCinematicDisable`.
- [ ] `CanCancelScene()` is false and `CancelScene()` does nothing on each client but Wrath: the simulator has no cinematic scene (INFERRED for the client without a scene).
- [ ] VERIFIED: `DoesCurrentLocaleSellExpansionLevels()` is false only for the regions CN, TW and KR.
- [ ] VERIFIED: `C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID()` is 288097.
- [ ] INFERRED: `IsMovieReadable(movieID)` is true for a movie with local content.
- [ ] VERIFIED: `C_Traits.ClearCascadeRepurchaseHistory(configID)` forgets the refunded ranks of that configuration, so a cascade repurchase finds nothing.
- [ ] VERIFIED: `SetCursorVirtualItem(itemInfo, cursorType)` puts an item that the player does not hold on the cursor; item ID zero changes nothing. INFERRED: only the cursor types with an item ID (GuildBank, Toy, ConduitCollectionItem and 20) are accepted, `CURSOR_CHANGED` has the item ID, and `GetCursorInfo` gives nothing.
- [ ] INFERRED: `C_TradeSkillUI.GetProfessionForCursorItem()` gives the profession of a held tool or accessory, nil for each other cursor.
- [ ] VERIFIED: `C_Texture.SetURLTexture(texture, url)` sends `URL_TEXTURE_REQUEST_RESULT(texture, NotAllowed)` in the call for a refused address and does not change the texture. Simulator policy: each address is refused, for nothing is downloaded.
- [ ] VERIFIED: `C_ChatInfo.RequestCanLocalWhisperTarget(guid)` is answered by `CAN_LOCAL_WHISPER_TARGET_RESPONSE(guid, status)`. INFERRED: `CanWhisper` for a player that the simulator knows as a unit, `Offline` for others.
- [ ] VERIFIED: `C_PartyInfo.DelveTeleportOut()` only asks the server. INFERRED (stock `LFGUtil.lua:38`): it works in a completed delve only, and then the delve ends for the player.
- [ ] VERIFIED: `C_PlayerInteractionManager.ReopenInteraction()` does nothing without a saved target. UNKNOWN: what saves a target, so the simulator saves none.
- [ ] VERIFIED: `C_ReportSystem.SetScreenshotPreviewTexture(texture)` leaves the texture as it is without a capture. The simulator captures no world, so `TakeReportScreenshot()` sends no `REPORT_SCREENSHOT_READY`.
- [ ] VERIFIED: `ClearOutage()`, `MouseOverrideCinematicDisable(override)` and `SendSubscriptionInterstitialResponse(response)` change nothing without an outage, a cinematic that disables the mouse, or an offer that waits. The simulator has none of them (`src/lua_api/workarounds/permanent/absent_client_services.rs`).
- [ ] VERIFIED: Retail and PTR also have `C_GameRules.GetGameModePromoGlobalString` and `AutoConnectToGameModeRealm` ([Forever](forever-startup-inputs.md)); INFERRED: on each screen, as the API documentation says `Environment = "All"`.
- [ ] VERIFIED: `C_VoiceChat.SpeakRemoteTextSample(text)` speaks nothing without a voice context, and the simulator has none.
- [ ] VERIFIED (clean-room 508-A): `C_TradeSkillUI.GetRecipeInfoForSkillLineAbility(id)` gives the recipe info of the ability. INFERRED: nil for an unknown ability, and the same fields as `GetRecipeInfo` with the window closed.
- [ ] INFERRED: `C_Spell.IsSpellDisabled(spell)` is false, for the simulated server disables no spell.
- [ ] VERIFIED (508-A): `C_PvP.StartSoloRBGWarGameByName` and `StartSpectatorSoloRBGWarGame` give the local result number, which is 0 after the request and also on refusals. No simulated player answers a war game.
- [ ] VERIFIED (API documentation): `Is64BitClient()` tells the pointer width of the simulator.
- [ ] INFERRED: `GetMouseButtonName(button)` gives the name that `OnClick` receives for a number or a spelling of a button name; another text is an error.
- [ ] INFERRED: `C_XMLUtil.GetTemplates()` (all clients with API documentation) lists `{name, type}` of each registered frame and texture template in name order.
- [ ] `C_Texture.GetAtlasElementID(atlas)` and `GetAtlasElements()` (all clients with API documentation) read the client table `UiTextureAtlasElement`. VERIFIED: IDs and names, with the letter case of the table. INFERRED (wowless `AtlasAndTextureState`): `Texture:GetAtlas()` gives the name of the table, not the text of the `SetAtlas` argument. INFERRED: 0 for an unknown atlas, and the order of the IDs. UNKNOWN: which table `GetAtlasID` reads, so it is absent.
- [ ] INFERRED: `C_Log.LogWarningMessage(message)` and `LogMessageWithPriority(priority, message)` (all clients with API documentation) write to the console like `LogMessage`.

Functions without a stock caller (clean-room answer 512; what it does not say is INFERRED from the documentation and the state that related functions read):

- [ ] INFERRED: `IsDemonHunterAvailable()` is true.
- [ ] VERIFIED: `IsUsingFixedTimeStep()` tests a client setting for more than zero. The simulator has no such setting, so it is false.
- [ ] VERIFIED: `IsUsingMouse()` is false until the mouse was used, and compares the time since then with a timeout. INFERRED: the timeout is `GamePadOverlapMouseMs`.
- [ ] INFERRED: `C_SocialRestrictions.CanSendChat()` is false for a muted, silenced or squelched account and with chat disabled.
- [ ] `C_PvP.GetMatchPVPStatColumn(pvpStatID)` gives that row of `GetMatchPVPStatColumns()`, or nil.
- [ ] INFERRED: `C_TradeSkillUI.IsEnchantTargetValid(recipeID, itemGUID, reagents)` is true for the items of `GetEnchantItems`.
- [ ] INFERRED: `C_Texture.ClearTitleIconTexture(texture)` leaves the texture empty.
- [ ] INFERRED: `SetCursorByMode(mode)` shows the cursor of that `Cursormode` and gives true; a number outside of the enumeration is an error.
- [ ] INFERRED: `GetUnitEmpowerMinHoldTime(unit)` is the part `EmpowerMinHoldStagePercent` of the first stage, in milliseconds, and gives nothing without an empowered cast.
- [ ] `C_Club.EditMessage(clubId, streamId, messageId, message)` changes a sent message of the player. INFERRED: `CLUB_MESSAGE_UPDATED` follows, an unknown club or message gives `CLUB_ERROR` with the action 25, and the message of another member stays.
- [ ] `C_Club.GetMessagesInRange(clubId, streamId, oldest, newest)` gives the messages between two IDs, both included.
- [ ] `C_AuctionHouse.ReplicateItems()`: VERIFIED: a throttled call sends no request. INFERRED: the reply is `REPLICATE_ITEM_LIST_UPDATE` after the call.
- [ ] `C_MountJournal.GetMountAllCreatureDisplayInfoByID(mountID)` and `GetDisplayedMountAllCreatureDisplayInfo(mountIndex)` give the display rows of the mount; before, the first one was always empty. INFERRED: `isVisible` is the test of the mount link display.
- [ ] INFERRED: `C_QuestSession.SetQuestIsSuperTracked(questID, superTrack)` sets or clears the super-tracked quest.
- [ ] INFERRED: `C_AzeriteItem.IsAzeriteItemByID(item)` is true for item 158075 only.
- [ ] INFERRED: `UnitSelectionType(unit)` is 0 hostile, 2 neutral or 3 friendly, from the state of `UnitSelectionColor`. The simulator does not model the other types.
- [ ] INFERRED: `UnitOwnerGUID(unit)` is the GUID of the owner of a pet, else nil.
- [ ] INFERRED: `C_Soulbinds.CanResetConduitsInSoulbind(soulbindID)` gives the answer of `CanModifySoulbind` and no error text.
- [ ] INFERRED: `ConsoleEcho(command, addToHistory, prefix)` writes `prefix` and `command` as one console line, does not execute it and gives true.
- [ ] PTR and Forever document the same functions for the BlizzCon kiosk, the trainer window, solo roles, shard transfer, link names, the tutorial choice, item deletion, raid markers, auto loot, quest timers and gamepad targeting. One implementation serves both (`cfg(ptr_forever_api)`). INFERRED for PTR: the native behavior known for Forever. `C_BlizzCon2026.SetExperience(experience)` sets the value that `GetExperience` gives.

### Functions that no stock file calls

Of Retail, PTR and Forever. The signatures are VERIFIED (API documentation); each behavior here is INFERRED.

- [ ] `TargetDirectionEnemy(facing, coneAngle)` and `TargetDirectionFriend` take the nearest unit in the cone (60 degrees without an angle) and change nothing without one; `TargetDirectionFinished()` does nothing. Retail and PTR only: Forever has no unit positions here.
- [ ] `TargetToggle()` goes from a friend to the last enemy, else to the last friend. `TargetTotem(slot)` targets the live totem of the slot.
- [ ] `C_AuctionHouse.SearchForItemKeys(itemKeys, sorts)` is a browse search that shows only these items at these item levels.
- [ ] `C_AddOns.ResetDisabledAddOns()` gives the disabled add-ons their saved state again.
- [ ] `C_ArtifactUI.GetRespecArtifactInfo()` and `GetRespecArtifactArtInfo()` give the viewed artifact while the respec window is open, else nothing. The forge camera calls do nothing (no 3D scene).
- [ ] `C_ConsoleScriptCollection.GetScriptData(id)` gives the supplied script, or nil.
- [ ] `C_CurveUtil.EvaluateGameCurve(id, x)` uses the curve tables of the item levels; 0 for an unknown curve.
- [ ] `C_EncounterJournal.GetEncounterJournalLink(type, id, text, difficulty)` gives a `journal` link.
- [ ] `C_Item.GetItemUpgradeInfo(item)` gives the supplied upgrade record of the item, or nil.
- [ ] `C_Texture.GetAtlasID(atlas)` gives the `UiTextureAtlas` ID of the element; 0 for an unknown name.
- [ ] `C_TransmogCollection.IsCategoryValidForItem(category, item)` is true only for the category of an appearance of the item.
- [ ] `C_GamePad.AddSDLMapping(platform, mapping)` is true for a line with a 32-digit GUID and a name.
- [ ] `C_VoiceChat.Logout()` ends the session with `VOICE_CHAT_LOGOUT(Success)`, or gives `ClientNotLoggedIn`. `GetProcesses()` gives nothing.
- [ ] `C_Traits.CloseTraitSystemInteraction()` ends the trait system interaction.
- [ ] `CaseAccentInsensitiveParse(text)` gives the text in lower case without Latin accents. `SetConsoleKey(key)` sets the CVar `ConsoleKey`.
- [ ] `C_Spell.GetAuraStatChanges(spellID)` gives the fixed aura amounts of the `SpellEffect` table: health, a list of `{powerType, amount}`, and the largest change of a stat or the attack power, the crit percent and the melee hit chance taken (nil without such an aura). The scenario character block of PTR shows them.
- [ ] `C_ReportSystem.CanReportPlayerForLanguage` answers as `CanReportPlayer`.
- [ ] Without the service or the state behind them, these calls only read their arguments: `ReportBug`, `ReportSuggestion`, `OutageDetected`, `OpeningCinematic`, `Stuck`, `C_ReportSystem.ReportStuckInCombat`, `C_Club.SetCommunityID`, `C_Item.EndRefund`, `C_Traits.TalentTestUnlearnSpells`, the four cache calls of `C_ClubFinder`, `C_ChallengeMode.GetGuildLeaders`, `C_CovenantPreview.GetCovenantInfoForPlayerChoiceResponseID`, `C_PvP.GetGlobalPvpScalingInfoForSpecID`, `GetEventTime`. `GetCurrentEventID` gives nil, `C_CatalogShop.BulkPurchaseProducts` false and `GetAvailableTransmogRaceInfos` an empty table.
- [ ] No stock file calls these globals, which the clients still have (VERIFIED: wowless lists). INFERRED from the Classic and Wrath clients: `CanJoinBattlefieldAsGroup()` is false without a battlemaster, `GetNumBattlefieldVehicles()` counts the vehicles on the map of the player, `GetBattlefieldMapIconScale()` is 1, and `GetMaxRewardCurrencies()` is 4.
- [ ] Clean-room answer 651a, for a player without a ticket and without survey data (`src/lua_api/workarounds/permanent/absent_help_service.rs`). VERIFIED: the survey and lag calls check their arguments; `GMSurveyQuestion` and `GMSurveyAnswer` give nil, `GMSurveyNumAnswers` 0; `GMSurveyAnswerSubmit` takes the questions 1 to 15; `GMRequestPlayerInfo(playerName)` records "Access Denied". INFERRED: it raises that error; `DeleteGMTicket`, `GetGMTicket` and `GMResponseResolve` do nothing. The four `GMEuropa…Enabled` functions, `GMItemRestorationButtonEnabled`, `GMQuickTicketSystemEnabled` and `GMQuickTicketSystemThrottled` are false: the simulator has no help service, so no feature flag is on. UNKNOWN: the flags of a live session.
- [ ] Clean-room answer 651c, 19 old guild globals (`src/lua_api/globals/real/guild_old_queries.rs`); usage texts are INFERRED. From the modeled guild: `GuildControlGetRank` gives the selected rank or 0, `GetGuildNewsSort` whether the last `GuildNewsSort` asked for another order than 0, `SetGuildMemberRank(index, rank)` changes the rank of a roster row under the rule of `C_GuildInfo.SetGuildRankOrder`, and `GetPromotionRank(index)` and `GetDemotionRank(index)` give the next rank that this rule permits, or nil. INFERRED: these ranks are one-based; `GuildMasterAbsent` is true while `CanReplaceGuildMaster` is; `IsInAuthenticatedRank` reads rank flag 18 ("Requires Authenticator") of the own rank. `GetGuildMemberRecipes(name, skillID)` records a request for a member with a GUID. The simulator has no guild trade skill list, no achievement points of members and no bonus deposit: these counts are 0, `GetGuildTradeSkillInfo` gives no value, and the header, filter and sort calls only check their arguments. UNKNOWN: the protection of `SetGuildMemberRank` and the events of the refresh callbacks.
- [ ] Clean-room answer 651b, 18 old group finder globals (`src/lua_api/globals/real/group_finder_old_queries.rs`); usage texts are INFERRED. VERIFIED: `SearchLFGGetJoinedID`, `SearchLFGGetPartyResults`, `SearchLFGGetResults` and `SearchLFGLeave` are empty in the client, and `SetLFGComment(text)` discards its text (only Wrath keeps a comment). VERIFIED for a player without entries: `GetBestFlexRaidChoice`, `GetFlexRaidDungeonInfo(index)`, `GetLFGDungeonRewardCapBarInfo(dungeonID)`, `GetLFGRoleUpdateMember(index)` and `SearchLFGGetEncounterResults(index, encounter)` give no value, `GetNumFlexRaidDungeons` gives 0, `SearchLFGGetNumResults` 0 and 0, and `GetLFRChoiceOrder([table])` the cleared table of the caller or a new one. `SearchLFGSort(sortType)`, `SearchLFGJoin(typeID, lfgID)` and `RefreshLFGList` give no value. `GetNumScenarios` counts the rows of `GetScenariosChoiceOrder` (INFERRED); `IsInScenarioGroup` is true for a group in a scenario (INFERRED). UNKNOWN: the result of `SearchLFGJoin` and its protection, the callback of the refresh and sort calls, and the member row of a role check.
- [ ] Clean-room answer 651d, 15 raid frame profile globals (`src/lua_api/globals/real/raid_profiles.rs`), INFERRED unless marked. The profiles live in the session; no stock file of these clients reads them. VERIFIED: the maximum is 5, and a new account has 0. A missing profile gives no values. An unknown option of a present profile, a repeated name, a sixth profile and a wrong word for `sortBy` or `healthText` raise an error. `CreateNewRaidProfile(name, base)` copies the options and the position of the base. `SaveRaidProfileCopy`, `RaidProfileHasUnsavedChanges` and `RestoreRaidProfileFromCopy` cover the options and not the position. The option names and default values are those of the Classic raid frames, and `GetRaidProfileFlattenedOptions` leaves out the `autoActivate…` options. `HasLoadedCUFProfiles` is true after the login. UNKNOWN: the texts of the errors, the length limit of a name, and the time of `COMPACT_UNIT_FRAME_PROFILES_LOADED`, which the simulator does not send.
- [ ] Talents of the time before the talent trees (answer 651e): the client has no talent in rows, so `GetTalentInfoByID`, `GetTalentLink` and `GetInspectTalent` give no value, `LearnTalent` and `LearnTalents` give false, and `GetMaxTalentTier` is 0 (INFERRED). VERIFIED: `GetFailedTalentIDs` and `GetFailedPVPTalentIDs` give a new table; `RemovePvpTalent` and `UnlearnSpecialization` check their argument and give no value; `GetPrimarySpecialization` is the stored specialization ID, 0 without one; `GetNumUnspentPvpTalents` is four minus the occupied slots. INFERRED: `LearnPvpTalents` puts each talent into a free slot that accepts it and is true when one was learned; PTR reads the IDs from the second argument. `GetSpecializationSpells(specIndex)` gives pairs of spell ID and level. `IsSpellClassOrSpec` gives the names of the specialization and the class, each nil without one (order: public wiki).
- [ ] Player against player (answer 651f; war games: [war-games.md](war-games.md)): `GetBattlefieldTeamInfo(index)` gives nil and four zeros without the team, `GetBattlegroundPoints` 0, 0, and `GetRatedBattleGroundInfo` no value, because `BattlemasterList` has no row 99 (VERIFIED for the three builds). `GetPreviousArenaSeason` is the current season less one, not below 0 (INFERRED; also on Wrath).
- [ ] Quests (answer 651g, `src/lua_api/globals/quest_surface/old_quest_queries.rs`): `GetActiveLevel`, `GetAvailableLevel` and `IsAvailableQuestTrivial` read the rows of the open dialog, `QuestIsDaily` and `QuestIsWeekly` the frequency of the open quest, and `GetNumQuestLogTasks` counts the task rows of the log. INFERRED: `QuestGetAutoLaunched` is the launch flag of the open quest. The simulator has no data for the expansion, breadcrumb, story, turn-in portrait and skill reward of a quest, for a treasure picker, or for a dig site: these calls check their arguments and give the no-data result of the client.
- [ ] Loot, trade and archaeology (answer 651h, `src/lua_api/globals/real/loot_and_trade_old_queries.rs`): `GetLootInfo` gives a new table with one row for each loot slot (field names: public wiki). `GetLootSourceInfo(slot)` gives nil and the quantity, because the source of a slot is not known (INFERRED), and no value without the slot. `SetLootPortrait(texture)` sets the picture of an unknown portrait and gives false (VERIFIED: false without a source; the picture is INFERRED). The trade currencies are 0, 0. `GetActiveArtifactByRace(index)` gives the eight values of the selected project of that race. INFERRED: `CanItemBeSocketedToArtifact(itemID)` is true for the keystone of the selected race.
- [ ] Recipe list (answer 651h): `C_TradeSkillUI.GetRecipeItemLevelFilter` gives the two numbers of the filter, 0 without one. INFERRED: `IsRecipeSearchInProgress` is true until the list update of a changed filter, and `GetSubCategories(categoryID)` gives the children that hold recipes of the open window, in display order. A craft of several items does not repeat here, so `IsRecipeRepeating` is false.
- [ ] Pets, vehicles and movement (answer 651i): `C_PetJournal.PetIsUsable(petGUID)` is true for an owned pet; `PetIsCapturable` and `IsJournalReadOnly` are false (INFERRED). `SummonRandomCritter` summons one of all owned pets. `CanSwitchVehicleSeats` answers as `CanSwitchVehicleSeat`, and `IsUsingVehicleControls` is true while the player controls a vehicle. `VehicleAimRequestAngle(angle)` sets the pitch in radians (INFERRED) and ignores its argument without a vehicle. A vehicle has no aim power here. `PetStopAttack` ends an attack, after which the pet follows the player (INFERRED), and `IsPetAttackActive` tells whether it attacks. INFERRED: after `SetMoveEnabled(false)` no movement command moves the player. `SetGamePadFreeLook(flag)` sets what `IsGamePadFreelookEnabled` reads.
- [ ] Macros, achievements and chat (answer 651j): `SetMacroSpell` and `SetMacroItem` are in `macro-getters.md`. `GetModifiedClickAction(index)` gives the action names in alphabetical order (INFERRED), nil outside `GetNumModifiedClickActions()`. `ClearAchievementSearchString` ends a search and sends `ACHIEVEMENT_SEARCH_UPDATED`. The latest completed achievements of the compared player are at most five, the newest first; the latest statistics are at most five. `GetNumComparisonCompletedAchievements` gives the number of achievements and that of the compared player, 0 and 0 without a comparison. `IsBNLogin` is always true. `BNTokenFindName(text)` gives the text before and after a `|K...|k` name (INFERRED), or no value. The two `Channel...Silent` functions only check their arguments.

## Known gaps

- The simulator has no time of the last change of a statistic: `GetLatestUpdatedStats` and `GetLatestUpdatedComparisonStats` give the lowest IDs that have a value.
- UNKNOWN: the command that each slot of `SetSpellbookPetAction` runs and the result of `SummonRandomCritter`. `SetTurnEnabled` has no effect, because the turn commands have none.
- A row of `GetLootInfo` has seven of the nine fields of the client; the names of the two others are UNKNOWN. No loot slot has a source, and no master loot roll exists.
- `SetPOIIconOverlapDistance` changes nothing: the simulator does not move the icons of a map apart.
- `C_Spell.GetAuraStatChanges` leaves out amounts that depend on a level.
- `C_EncounterJournal.SetPreviewMythicPlusLevel` and `SetPreviewPvpTier` change nothing: the journal loot has no item levels for them.
- The byte counts of a measured call are the net change of the collector's total, not two independent counters.
- The simulator draws no icon for a virtual item.

## Tests asserting this spec

- `tests/documented_client_functions.rs`
- `tests/documented_catalog_lists.rs`
- `tests/modern_retail_functions.rs`
- `tests/api_gaps_81_bindings.rs`
- `tests/cursor_slot_compatibility_api.rs`
- `tests/blizzard_progression_lane.rs`
