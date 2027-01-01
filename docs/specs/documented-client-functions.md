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

Of Retail, PTR and Forever. The signatures are VERIFIED (API documentation). The behavior is VERIFIED (clean-room answer 647) unless a row says INFERRED.

- [ ] `TargetDirectionEnemy(facing, coneAngle)` and `TargetDirectionFriend`: `facing` is a clockwise world direction, the full cone is at least and by default 22.5 degrees, the range 51 yards. A unit in the cone comes before one outside; outside, the least `distance * (1 - cos)^2` wins. The first choice stays until `TargetDirectionFinished()`. INFERRED: the least world distance wins in the cone, and only units before the player count. Retail and PTR only: Forever has no unit positions here.
- [ ] `TargetToggle()` clears the target, then the soft interaction unit becomes the target. `TargetTotem(slot)` targets the live totem of the slot; another slot does nothing. Calls of add-ons are blocked, also of `TargetDirection*`, `OutageDetected` and `C_GamePad.AddSDLMapping`.
- [ ] `C_AuctionHouse.SearchForItemKeys(itemKeys, sorts)` is a browse search that shows only these items at these item levels.
- [ ] `C_AddOns.ResetDisabledAddOns()` gives every add-on its saved state again, also an enabled one.
- [ ] `C_ArtifactUI.GetRespecArtifactInfo()` and `GetRespecArtifactArtInfo()` give the viewed artifact while the respec window is open, else nothing. The forge camera calls do nothing (no 3D scene).
- [ ] `C_ConsoleScriptCollection.GetScriptData(id)` gives the supplied script, or nil.
- [ ] `C_CurveUtil.EvaluateGameCurve(id, x)` uses the curve tables of the item levels; 0 for an unknown curve.
- [ ] `C_EncounterJournal.GetEncounterJournalLink(type, id, text, difficulty)` gives a `journal` link for the types 0 to 3, with the low 16 bits of the difficulty. `SetPreviewMythicPlusLevel` and `SetPreviewPvpTier` always send `EJ_DIFFICULTY_UPDATE`.
- [ ] `C_Item.GetItemUpgradeInfo(item)` gives a table for each known item, with the track only from a supplied record (INFERRED: else levels of 0); nil for an unknown item, an error for another type.
- [ ] `C_Texture.GetAtlasID(atlas)` gives the `UiTextureAtlas` ID of the element; 0 for an unknown name.
- [ ] `C_TransmogCollection.IsCategoryValidForItem(category, item)` is true only for the category of an appearance of the item.
- [ ] `C_GamePad.AddSDLMapping(platform, mapping)`: false on platform 1, an error above 1. INFERRED: on platform 0 true for a line with a 32-digit GUID and a name.
- [ ] `C_VoiceChat.Logout()` gives `OperationPending`, and `VOICE_CHAT_LOGOUT(Success)` comes later (INFERRED: with the next update); without a session `ClientNotLoggedIn`. `GetProcesses()` gives nothing.
- [ ] `C_Traits.CloseTraitSystemInteraction()` ends the trait system interaction and always sends `TRAIT_SYSTEM_NPC_CLOSED`.
- [ ] `CaseAccentInsensitiveParse(text)` gives the text in lower case and keeps the accents (the rule of the English locale). `SetConsoleKey(key)` does not write the CVar.
- [ ] `C_ClubFinder.CheckAllPlayerApplicantSettings()` sets flags 1 to 11 in `clubFinderPlayerSettings` and `clubFinderPlayerLanguageSettings` to -1.
- [ ] `C_Spell.GetAuraStatChanges(spellID)` gives the fixed aura amounts of the `SpellEffect` table: health (type 34) and a list of `{powerType, amount}` (type 35). PTR also counts type 418 as power, and has a third value, nil without a change: the largest stat change plus the attack power, the crit percent and the melee hit chance taken. The scenario character block of PTR shows them.
- [ ] INFERRED: `C_ReportSystem.CanReportPlayerForLanguage` answers as `CanReportPlayer`.
- [ ] Without the service or the state behind them, these calls only read their arguments: `ReportBug`, `ReportSuggestion`, `OutageDetected`, `OpeningCinematic`, `Stuck`, `C_ReportSystem.ReportStuckInCombat`, `C_Club.SetCommunityID`, `C_Item.EndRefund`, `C_Traits.TalentTestUnlearnSpells`, the three cache calls of `C_ClubFinder`, `C_ChallengeMode.GetGuildLeaders`, `C_CovenantPreview.GetCovenantInfoForPlayerChoiceResponseID`, `C_PvP.GetGlobalPvpScalingInfoForSpecID`, `GetEventTime`. `GetCurrentEventID` gives nil, `C_CatalogShop.BulkPurchaseProducts` false and `GetAvailableTransmogRaceInfos` an empty table.
- [ ] No stock file calls these globals, which the clients still have (VERIFIED: wowless lists). INFERRED from the Classic and Wrath clients: `CanJoinBattlefieldAsGroup()` is false without a battlemaster, `GetNumBattlefieldVehicles()` counts the vehicles on the map of the player, `GetBattlefieldMapIconScale()` is 1, and `GetMaxRewardCurrencies()` is 4.
- [ ] Clean-room answer 651a, for a player without a ticket and without survey data (`src/lua_api/workarounds/permanent/absent_help_service.rs`). VERIFIED: the survey and lag calls check their arguments; `GMSurveyQuestion` and `GMSurveyAnswer` give nil, `GMSurveyNumAnswers` 0; `GMSurveyAnswerSubmit` takes the questions 1 to 15; `GMRequestPlayerInfo(playerName)` records "Access Denied". INFERRED: it raises that error; `DeleteGMTicket`, `GetGMTicket` and `GMResponseResolve` do nothing. The four `GMEuropa…Enabled` functions, `GMItemRestorationButtonEnabled`, `GMQuickTicketSystemEnabled` and `GMQuickTicketSystemThrottled` are false: the simulator has no help service, so no feature flag is on. UNKNOWN: the flags of a live session.
- [ ] Clean-room answer 651c, 19 old guild globals (`src/lua_api/globals/real/guild_old_queries.rs`); usage texts are INFERRED. From the modeled guild: `GuildControlGetRank` gives the selected rank or 0, `GetGuildNewsSort` whether the last `GuildNewsSort` asked for another order than 0, `SetGuildMemberRank(index, rank)` changes the rank of a roster row under the rule of `C_GuildInfo.SetGuildRankOrder`, and `GetPromotionRank(index)` and `GetDemotionRank(index)` give the next rank that this rule permits, or nil. INFERRED: these ranks are one-based; `GuildMasterAbsent` is true while `CanReplaceGuildMaster` is; `IsInAuthenticatedRank` reads rank flag 18 ("Requires Authenticator") of the own rank. `GetGuildMemberRecipes(name, skillID)` records a request for a member with a GUID. The simulator has no guild trade skill list, no achievement points of members and no bonus deposit: these counts are 0, `GetGuildTradeSkillInfo` gives no value, and the header, filter and sort calls only check their arguments. UNKNOWN: the protection of `SetGuildMemberRank` and the events of the refresh callbacks.
- [ ] Clean-room answer 651b, 18 old group finder globals (`src/lua_api/globals/real/group_finder_old_queries.rs`); usage texts are INFERRED. VERIFIED: `SearchLFGGetJoinedID`, `SearchLFGGetPartyResults`, `SearchLFGGetResults` and `SearchLFGLeave` are empty in the client, and `SetLFGComment(text)` discards its text (only Wrath keeps a comment). VERIFIED for a player without entries: `GetBestFlexRaidChoice`, `GetFlexRaidDungeonInfo(index)`, `GetLFGDungeonRewardCapBarInfo(dungeonID)`, `GetLFGRoleUpdateMember(index)` and `SearchLFGGetEncounterResults(index, encounter)` give no value, `GetNumFlexRaidDungeons` gives 0, `SearchLFGGetNumResults` 0 and 0, and `GetLFRChoiceOrder([table])` the cleared table of the caller or a new one. `SearchLFGSort(sortType)`, `SearchLFGJoin(typeID, lfgID)` and `RefreshLFGList` give no value. `GetNumScenarios` counts the rows of `GetScenariosChoiceOrder` (INFERRED); `IsInScenarioGroup` is true for a group in a scenario (INFERRED). UNKNOWN: the result of `SearchLFGJoin` and its protection, the callback of the refresh and sort calls, and the member row of a role check.
- [ ] Clean-room answer 651d, 15 raid frame profile globals (`src/lua_api/globals/real/raid_profiles.rs`), INFERRED unless marked. The profiles live in the session; no stock file of these clients reads them. VERIFIED: the maximum is 5, and a new account has 0. A missing profile gives no values. An unknown option of a present profile, a repeated name, a sixth profile and a wrong word for `sortBy` or `healthText` raise an error. `CreateNewRaidProfile(name, base)` copies the options and the position of the base. `SaveRaidProfileCopy`, `RaidProfileHasUnsavedChanges` and `RestoreRaidProfileFromCopy` cover the options and not the position. The option names and default values are those of the Classic raid frames, and `GetRaidProfileFlattenedOptions` leaves out the `autoActivate…` options. `HasLoadedCUFProfiles` is true after the login. UNKNOWN: the texts of the errors, the length limit of a name, and the time of `COMPACT_UNIT_FRAME_PROFILES_LOADED`, which the simulator does not send.

## Known gaps

- `C_Spell.GetAuraStatChanges` leaves out amounts that depend on a level.
- `C_EncounterJournal.SetPreviewMythicPlusLevel` and `SetPreviewPvpTier` change no item level: the journal loot has none.
- `TargetToggle` has no soft enemy and no soft friend. The hardware event gate of `TargetDirection*` is not modeled.
- Curve types 1 to 4 and 6 are not in the exported curves.
- The rules of `C_ReportSystem.CanReportPlayerForLanguage` about the faction and the language, and the artifact identity of the respec calls, are not modeled.
- The byte counts of a measured call are the net change of the collector's total, not two independent counters.
- The simulator draws no icon for a virtual item.

## Tests asserting this spec

- `tests/documented_client_functions.rs`
- `tests/documented_catalog_lists.rs`
- `tests/modern_retail_functions.rs`
- `tests/api_gaps_81_bindings.rs`
- `tests/cursor_slot_compatibility_api.rs`
- `tests/blizzard_progression_lane.rs`
