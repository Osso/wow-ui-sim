# Admin API (A_Admin)

The `A_Admin` namespace provides administrative functions for controlling simulator state from Lua. These functions are unique to the simulator and do not exist in the real WoW client.

**Implementation:** `src/lua_api/globals/admin_api.rs`, `admin_api_world.rs`, `admin_combat.rs`, `admin_encounter.rs`

## Sections

- [Scenario observations](scenario-observations.md) — Supplied player, group, PvP, weekly reward, world availability, minimap and housing editor state

- [Player Identity](player-identity.md) — SetPlayerName, SetPlayerClass, SetPlayerRace, SetPlayerLevel, SetPlayerSex, SetSkillLines (Forever), SetPlayerTitles (Forever), SetCurrentRegion, SetTravelersLogAvailable
- [Battle.net Account State](battle-net.md) — SetPlayerBattleNetInfo, SetBattleNetAccountFeatures
- [Behavioral messaging](behavioral-messaging.md) — QueueBehavioralNotification, GetBehavioralNotificationReceipts
- Chat restriction (all clients but Wrath): `A_Admin.SetChatMessagingLockdown(restricted)` supplies an explicit boolean for `C_ChatInfo.InChatMessagingLockdown()`. Default false; no event or native restriction inference. See [chat messaging lockdown](../specs/chat-messaging-lockdown.md).
- Encounter events: `A_Admin.SetEncounterEvent(encounterEventID, {spellID, severity, icons, iconFileID, enabled})` adds or replaces one `C_EncounterEvents` record; only the ID removes it. Retail and PTR start with the rows of the client. See [encounter event records](../specs/encounter-event-records.md).
- Forever active event season: `A_Admin.SetActiveTimerunningSeasonID(id)` supplies a nonnegative signed-32-bit ID, independently of the player's timerunning season. Default 0. See [active timerunning season](../specs/active-timerunning-season.md).
- Forever item stats: `A_Admin.SetItemStats(link, stats)` replaces the supplied finite numeric stat map for the exact string link. Missing links have no supplied record. See [item stats](../specs/item-stats-supplied.md).
- Forever set bonuses: `A_Admin.SetItemSetBonuses(specID, itemID, spellIDs)` replaces the ordered list of positive spell IDs for that exact specialization and item pair. See [item set bonuses](../specs/item-set-bonuses-supplied.md).
- Forever Maw power links: `A_Admin.SetMawPowerLink(spellID, link)` replaces the supplied link for a spell ID. The catalog starts empty. See [Maw powers](../specs/spell-maw-powers.md).
- Forever maximum aura stacks: `A_Admin.SetSpellMaxCumulativeAuraApplications(spellID, maximum)` replaces the supplied stack maximum. See [spell maximum applications](../specs/spell-max-cumulative-aura-applications.md).
- Forever tiered entrance: `A_Admin.SetTieredEntranceType(type)` supplies the documented `TieredEntranceType` enum value (0–6); initial simulator value is Delve (1). See [tiered entrance](../specs/delves-entrance-inputs-12-0-7.md).
- Forever Perks categories: `A_Admin.SetPerksProgramCategories(json)` replaces the ordered category catalogue. See [Perks vendor categories](../specs/perks-vendor-categories.md).
- [Forever spell flyouts](../specs/forever-spell-flyouts.md) — SetSpellFlyouts
- [Beta script policy](beta-script-policy.md) — SetScriptsDisallowedForBeta
- [Combat](combat.md) — SetInCombat, SetCasting, StopCasting, SetGCD, SetSpellCooldown, SetSpellInRange, SetCombatLogEntries
- [Camera and tutorials](camera-tutorials.md) — SetCameraFOV, SetTutorialFlag, SetTutorialsEnabled, SetPlayerNPERestricted
- Retail: [SetManagedFrameVisibility](../specs/managed-frame-visibility.md) supplies a frame-type decision; [SetGameMessageInfo](../specs/vocal-ui-errors.md) supplies one game-error metadata row.
- [Gamepad input](gamepad.md) — SetUsingGamepad, GetGamePadCursorControlEnabled
- [Loot Journal](loot-journal.md) — SetLootJournalItemSets
- [Raid locks](raid-locks.md) — SetCompletedEncounters
- [Kiosk session](kiosk.md) — SetKioskSession
- [Talebound](talebound.md) (PTR) — SetGameModeExperience, SetActiveTale, AddTaleProgress, SetWoWHackStatPoints, SetWoWHackVisualKits, SetMeleeHitChanceTaken
- [Communities](communities.md) — SetAccountMutedClub, SetClubTypeAllowed, SetDiscordServers, SetDiscordUser
- [Date and time observations](../specs/date-and-time-observations.md) — SetDateAndTimeObservation (Retail and Forever)
- [Forever difficulty information](../specs/forever-difficulty-info.md) — SetDifficultyInfoObservations
- [Contribution Collector](contribution-collector.md) — SetContributionCollectors
- [Reputation](reputation.md) — SetReputationFactions
- [Perks activities](perks-activities.md) — SetPerksActivities
- [Garrison missions](garrison-missions.md) — SetGarrisonCombatAllyMission
- [Configuration warnings](configuration-warnings.md) — SetConfigurationWarnings, SetSystemRequirementsChecked
- Vignettes (Retail and WoW Forever): `A_Admin.SetVignettes(records)` supplies the session's modeled `C_VignetteInfo` records and fires `VIGNETTES_UPDATED`. Other profiles retain their existing legacy vignette surface. Each record requires `vignetteGUID`, `uiMapID`, `x`, and `y`; documented `VignetteInfo` fields can also be supplied, including `mapPin`. Optional host values are `facing`, `healthPercent`, `minGroupSize`, and `maxGroupSize`. Empty records are the default. Unknown-GUID return behavior is INFERRED (R88g6).
- [Server dialogs](server-dialogs.md) — OpenItemText, OfferGuildInvite, OpenPetition, RequestDuel, SetAreaSpiritHealer, SetSecureTransferTradeOfferWarning
- [Store Glue](store-glue.md) — SetStoreGluePurchaseState
- [Chat windows](chat-windows.md) — SetChatWindowState
- [Voice chat](voice-chat.md) — SetCanPlayerUseVoiceChat, SetVoiceChatConnected, SetRemoteTtsVoices
- [Health & Power](health-power.md) — SetPlayerHealth, SetPlayerPower, SetBaseMana, SetTargetHealth, SetReleaseTimeRemaining, SetNoReleaseAura, AddSelfResurrectOption, ClearSelfResurrectOptions, AddDeathRecap, ClearDeathRecaps, SetCorpseMapPosition, ClearCorpse
- [Targeting](targeting.md) — SetTarget, SetTargetInteractable, ClearTarget, SetFocus, ClearFocus
- [Challenge mode](challenge-mode.md) — SetChallengePowerLevelMods
- [Party](party.md) — SetPartySize, SetPartyInvite, SetPartyMember, SetPartyMemberHealth, KillPartyMember, ResPartyMember, SetRotDamage, SetLFGRoleCheck, ClearLFGRoleCheck, ShowLfgExpandSearchPrompt
- [Movement](movement.md) — SetMoving, SetMounted, SetFlying, SetFalling, SetSwimming
- [Navigation target](navigation.md) — SetNavigationTarget
- [Taxi map](taxi-map.md) — SetTaxiMapNodes, SetTaxiMapID, OpenTaxiMap
- [Talents](talents.md) — SetSpec, SetTalentRank, SetTalentSelection, ResetTalents
- [Professions](professions.md) — SetSpellFocusNearby, OpenTradeSkillFrom
- [Profession specializations](profession-specs.md) — SetProfessionSpecSkillLines, SetProfessionSpecTabInfo
- Wrath spellbook: `A_Admin.SetWrathSpellBookSlot(book, slot, spellID, name, rank, icon[, eligibleTradeSkillLine, shapeshiftForm])` supplies a slot record. The optional trade-skill line represents an eligible ability with no trade-skill link; the optional form represents its first aura-36 effect. `A_Admin.SetWrathSpellBookSelection(tradeSkillLine, shapeshiftForm)` supplies current state; nil clears each input. `pet` selects the pet book, case-insensitively; other book strings select the player book. Slots are 1–1024. These setters do not alter known-spell membership or emit events. Empty rank is a scenario default, not a native claim.
- [Buffs](buffs.md) — AddBuff, RemoveBuff, ClearBuffs
- [Loss of Control](../specs/active-loss-of-control.md) — AddLossOfControl, ClearLossOfControl
- [Zone](zone.md) — SetZone, SetPlayerMap, SetSubZone, SetInstanceInfo, SetInInstance, SetOnDigSite
- [Housing](housing.md) — SetPlayerOwnedHouses, SetHouseEditorStatus, SetHouseEditorModeAvailability, CompleteHouseEditorModeChange
- [Equipment locks](equipment.md) — SetEquipmentItemLock, ClearEquipmentItemLock
- [Transmog outfits](transmog-outfits.md) — SetUnlockedOutfitSlots
- [Economy](economy.md) — SetMoney, SetItemLevel, AddBagItem, RemoveBagItem, SetBagItemDurability, SetEquippedItemGUID
- [Bank state](bank.md) — SetBankViewableTypes, SetShouldUsePlayerBagsInBank, SetPurchasedBankTabData
- [Dye colors](dye-colors.md) — SetDyeColorsForItem
- [Engraving runes](engraving.md) — SetEngravingEnabled, SetEngravingRune, ClearEngravingRunes
- [Collections](collections.md) — AddTransmog, RemoveTransmog, SetTransmogAvailability, CollectMount, UncollectMount, CollectPet, UncollectPet, CollectToy, UncollectToy, CollectCampsite, UncollectCampsite, SetAchievementEarned, EarnAchievement
- [PvP](pvp.md) — SetPvPEnabled, SetHonorLevel, SetArenaCrowdControl
- [Guild](guild.md) — SetGuildInfo, ClearGuild, JoinGuild, LeaveGuild
- [Mail](mail.md) — AddMail, ClearInbox, SetInboxCount
- [Interactions](interactions.md) — OpenGuildRename, OpenMailbox, CloseMailbox, OpenWorldMapInteraction
- [Premade Groups](premade-groups.md) — AddPremadeListing, ClearPremadeListings, UpdatePremadeListing
- [Quests](quests.md) — simulator-only selected completed quest turn-in
- [Events](events.md) — FireEvent
- [Event scheduler](event-scheduler.md) — SetActiveEventContinentName
- [Scripted animations](scripted-animations.md) — SetScriptedAnimationEffects
- [Performance metrics](performance-metrics.md) — SetFramerate, SetAddOnUsage
- [Video capabilities](video-capabilities.md) — SetMultiSampleAntiAliasingSupported, SetAntiAliasingSupported
- [Merchant items](merchant-items.md) — SetMerchantItems
- [Macros](macros.md) — SetMacroRows, SetMacroIconCatalog
- [Examples](examples.md) — Usage examples (raid healing, combat testing, transmog)
