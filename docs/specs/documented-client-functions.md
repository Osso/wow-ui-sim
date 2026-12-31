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

## Known gaps

- Absent, because the answer or the state behind it is unknown: `GetCurrentEventID`, `GetEventTime`, `C_Texture.GetAtlasID`, `C_CurveUtil.EvaluateGameCurve`, the preview levels of `C_EncounterJournal`, the cache calls of `C_ClubFinder`, `TargetTotem`, `TargetToggle`.
- The byte counts of a measured call are the net change of the collector's total, not two independent counters.
- The simulator draws no icon for a virtual item.

## Tests asserting this spec

- `tests/documented_client_functions.rs`
- `tests/documented_catalog_lists.rs`
- `tests/cursor_slot_compatibility_api.rs`
- `tests/blizzard_progression_lane.rs`
