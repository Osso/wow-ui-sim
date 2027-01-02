# Supplied client service and editor observations

**Profiles:** Retail and WoW Forever. The server or scene producer is not modeled for these read-only queries. Each `A_Admin` setter replaces one typed observation record from a JSON object. Omitted fields become false, zero for counts or unsupplied numeric IDs, an empty string or list, or an absent optional value. These defaults describe an empty simulated scenario, not native login state. Invalid JSON, unknown fields, and incorrect field types raise an error without changing the previous record. Setters do not fire gameplay events or grant permission to related mutations.

Retirement: replace each observation with the corresponding service or scene producer when that producer is modeled; do not maintain duplicate state.

All queries below return the named field unless noted. Both profile declarations are cited alongside the registration.

## `A_Admin.SetPlayerFeatureState(json)`

| JSON field | Type | Query |
|---|---|---|
| `areaLootAllowed` | boolean | `C_PlayerInfo.CanPlayerUseAreaLoot` |
| `accountInventoryLocked` | boolean | `C_PlayerInfo.HasAccountInventoryLock` |
| `accountBankEnabled` | boolean | `C_PlayerInfo.IsAccountBankEnabled` |
| `characterBankEnabled` | boolean | `C_PlayerInfo.IsCharacterBankEnabled` |
| `heroicWorldTier` | boolean | `C_PlayerInfo.IsPlayerInTimerunningHeroicWorldTier` |
| `selfFoundActive` | boolean | `C_PlayerInfo.IsSelfFoundActive` |
| `viewableBankTypes` | ordered list of `BankType` (Character 0, Guild 1, Account 2) | `C_Bank.FetchViewableBankTypes` |
| `mentorChannelId` | channel ID (zero when no channel supplied) | `C_ChatInfo.GetMentorChannelID` |

Example: `A_Admin.SetPlayerFeatureState('{"areaLootAllowed":true,"accountInventoryLocked":false,"accountBankEnabled":true,"characterBankEnabled":false,"heroicWorldTier":true,"selfFoundActive":false}')`.

## `A_Admin.SetGroupActivityState(json)`

| JSON field | Type | Query |
|---|---|---|
| `invitationsAllowed` | boolean | `C_PartyInfo.CanInvite` |
| `delveComplete` | boolean | `C_PartyInfo.IsDelveComplete` |
| `delveInProgress` | boolean | `C_PartyInfo.IsDelveInProgress` (false if complete) |
| `abandonVoteCooldown` | optional `{durationSeconds,timeLeftSeconds}` | `C_PartyInfo.GetInstanceAbandonVoteCooldownTime` |
| `nearbyCreatures` | creature ID to array of `{x,y,distance}` | `ClosestUnitPosition` (nearest matching row) |

Example: `A_Admin.SetGroupActivityState('{"invitationsAllowed":true,"delveComplete":false}')`.

## `A_Admin.SetPvpProgressState(json)`

| JSON field | Type | Query |
|---|---|---|
| `arenaSkirmishWonToday` | boolean | `C_PvP.HasArenaSkirmishWinToday` |
| `trainingArenaWonToday` | boolean | `C_PvP.HasRandomTrainingGroundArenaWinToday` |
| `trainingBgWonToday` | boolean | `C_PvP.HasRandomTrainingGroundBGWinToday` |
| `activeMatchRegistered` | boolean | `C_PvP.IsActiveMatchRegistered` |
| `warModeEnabled` | boolean | `C_PvP.IsWarModeFeatureEnabled` |
| `weeklyRewardAchieved / lastWeekRewardAchieved / lastWeekRewardClaimed / tierMaxFromWins` | three booleans and unsigned tier number, in order | `C_PvP.GetWeeklyChestInfo` |
| `soloRbgBrawlMinItemLevel` | minimum item level (zero when not supplied) | `C_PvP.GetBrawlSoloRBGMinItemLevel` |

Example: `A_Admin.SetPvpProgressState('{"arenaSkirmishWonToday":true,"trainingArenaWonToday":false,"trainingBgWonToday":true,"activeMatchRegistered":false,"warModeEnabled":true}')`.

## `A_Admin.SetWeeklyRewardStatus(json)`

| JSON field | Type | Query |
|---|---|---|
| `rewardsGenerated` | boolean | `C_WeeklyRewards.HasGeneratedRewards` |
| `weeklyChestRetired` | boolean | `C_WeeklyRewards.IsWeeklyChestRetired` |

Example: `A_Admin.SetWeeklyRewardStatus('{"rewardsGenerated":true,"weeklyChestRetired":false}')`.

## `A_Admin.SetWorldContentAvailability(json)`

| JSON field | Type | Query |
|---|---|---|
| `clubFinderShown` | boolean | `C_ClubFinder.ShouldShowClubFinder` |
| `reservoirAccessible` | boolean | `C_CovenantSanctumUI.CanAccessReservoir` |
| `sanctumType` | optional numeric ID; returns nil when absent | `C_CovenantSanctumUI.GetSanctumType` |
| `invasionsInPlayerArea` | boolean | `C_InvasionInfo.AreInvasionsAvailable` |
| `immersiveInteractionActive` | boolean | `C_ImmersiveInteraction.HasImmersiveInteraction` |
| `raidLockExtensionEnabled` | boolean | `C_RaidLocks.IsRaidLockExtendFeatureEnabled` |
| `raidLockExtensionSupported` (Forever) | boolean, independent of enabled state | `C_RaidLocks.IsRaidLockExtendFeatureSupported` |
| `availableCampaignIds` | ordered array of numeric IDs | `C_CampaignInfo.GetAvailableCampaigns` |
| `defaultOrderSkillLineId` | optional numeric ID; returns nil when absent | `C_CraftingOrders.GetDefaultOrdersSkillLine` |
| `delveSeasonAffixSpellIds` | ordered array of numeric IDs | `C_DelvesUI.GetDelvesAffixSpellsForSeason` |
| `clubFinderFocusFlags` | list of distinct focus flag IDs; returns count | `C_ClubFinder.GetPlayerSettingsFocusFlagsSelectedCount` |
| `delveSeasonFactionId` | faction ID (zero when no season supplied) | `C_DelvesUI.GetDelvesFactionForSeason` |
| `pvpAllowed / pvpFailureReason` | boolean and string (default empty reason); returned in that order | `C_LFGInfo.CanPlayerUsePVP` |

Example: `A_Admin.SetWorldContentAvailability('{"clubFinderShown":true,"reservoirAccessible":false,"sanctumType":3,"invasionsInPlayerArea":false,"immersiveInteractionActive":true,"raidLockExtensionEnabled":false,"availableCampaignIds":[838,1296],"defaultOrderSkillLineId":8,"delveSeasonAffixSpellIds":[840,1298]}')`.

## `A_Admin.SetMinimapViewRadius(radius)`

Retail and Forever: supply a positive, finite view radius in world yards. The original HybridMinimap zoom calculation reads this observation. No event is emitted; zoom transitions and native initial radius are not inferred. The existing simulator scenario starts at 200 yards until the host supplies another value.

## `A_Admin.SetMinimapPresentationState(json)`

| JSON field | Type | Query |
|---|---|---|
| `rotationIgnored` | boolean | `C_Minimap.IsRotateMinimapIgnored` |
| `trackingBattlePets` | boolean | `C_Minimap.IsTrackingBattlePets` |
| `canTrackBattlePets` | boolean | `C_Minimap.CanTrackBattlePets` (INFERRED supplied capability, independent of the active tracking toggle; false when unsupplied) |
| `questPoiWorldEffectCount` | nonnegative integer count | `C_Minimap.GetNumQuestPOIWorldEffects` |

Example: `A_Admin.SetMinimapPresentationState('{"rotationIgnored":true,"trackingBattlePets":false,"questPoiWorldEffectCount":9}')`.

## `A_Admin.SetHousingEditorObservation(json)`

| JSON field | Type | Query |
|---|---|---|
| `basicExteriorHovered` | boolean | `C_HousingBasicMode.IsHouseExteriorHovered` |
| `basicHoveredDecorGuid` | optional nonempty GUID; query is whether supplied | `C_HousingBasicMode.IsHoveringDecor` |
| `cleanupHoveredDecorGuid` | optional nonempty GUID; query is whether supplied | `C_HousingCleanupMode.IsHoveringDecor` |
| `customizeHoveredDecorGuid` | optional nonempty GUID; query is whether supplied | `C_HousingCustomizeMode.IsHoveringDecor` |
| `expertExteriorHovered` | boolean | `C_HousingExpertMode.IsHouseExteriorHovered` |
| `expertHoveredDecorGuid` | optional nonempty GUID; query is whether supplied | `C_HousingExpertMode.IsHoveringDecor` |
| `selectedRoomGuid` | optional GUID; no return when absent | `C_HousingLayout.GetSelectedRoom` |
| `selectedStairwellRoomCount` | nonnegative integer count | `C_HousingLayout.GetSelectedStairwellRoomCount` |
| `previewDyeItemCount` | nonnegative integer count | `C_HousingCustomizeMode.GetNumDyesToSpendOnSelectedDecor` |
| `inOtherPlayersPlot` | boolean | `C_HousingNeighborhood.IsPlayerInOtherPlayersPlot` |

Example: `A_Admin.SetHousingEditorObservation('{"basicExteriorHovered":true,"basicHoveredDecorGuid":null,"cleanupHoveredDecorGuid":"HousingDecor-0-0-0-0-000000000067","customizeHoveredDecorGuid":null,"expertExteriorHovered":true,"expertHoveredDecorGuid":null,"selectedRoomGuid":"Housing-0-0-0-0-000000004001","selectedStairwellRoomCount":14,"previewDyeItemCount":15,"inOtherPlayersPlot":true}')`.

## `A_Admin.SetCollectionObservation(json)`

| JSON field | Type | Query |
|---|---|---|
| `equippedArtifactRelicItemIds` | list of slotted item IDs of the equipped artifact (not the viewed artifact); returns true when nonempty | `C_ArtifactUI.DoesEquippedArtifactHaveAnyRelicsSlotted` |
| `favoriteAppearanceIds` | set of favorite visual IDs; the native-facing setter updates this same set | `C_TransmogCollection.HasFavorites`, `GetIsAppearanceFavorite`, `SetIsAppearanceFavorite` |
| `accountCollectableSources` | set of source IDs that the account can collect, independent of the player policy | `C_TransmogCollection.AccountCanCollectSource` |
| `appearanceDetails` | source-ID keyed object with explicit boolean restriction fields: `sourceIsCollectedPermanent`, `sourceIsCollectedConditional`, `meetsTransmogPlayerCondition`, `appearanceHasAnyNonLevelRequirements`, `appearanceMeetsNonLevelRequirements`, `appearanceIsUsable`, `sourceIsKnown`, `canDisplayOnPlayer`, `isAnySourceValidForPlayer` | `C_TransmogCollection.GetAppearanceInfoBySource` |
| `illusionStrings` | illusion source-ID keyed object with `name`, `hyperlink` and optional `sourceText` strings, separate from the six fields of the supplied illusion record | `C_TransmogCollection.GetIllusionStrings` |

The source catalog supplies appearance identity, category, collection state and appearance source count. The existing `SimState.transmog_collectable_sources` input supplies separate player eligibility. A source without that input has no player conditions. No account policy is inferred from an item's name or icon.

## Covenant Renown

`A_Admin.SetCovenantRenown(covenantID, level, levels, weeklyCapped, catchUp)` supplies the active covenant and its progression. `levels` is an ordered dense array of `{level, locked, isMilestone, isCapstone}` rows from 1 to the maximum. Changing the active level emits `COVENANT_SANCTUM_RENOWN_LEVEL_CHANGED(new, old)`. Flags are supplied observations, not native policy.

`A_Admin.SetCovenantRenownRewards(covenantID, level, rewards)` replaces the ordered reward rows for this pair. Each row has `uiOrder`, optional `itemID`, `spellID`, `mountID`, `transmogID`, `transmogSetID`, `titleMaskID`, `garrFollowerID`, `transmogIllusionSourceID`, `icon`, `name`, `description`, and `toastDescription` fields. An empty list removes the pair's reward rows. Retail and Forever only.

## `A_Admin.SetGamePadConfigurationIDs(json)`

Replaces the supplied configuration ID list with an ordered JSON array. Each object has optional `vendorID` and `productID` unsigned numeric fields. `C_GamePad.GetAllConfigIDs` returns independent copies of these records. This input does not connect a physical device or alter any active mapping.

Example: `A_Admin.SetGamePadConfigurationIDs('[{"vendorID":1356,"productID":1476},{"vendorID":1118}]')`.

## Commentator readings

`A_Admin.SetCommentatorReadings(json)` replaces the supplied numeric spectator movement settings and directory limits. It defaults to zero-valued observations, not native startup settings. It does not simulate camera motion, native setter validation, or render a 3D view. Input fields (camel case): `forcedHorizontalConvergenceDistance`, `forcedHorizontalConvergenceMs`, `excludeDistance`, `hardlockWeight`, `horizontalSmoothingAngle`, `lookAtLerpAmount`, `maxPlayersPerTeam`, `maxTeams`, `horizontalHoldMs`, `verticalHoldMs`, `horizontalSmoothingMs`, `verticalSmoothingMs`, `mapCount`, `positionLerpAmount`, `softlockWeight`, `speedFactor`.

## Additional supplied activity and catalog observations

These are observed host data rather than native eligibility calculations. The empty observation returns zero for required numeric values, false for booleans, and nil for optional values. Keys are documented identifiers or unit tokens. Sets are arrays of IDs or unit tokens; objects use the relevant ID as key.

### QuestObservation

`A_Admin.SetQuestContentObservation(json)` replaces these supplied fields; omitted keys clear their previous values. `contentPushQuestIds` (array<u32>), `invasionQuestIds` (array<u32>), `recentlyReplayedQuestIds` (array<u32>), `activeQuestUnits` (array<String>), `normalSortCampaignIds` (array<u32>), `delveRewardEligibleUnits` (array<String>), `pendingContributionIds` (array<u32>), `contributionsAwaitingRewardData` (array<u32>).

### ActivityReadings

`A_Admin.SetActivityReadings(json)` replaces these supplied fields; omitted keys clear their previous values. `arenaCurrencyLimit` (f64), `barberPreviewCost` (f64), `challengeStartTime` (f64), `pvpMatchBracket` (f64), `pvpMatchDuration` (f64), `guildReputationExpiration` (Option<f64>), `drawMinimapGroundTextures` (bool), `atStableMaster` (bool). On Retail and Forever, omission restores the draw request to true. `forceMinimapGroundTextures` (bool, default false) supplies the independent override; `SetDrawGroundTextures` does not change it.

### AdvancementReadings

`A_Admin.SetAdvancementReadings(json)` replaces these supplied fields; omitted keys clear their previous values. `deactivatableEssenceMilestones` (array<u32>), `usableEssenceCount` (f64), `professionChildSkillLineId` (f64), `baseSkillLineRecipeIds` (array<u32>), `traitVariationsBySystem` (object<u32, f64>), `soulbindsWithInstalledConduits` (array<u32>), `garrisonTalentPointsByTree` (object<u32, f64>), `gearSequenceLevelsByKeystoneLevel` (object<u32, f64>), `illusionEligibleAppearanceIds` (array<u32>).

### CatalogReadings

`A_Admin.SetCatalogReadings(json)` replaces these supplied fields; omitted keys clear their previous values. `artifactRelicLockReasons` (object<u32, String>), `clubFinderPostingIds` (object<String, f64>), `combinedGamepadDeviceId` (f64), `inspectItemLevels` (object<String, f64>).

### Gamepad mappings

`A_Admin.SetGamePadBindings(json)` replaces the axis-name map (`axisConfigNames`, indexed by device axis) and button map (`buttons`, indexed by device button). Each button contains optional `configName` and `bindingName`. Reverse binding lookups read the same map. Absent entries return nil; duplicate binding names are rejected.

### Forever pet combat stats and talent history

- `A_Admin.SetPetCombatStats(meleeCrit, spellCrit, dodge, meleeHitModifier, spellHitModifier)` replaces five independent finite percentages in the summoned-pet stats snapshot. `GetPetCritChance` returns the first two in order; `GetPetDodgeChance`, `GetPetHitChanceModifier` and `GetPetSpellHitChanceModifier` each return their respective value. Initial zeroes are simulator defaults. The hit modifiers exclude owner-derived hit; the selected Camelot paper doll adds that separately. This input does not model a pet's presence or calculate stats from gear.
- `A_Admin.SetHasEarnedTalentPoint(earned)` replaces the lifetime talent-award history observation read by `C_SpecializationInfo.HasPlayerEarnedATalentPoint`. It is independent of current ranks and player level. False is the empty-history scenario default. On Forever the stored value then sends `PLAYER_TALENT_UPDATE` so the original Talent micro-button re-reads it. INFERRED (R88h266); the native first-award trigger, equal-state emission and synthetic reset counterpart are UNKNOWN.
- `A_Admin.SetEncounterJournalMapEncounters(mapID, rows)` also accepts Forever map records. Rows contain `encounterID`, `mapX`, `mapY`, and `completed`; replacing the map rows updates completion by encounter ID and the map enumeration. Unknown encounter IDs return false, and unknown maps return empty lists under the existing simulator model.

### Pet display catalog

`A_Admin.SetPetDisplayCatalog(json)` replaces `species`, an object indexed by species ID. Each entry contains `randomDisplay` (boolean) and `displays` (ordered array of `{displayId, probability}`). The API projects the supplied probability without conversion, and uses one-based display indices. An absent species or index returns nil.

### Existing model inputs

- `A_Admin.SetQuestCampaignAssociations(json)` replaces the positive quest ID to positive campaign ID map already read by `C_CampaignInfo.GetCampaignID`.
- `A_Admin.SetCurrencyAccountWide(currencyID, accountWide)` updates an existing currency row, rejecting unknown IDs.
- `A_Admin.SetNewTransmogSources(json)` replaces the set of newly collected source IDs, shared with `C_TransmogCollection.IsNewAppearance`. `ClearNewSource` removes the specified source. Native notification semantics are unverified.
- `A_Admin.SetMythicPlusSeasonValues(display, milestone, reward)` updates the three current season IDs, sharing the display-season value with the existing Mythic+ model.
- `A_Admin.SetLastMythicPlusWeeklyBest(json)` supplies `[challengeMapID, level]` or `null`; this cache is distinct from the weekly chest and current per-map history.

The merchant buyback ID query reads the existing one-based buyback list supplied by `A_Admin.AddBuybackItem`.

### Activity catalogs

`A_Admin.SetActivityCatalog(json)` replaces supplied activity records by level or type. `mythicRewardLevels` maps difficulty level to `{weekly, endOfRun}`. `mythicRewardIncreases` maps level to `{nextLevel, itemLevel}` (both optional); presence of a row says season data was supplied for that level. The numeric reward pair defaults to zero, and an absent increase row returns false, nil, nil. `jailersTowerTypeNames` maps a run type to a localized string (nil if absent). `levelUpDungeons`, `levelUpRaids`, `unlockedDungeons`, and `unlockedRaids` map character levels to ordered lists of instance IDs. Level-up queries return an empty list if absent; the unlocked-instance API returns no values if absent. These records do not simulate unlock rules.

`A_Admin.SetHousingLayoutCatalog(json)` replaces `roomFloors` (object mapping existing model room identifiers to floor numbers) and `roomRecordsWithStairs` (array of room template record IDs). The occupancy query uses the same room-floor map as the existing layout range queries; the template property does not confuse room instance IDs with template record IDs. Omitted fields clear the corresponding input.

`A_Admin.AddAuctionReplicateItem(name, texture, count, qualityID, usable, level, levelType, itemLink?, timeLeft?)` accepts the two additional fields on the existing scan row. The link is optional and the time-left reading defaults to zero. The new queries use the same zero-based index as the existing scan-row API. The supplied time-left value is returned unchanged; native units and invalid-index behavior are not asserted.

`A_Admin.SetClientCatalog(json)` replaces the supplied `equippedArtifactRelicSlots` (array of objects with boolean `unlocked`), `topRightNotchRegion` ({left, right, top, bottom} in the API's coordinate units), and `professionSpells` (object keyed by profession ID, each value contains an ordered `all` list and `bySkillLine` map of ordered spell lists). The relic slot query counts the supplied slots, optionally excluding locked slots. The notch query has four zero outputs when no region is supplied. The profession query returns the requested list, or an empty list if absent.

### Client and player global observations

On PTR, `A_Admin.SetGlobalObservations(json)` accepts `partyLfgBackfillAllowed` and `characterNewlyBoosted` (booleans), and `lfdRoleRestrictions` (a dungeon-ID keyed object of three booleans in tank, healer, damage order). Omitted fields reset to false or empty. Other keys cause an error before mutation. The shared Retail/Forever setter accepts `lfdRoleRestrictions` on Retail; Forever rejects that key before mutation.

On Retail and Forever, `A_Admin.SetGlobalObservations(json)` replaces supplied client/session/player status. The following boolean keys default to false: `dualWieldAllowed`, `dualWieldPenalty`, `ignoreDualWieldWeapon`, `showResetInstances`, `consoleActive`, `taxiBenchmarkMode`, `collisionEnabled`, `tournamentRealm`, `specialSplashScreen`, `splashFrameAllowed`. `jailersTowerLevel` and `nativeRealmId` are nonnegative integer readings (zero if absent). `osLocale` is the supplied OS locale string (empty if absent); it is independent of the WoW locale. `parentalKickSeconds` is an optional remaining-time observation; it returns nil if not supplied. These read-only observations do not enable dual wield, mutate a realm, schedule a parental-control disconnect, alter movement collision, or determine native eligibility.

INFERRED: On every client but Wrath, `professionBagItemIds` classifies equipped bags only. The list cannot change an item's inventory kind. See [equipped profession-bag classification](../specs/inventory-profession-bag.md).

On Forever, `platformHandheld` and `displayRaidRolesInSocialFrame` also default to false. `PlatformIsHandheld()` and `ShouldDisplayRaidRolesInSocialFrame()` read these independent observations. They do not change the active input device or calculate raid eligibility. Native detection and policy are unknown.

### Interaction catalogs

`A_Admin.SetInteractionCatalog(json)` replaces these typed host catalogs:

| Key | Input | Default when absent |
|---|---|---|
| `dungeons` | map dungeon ID to `{name, iconId, link?}` | no values |
| `gossipWidgets` | map gossip option ID to ordered `[{widgetType,uiWidgetSetId}]` | nil |
| `battlegroundsByLevel` | map level to ordered `[{id,icon,name,isEpic}]` | empty array |
| `allowedClassIds` | array of class IDs permitted in the supplied game mode | false |
| `currentCompanionScene`, `companionScenes` | scene ID for an omitted companion selector, and map companion ID to scene ID | zero |
| `professionRootPaths` | map tab tree ID to root **path** ID, not root trait-node ID | nil |

The input supplies records, not matchmaking, rendering, class eligibility policy or profession unlock rules. Each API result table is a copy of the supplied data.

`A_Admin.SetConsoleCollectionCatalog(json)` replaces `collections`, a map of collection IDs to `{name, tag?, elements}`. `elements` is an ordered array of `{collectionId?, consoleScriptId?}`. Duplicate tags are rejected. ID and tag queries return the same collection name/ID, nil when absent; the elements query returns an empty table when absent. The optional key `scripts` maps script IDs to `{name, help?, script, params?, isLuaScript?}` for `C_ConsoleScriptCollection.GetScriptData`. It does not execute or load scripts.

### Existing record projections

- `A_Admin.SetActionProfessionQuality(slot, json)` updates the existing action-bar overlay row, `{inventoryQuality, iconInventory, iconQualityContainer}`; JSON `null` removes the row. Both quality queries read the same row.
- `A_Admin.SetCurrencyQuantityObservation(json)` updates an existing currency row: `currencyId`, `quantity`, `maxQuantity`, `quantityEarnedThisWeek`, `maxWeeklyQuantity`, `totalEarned`, `useTotalEarnedForMaxQty`. Cap queries compare the corresponding amount to the positive limit (quantity or total-earned according to its existing flag); zero limit is uncapped. No native invalid-ID or server cap policy is asserted. On Forever the stored row then sends the declared five-field `CURRENCY_DISPLAY_UPDATE` (type, quantity, signed change; gain source and destroy reason nil) so the original watched strip re-reads it. VERIFIED shape (R88h266); which native path an Admin write corresponds to, and upstream equality suppression, are INFERRED/UNKNOWN.
- `A_Admin.SetTransmogSetSlotSources(json)` supplies `{setId, slot, sources}` to the existing transmog set slot-source map. The query returns the ordered row; an unsupplied row returns no values.

`C_ColorUtil.ConvertHSLToHSV` and `C_ColorUtil.ConvertHSVToRGB` implement normalized-turn color conversions in Rust, retaining the existing simulator color arithmetic and nil-to-zero behavior. They need no host input.

`A_Admin.SetItemUpgradeWatermarks(json)` replaces `itemSlots` (map item ID to item redundancy slot) and `watermarks` (map redundancy slot to `{character, account}` item levels). Item queries resolve ID, link or name with the existing item selector. Both watermark queries read the same slot row; unsupplied rows return no values.

On Retail and Forever, `characterNewlyBoosted` (boolean, default false) drives the original splash consumer. On Retail, PTR, Forever, Mists and Wrath, `A_Admin.SetCurrentArenaSeason(season)` (nonnegative integer, default zero, 8 on Wrath) supplies the season of `GetCurrentArenaSeason()`. Retail and PTR also accept `partyLfgBackfillAllowed` (boolean, default false), which controls retention of the original deferred LFG continue offer. INFERRED: these values represent host observations, not native eligibility or season calculations. See [boost status](../specs/newly-boosted-character.md), [current arena season](../specs/current-arena-season.md) and [LFG backfill eligibility](../specs/lfg-backfill-eligibility.md).

`A_Admin.SetGlobalObservations` also accepts `mapsWithDifficultyChange` (permitted map IDs) and `currentMapDifficultyChangeAllowed` (the observation for an omitted map ID). `CanMapChangeDifficulty` uses the supplied selector; native difficulty eligibility is not inferred.

Retail and Forever also expose the following independent observations. `cpuBound` is an optional boolean (`IsCpuBound` returns nil if absent). `pvpGearStatRules` and `showIslandsWeeklyPoi` are boolean inputs, defaulting to false in an empty scenario. `playerDifficultyChange` is an optional pair `[canChange, notOnCooldown]`; `CanChangePlayerDifficulty` returns both values or no values when absent. It is independent of the map-level query. These inputs do not calculate GPU timing, PvP scaling, quest eligibility or difficulty cooldowns.

`A_Admin.SetPVPRecentStats(sessionHonorable, sessionDishonorable, yesterdayHonorable, yesterdayDishonorable)` replaces the two nonnegative kill count pairs in the existing honor snapshot. `GetPVPSessionStats` and `GetPVPYesterdayStats` return their respective pairs on Retail and Forever. On Wrath the second number of each pair is the honor of that day, as the stock `PVPFrame.lua` reads it (INFERRED). The lifetime snapshot is unchanged. Native collection and epoch boundaries remain unverified.

`A_Admin.SetUnitObservations(json)` replaces `units`, an object keyed by unit token. Each row contains `trivial` (boolean), `powerBarTimers` (nonnegative count), `healthModifier`, `powerModifier` (numeric readings), `alliedRace` and `heritageArmorUnlocked` (booleans). Absent entries use false and zero. The queries report the host values without calculating native scaling or heritage unlock policy.

### Additional catalog fields

- The auction scan row accepts two more optional arguments after `timeLeft`: `creatureID, displayID` (both supplied or both omitted). `GetReplicateItemBattlePetInfo` returns the pair from that row, or no values if absent. `SetActivityCatalog.cancelableAuctionIds` supplies IDs allowed to cancel; the predicate also requires a current owned-auction row. No cancellation policy or transaction is inferred.
- `SetClientCatalog.equippedArtifactRelicSlots` entries can include `info: {name, icon, slotTypeName, link}`. The slot info query uses one-based slot indices; absent info returns no values. `relicItemLevelIncreases` maps item IDs to supplied increase values, with the existing item selector handling names and links.
- `SetClientCatalog.gamepadPower` maps device IDs to the documented power-level enum names; `currentGamepadPower` supplies the omitted-device reading. Missing values use the documented `Unknown` enum value.
- `SetCollectionObservation.petCreatures` maps creature IDs to `{speciesId, maxAllowed}` rows. Owned counts are the collected journal rows of that species, not a separate count. Unknown creature IDs return the supplied-model empty pair, 0,0.
- `C_AddOns.GetAddOnOptionalDependencies` reads the existing TOC cache's optional dependency list and returns the names as variadic values.

`A_Admin.SetServiceCatalog(json)` replaces three service catalogs. `resetQuotes` maps a garrison talent tree ID to `{goldCost,currencyCosts:[{currencyType,currencyQuantity}]}`. `researchQuotes` is an array of `{key:{talentId,researchRank,treeId,pointIndex,isRespec},cost:{goldCost,currencyCosts},durationSecs}` with unique keys. Missing quotes have zero gold/duration and empty currencies; the input does not determine native reset or research eligibility. `vendors` maps collectable entry IDs to `{creatureName,zoneName?,currencyType?,cost?}`; absent vendor data returns no values.

### Additional Forever supplied reads

- `A_Admin.SetActiveLfgDungeon(dungeonID)` sets the existing instance LFG dungeon identity; nil clears it. The ID must exist in the simulator dungeon catalog.
- `A_Admin.SetBountySetMaps(bountySetID, mapIDs)` replaces that set's ordered array of map IDs. Unsupplied sets are empty; the original MapUtil consumer caches its first read per set ID.
- `A_Admin.SetSocialSquelched(squelched)` supplies the simulated social restriction flag, false initially. It does not model server-side account policy or notification.
- `A_Admin.SetExpansionLandingPageUnlocked(unlocked)` supplies the shared Midnight landing-page input, false initially. The currently modeled query uses that input for expansion ID 11 and returns false for other IDs. Native Forever expansion availability remains unverified.

- `A_Admin.SetGamePadRawDevices(json)` replaces the ordered array of raw device snapshots. Each row requires `deviceID`, `name`, `vendorID`, `productID`, `rawButtons` (boolean array), and `rawAxes` (number array). Device IDs must be unique. Counts are the corresponding array lengths; absent devices return nil. `[]` clears the snapshot. This does not poll hardware or alter mapped stick state.
- `A_Admin.SetMerchantCurrencies(json)` replaces the ordered array of currency IDs for the merchant currency footer. `[]` clears it. The original merchant frame reads these IDs from `C_MerchantFrame.GetMerchantCurrencies` and resolves the currency names and amounts through the existing currency model.

- `A_Admin.SetAvailablePetSpecInfos(records)` accepts the existing typed array of `specID`, `specIndex`, and `specializationName` on Forever. No default specialization rows are inferred; nil resets to an empty list.

On Retail and Forever, `SetGlobalObservations` also accepts `accountSecured` (boolean, defaults to the previous secured-account scenario), `playTimeStatus` (`normal`, `partial`, or `exhausted`), and `billingTimeRested` (nonnegative minutes, default zero). INFERRED: these are supplied observations; no native billing or account-security policy is calculated. The original backpack extended-slot button and PlayerFrame playtime presentation consume these values.

`A_Admin.SetPendingTargetSpell(spellID, isEnchanting, jumpsUpgradeTrack, replacesBonusTree, checksItemCondition?, canTargetQuest?)` supplies the pending target spell metadata on Retail and Forever. INFERRED: both optional observations default to false for existing scenarios. The original `ItemButtonUtil.GetItemContext` uses the item-condition flag; `SpellCanTargetQuest()` reads the quest flag. Changing this flag publishes `CURRENT_SPELL_CAST_CHANGED` after the new value is available, and `SpellStopTargeting()` clears the pending record. The original WorldMap action button checks the quest flag on that event; the native eligibility predicate and exact event timing are unknown.

## Garrison talent catalog and progress

`A_Admin.SetCurrentGarrisonTalentTree(treeID?)` supplies or clears the active tree ID on Retail and Forever. It does not open a frame, publish an event, or change talent progress. A Forever host catalog may supply tree fields `currencyID` and `treeType`.

On Retail and Forever, `A_Admin.SetGarrisonTalentProgress(json)` replaces the snapshot. Pass `observedAt` (Unix seconds) and `talents` (object keyed by talent ID). Each row has `rank`, `selected`, optional `availability` (a `GarrisonTalentAvailability` enum value), and optional `activeResearch` (`{startTime,duration}`, seconds). Optional `conditionMet` and `playerConditionReason` drive the original disabled-row condition read. `researchDescription` is optional. A separate `unlockWorldQuests` object, if supplied, replaces the talent-to-quest ID mapping used by Anima Diversion. Supplying an empty `talents` object clears progress. Research expires against the simulation clock; a new observation is required to award rank or change availability. The setter does not fire events.

Forever also accepts `A_Admin.SetGarrisonTalentCatalog(json)` to replace `trees` and `talents` (objects keyed by IDs). Use the record schema in the [Retail projection](../../data/blizzard/db2/retail-12.1.5.70783/garrison-talent-catalog.json) for the input format, not as Forever data. Tree membership comes from each talent's `treeID`; talent `ranks` contain the zero-based `index`, `duration`, `perkSpellID`, `goldCost`, and `costs` array. `ability` and `socketInfo` can be nil when unlinked. Supply matching rows for each selected Sanctum feature. The catalog is empty until supplied on Forever. Retail uses its pinned catalog, not the Forever input.

The [collection, recipe and party read projections spec](../specs/collection-recipe-party-read-projections.md) documents `wardrobeAcquisition` in `SetCollectionObservation` and `rankedRecipeSpells` in `SetClientCatalog`.

- `A_Admin.SetCommentatorMatch(json)` replaces current commentator match observations; see [commentator match scoreboard](../specs/commentator-match-scoreboard.md) for fields and semantics.

## Trainer talent reset (all clients except Mists)

`A_Admin.SetTalentMasterInRange(boolean)` supplies the answer of `CheckTalentMasterDist()`; it starts with false. `A_Admin.FireEvent("CONFIRM_TALENT_WIPE", cost, 1)` stores the offer and opens the stock dialog. `ConfirmTalentWipe()` takes the price once and resets the active talents.
