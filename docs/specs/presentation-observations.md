# Presentation observations

VERIFIED (pinned Retail and Forever generated declarations): `SplashScreenDocumentation.lua:11,15,24,34,39`, `PartyPoseUIDocumentation.lua:11,21,37,53`, and `GameRulesDocumentation.lua:168` (Retail), `:186` (Forever). These surfaces are published for Retail and Forever.

## Splash

- INFERRED simulator input: `A_Admin.SetSplashScreenObservation(json)` replaces the current splash, including its independent `canView` flag and optional `info` record, and resets the presentation activity counts.
- VERIFIED signature: `SplashScreenInfo` includes `textureKit`, `minDisplayCharLevel`, `minQuestDisplayLevel`, `soundKitID`, optional `allianceQuestID` and `hordeQuestID`, `header`, `topLeftFeatureTitle`, `topLeftFeatureDesc`, `bottomLeftFeatureTitle`, `bottomLeftFeatureDesc`, `rightFeatureTitle`, `rightFeatureDesc`, `shouldShowQuest`, `screenType`, and `gameMenuRequest`.
- INFERRED: `RequestLatestSplashScreen(fromGameMenu)` sends the original synchronous `OPEN_SPLASH_SCREEN` event with the supplied record when available and nil otherwise. The request flag replaces the supplied record's `gameMenuRequest` for the event only.
- INFERRED: `AcknowledgeSplash`, `SendSplashScreenCloseTelem`, and `SendSplashScreenActionLaunchedTelem` record their independent lifecycle occurrences. `A_Admin.GetSplashScreenActivity()` exposes `acknowledged`, `closed`, and `actionLaunched` counts. No telemetry leaves the simulator.
- INFERRED prerequisite: Retail `ShowQuestOffer(questID)` projects an explicitly supplied quest-log row into the existing pending quest offer and selected quest, then emits `QUEST_DETAIL`. Absent supplied rows do not create a quest. VERIFIED consumer calls: `SplashFrame.lua:84` and `Blizzard_AutoQuestPopUpTracker.lua:67`; no generated declaration was found in the Retail cache.
- UNKNOWN: Native eligibility thresholds, acknowledgment persistence and telemetry conditions; the simulator does not infer them from the display metadata.

## Party pose

- INFERRED simulator input: `A_Admin.SetPartyPoseCatalog(json)` supplies an array of `{info, hasExtraAction}` records. IDs and map IDs must be unique; absent observations produce no pose and no available action.
- VERIFIED signature: `PartyPoseInfo` contains `partyPoseID`, `mapID`, optional `widgetSetID`, victory and defeat model scene and sound kit IDs, optional `uiTextureKit`, `titleText`, `extraButtonText`, and `flags`. Lookup by either key returns the matching independent record.
- INFERRED: `ExtraAction(partyPoseID)` records a request only when that pose has an available action. `A_Admin.GetPartyPoseExtraActionRequests()` lists IDs in request order. Replacing the catalog resets this list. No server action or 3D rendering is simulated.
- UNKNOWN: Native catalog sources, duplicate map handling, and extra-action effects.

## Characterless login

- INFERRED: `A_Admin.SetCharacterlessLoginActive(bool)` supplies the separate login capability used by `C_GameRules.IsCharacterlessLoginActive()`; the empty scenario is false. It does not change the active game mode.
- UNKNOWN: Native characterless login capability source and transitions.

## Recent ally pin

- VERIFIED declaration: `RecentAlliesDocumentation.lua:173` (Retail), `:188` (Forever).
- INFERRED: `A_Admin.SetRecentAllyPinExpiration(guid, expiration)` supplies the server-style expiration used by a subsequent `SetRecentAllyPinned(guid, true)` request. An enabled, known ally updates its existing `pinExpirationDate` field. Unpin clears that field; a pin request without a supplied expiration cannot fabricate one. Changed rows emit `RECENT_ALLY_DATA_UPDATED(guid)`.
- UNKNOWN: Native expiration duration and policy when the server refuses or delays a pin.
