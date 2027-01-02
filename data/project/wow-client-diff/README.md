# WoW Client Diff — Task Reference

Discovery data collected 2026-02-23 by running `WowDiscovery` and `WowBehaviorTest` addons against
live WoW client, then diffing against what the simulator exposes.

> **Stale (2026-11-26):** the `diff_*` files last changed in
> 2026-04/05 (hand edits after the 2026-02-23 capture). No tool regenerates them; a refresh needs a
> new live-client `WowDiscovery` capture. Do not use `diff_c_functions_*`, `diff_c_namespaces_*` or `diff_global_functions_*` to
> find API gaps. The current per-profile list of documented functions that the simulator does not
> register is `tests/data/api_surface/<profile>-missing.txt`, which
> `tests/api_surface_audit.rs` keeps current ([contract](../../../docs/specs/api-surface-audit.md)).

Source files in this directory:
- `WowDiscovery.lua` — addon that dumps live client API surface
- `WowBehaviorTest.lua` — addon that records actual values for edge-case behaviors
- `diff_summary.txt` — counts at a glance
- `diff_c_functions_missing.txt` / `diff_c_functions_extra.txt` — C_* function gaps
- `diff_c_namespaces_missing.txt` / `diff_c_namespaces_extra.txt` — C_* namespace gaps
- `diff_enums_missing.txt` / `diff_enums_missing_values.txt` / `diff_enums_extra.txt` — enum gaps
- `diff_constants_missing.txt` / `diff_constants_wrong.txt` / `diff_constants_extra.txt` — constant gaps
- `diff_global_functions_missing.txt` / `diff_global_functions_extra.txt` — global function gaps
- `generated_data_refresh_manifest.json` — tracked source/hash/size manifest for the two large generated Lua files; bulk refreshes must update it in the same commit

Summary of gaps:

| Category | Missing | Extra |
|---|---|---|
| C_* functions | 208 | 152 |
| Global functions | 107 | 16 |
| Enums | 1430 | 2 |
| Constants | 1364 (72 wrong value) | 12 |
| C_* namespaces | 6 | 11 |

## Weekly Reconciliation Cycle

Run a full `diff_*.txt` reconciliation pass once per week, and also before any broad API-surface
implementation sprint that touches more than one of these categories:

- frame methods
- C_* APIs / namespaces
- global functions
- constants
- enums

### Pass Gate

Do not start or close a reconciliation pass unless every still-open gap category has an explicit
owner recorded for that pass. "No owner yet" is itself a blocker, not a pass result.

Each pass must leave behind:

- the pass date
- the exact `diff_*.txt` files reviewed
- the owner list for every open gap class
- any tasks opened or updated from the diff review
- the unresolved gaps carried forward to the next pass, with owners

### Owner List

Use the code-area owner list below when assigning responsibility for a pass:

| Gap Class | Owner Surface |
|---|---|
| Methods | `src/lua_api/frame/methods/`, `src/lua_api/frame/method_registry/`, `src/lua_api/frame/metatable.rs` |
| C_* APIs / namespaces | `src/lua_api/globals/c_*.rs`, `src/lua_api/globals/c_stubs_api*.rs`, `src/lua_api/globals/generated_stubs.rs` |
| Globals | `src/lua_api/globals/*.rs`, `src/lua_api/globals_legacy.rs`, `src/lua_api/globals/strings/` |
| Constants | `src/lua_api/globals/constants_api.rs`, `src/lua_api/globals/c_stubs_api_extra.rs`, `src/lua_api/globals/enum_data/missing_constants.lua` |
| Enums | `src/lua_api/globals/enum_api.rs`, `src/lua_api/globals/enum_data/`, `src/lua_api/globals/enum_data/missing_enums.lua` |

### Generated Data Refresh Gate

The two large generated Lua data files:

- `src/lua_api/globals/enum_data/missing_enums.lua`
- `src/lua_api/globals/enum_data/missing_constants.lua`

must stay pinned in [`generated_data_refresh_manifest.json`](generated_data_refresh_manifest.json).
Any bulk refresh must update that manifest in the same commit, which makes the source, hash, byte
count, and line count visible in review instead of burying a huge generated diff by itself.
The binary spell tables `crates/sim-data-profile/data/blizzard/spells_<client>.bin` are not in it: they have no
text diff, and each has its own `spells_<client>.provenance.json` with source, hash and row count, which
`tools/test_gen_spell_table.py` checks.

---

## Section 1: Behavior Divergences

One test failed out of 161. All passing tests record the confirmed live client values below —
useful as regression anchors.

**The one failure:**

- `animation.SetToFinalAlpha` — `GetToFinalAlpha` method is nil on the sim's Alpha animation.
  Live client has it. Implement `SetToFinalAlpha` / `GetToFinalAlpha` on Alpha animation objects.

**Notable confirmed behaviors (already correct in sim, keep as-is):**

- `SetPoint('CENTER')` with no relativeTo: returns `relativeTo_name = "nil"` and `is_parent = false`
  (nil, not the parent — this is intentional in live WoW)
- `SetAllPoints` creates exactly 2 anchors: TOPLEFT and BOTTOMRIGHT (in that canonical order)
- `GetPoint(0)` returns 0 values; `GetPoint(1)` returns 5 values (1-based indexing confirmed)
- Anchor canonical order for all 9 points: TOPLEFT, TOP, TOPRIGHT, LEFT, CENTER, RIGHT, BOTTOMLEFT, BOTTOM, BOTTOMRIGHT
- `RegisterEvent` returns `true` (boolean), 1 return value
- `RegisterEvent` is idempotent — registering twice then unregistering once fully unregisters
- `SetScale(0)` and `SetScale(-1)` both produce error: `"Frame:SetScale(): Scale must be > 0"`
- Effective alpha chain: 0.5 * 0.8 * 0.5 = 0.2 (confirmed multiplicative)
- Effective scale chain: 2.0 * 3.0 = 6.0 (confirmed multiplicative)
- `Raise()` does NOT change frame level (before=1, after=1)
- `Lower()` DOES change frame level — sets to parent's level - 1 (e.g. parent=6, child goes from 7 to 5)
- `SetIgnoreParentAlpha`: effective alpha before=0.5019, after=1 (confirmed working)
- `SetIgnoreParentScale`: effective scale before=2, after=1 (confirmed working)
- `GetScript` after `HookScript`: returns a wrapper function, not the original (same_as_original=false)
- `SetScript` after `HookScript`: the hook does NOT survive — only the new SetScript handler runs
- `HookScript` with no existing handler: creates a handler, does not error (ok=true, called=true)
- Scroll: negative scroll NOT clamped — `SetVerticalScroll(-50)` returns -50.0 (not 0)
- Scroll: out-of-range scroll NOT clamped — `SetHorizontalScroll(999)` returns 999.0
- Tooltip: `NumLines` returns 0 even after `AddLine` calls (counter not updated in our sim — investigate)
- Tooltip: `AddDoubleLine` counts as 0 lines in NumLines (same issue)
- Tooltip: `GetLine` returns text via named FontString regions, not positional returns
- `RegisterAllEvents`: does NOT make `IsEventRegistered("PLAYER_LOGIN")` return true
- `Mixin(t, nil)` errors: `"Usage: local outObject = Mixin(object, ...)\nLua Taint: ..."`
- `EditBox` auto focus default is `true` (not false)
- `frame.alpha_effective` with SetAlpha(0.5): `own=0.5019..` (float precision — `0.5` stored as nearest float)
- `frame.scale_effective`: parent=2.0, child=0.5 → effective=1.0 (2*0.5=1, not 0.5)
- `Mixin` overwrites frame methods — `GetName` on a frame with a mixin that has `GetName` returns the mixin value

**Behavior to fix — `tooltip.NumLines` / `tooltip.AddLine` / `tooltip.AddDoubleLine`:**

Live client: `NumLines` returns 0 before `SetOwner`. After `ClearLines`, returns 0. After `AddLine`x2,
test result shows `count=0` — this is the test checking NumLines with no owner set. The
`multiple_SetOwner` test confirms that second `SetOwner` clears lines (count=0). The issue is the
sim's `NumLines` may not be tracking correctly.

---

## Frame Methods

`crates/sim-data-profile/data/project/missing_methods/<client>.txt` lists the native methods that a widget type of the simulator does not have.
The native lists come from the wowless data, not from the 2026-02-23 capture. See the
[method surface contract](../../../docs/specs/method-surface-baselines.md).

---

## Section 4: Missing C_* Functions

Source: `diff_c_functions_missing.txt` (208 entries). Filtered for real engine functions (not addon pollution).

**High-priority namespaces with many missing functions:**

**C_TooltipInfo** (76 functions missing — entire namespace absent):
`GetAction`, `GetInventoryItem`, `GetSpellBookItem`, `GetUnitAura`, `GetUnitBuff`, `GetUnitDebuff`,
`GetMerchantItem`, `GetQuestItem`, `GetLootItem`, `GetBagItemChild`, `GetCurrencyToken`, etc.
The entire `C_TooltipInfo` namespace needs to be added as stubs.

**C_PingSecure** (14 functions — secure ping system):
`CreateFrame`, `SendPing`, `GetTargetWorldPing`, `SetPingPinFrameAddedCallback`, etc.

**C_WoWLabsMatchmaking** (16 functions) and **C_WowLabsDataManager** (6 functions):
WoW Labs / plunderstorm matchmaking system.

**C_UnitAurasPrivate** (12 functions):
`GetAllPrivateAuras`, `GetAuraDataBySlot`, `AnchorPrivateAura`, `SetPrivateAuraAnchorAddedCallback`, etc.

**C_PetBattles** (46 functions — entire namespace largely absent):
`GetAbilityInfo`, `GetHealth`, `GetLevel`, `GetName`, `GetNumPets`, `ChangePet`, etc.

**C_EncounterEvents** / **C_EncounterTimeline** / **C_EncounterWarnings** (12 functions):
Encounter event/warning system.

**C_CombatLog** (10 functions):
`AddEventFilter`, `AdvanceEntry`, `GetCurrentEntryInfo`, `GetEntryCount`, etc.

**C_CombatLogSecure** (10 functions):
Secure combat log access.

**C_MacOptions** (9 functions):
Mac-specific options. Can be stubbed as returning false/nil.

**Smaller gaps (1-3 functions each):**
- `C_ActionBar.GetActionCount`, `C_ActionBar.GetCurrentActionBarByClass`
- `C_Calendar.CloseCalendar`, `C_Calendar.GetDate`, `C_Calendar.GetMaxDate`
- `C_ChallengeMode.GetCompletionInfo`
- `C_Console.GetAllCommands`, `C_Console.GetColorFromType`
- `C_EditMode.ConvertLayoutInfoToHyperlink`
- `C_EncounterJournal.GetEncounterInfo`, `C_EncounterJournal.GetInstanceInfo`
- `C_Guild.GetGuildInfo`, `C_Guild.GetMemberInfo`, `C_Guild.GetNumMembers`, `C_Guild.IsInGuild`
- `C_LFGList.IsSquelched`
- `C_Macro.GetMacroInfo`, `C_Macro.GetNumMacros`
- `C_Mail.GetNumItems`, `C_Mail.HasNewMail`
- `C_Minimap.SetPlayerTexture`, `C_Minimap.SetTrackingFilterByFilterIndex`
- `C_MountJournal.Summon`
- `C_MythicPlus.GetOverallDungeonScore`, `C_MythicPlus.GetSeasonInfo`
- `C_NamePlate.GetNamePlateEnemySize` / `GetNamePlateFriendlySize` / `GetNamePlateSelfSize` / `GetTargetClampingInsets` / `SetNamePlate*`
- `C_Navigation.GetDestination`, `C_Navigation.IsAutoFollowEnabled`, `C_Navigation.SetAutoFollowEnabled`
- `C_PlayerChoice.GetNumPlayerChoices`, `C_PlayerChoice.GetPlayerChoiceInfo`, `C_PlayerChoice.GetPlayerChoiceOptionInfo`
- `C_PlayerInfo.GetContentDifficultyQualityForPlayer`, `C_PlayerInfo.IsExpansionLandingPageUnlockedForPlayer`
- `C_Reputation.GetFactionInfo`
- `C_Sound.PlaySoundFile`
- `C_Transmog.GetAppliedSourceID`, `C_Transmog.GetSlotInfo`
- `C_TransmogCollection.GetNumMaxOutfits`, `C_TransmogCollection.GetOutfits`, etc.
- `C_Who.GetWhoInfo`, `C_Who.SendWho`, `C_Who.SetWhoToUi`

**Missing C_* namespaces**: `0`

`diff_c_namespaces_missing.txt` is now intentionally empty. The namespace-level gaps from the
earlier snapshot were reconciled; remaining C_* work is function-level, not table-level.

---

## Section 5: Missing Enums

**Count**: 0

**Extra enums**: `0`

`diff_enums_missing.txt` and `diff_enums_missing_values.txt` are intentionally empty now. The
bulk enum import already landed through `src/lua_api/globals/enum_data/missing_enums.lua`, and the
only live runtime gap this reconciliation found was `ClientDebugAISpellReadyStatus` plus its `Meta`
table. Those are now present at runtime too.

`diff_enums_extra.txt` is intentionally empty now too. The only two lingering extras from the older
snapshot, `ExpansionLandingPageType` and `TransmogOutfitFlags`, were simulator-only inventions with
no Blizzard UI references in this tree, so they were removed from the runtime surface rather than
kept as compatibility aliases.

---

## Section 6: Missing Constants

**Count**: 164 missing constants, 0 with wrong values.

**Wrong values**: `0`

`diff_constants_wrong.txt` is intentionally empty now. The earlier 72-entry list had gone stale after
the constant data refreshes landed: `LE_AUTOCOMPLETE_PRIORITY_*`, `LE_LFG_CATEGORY_*`,
`LE_GAME_ERR_*`, `ITEM_MOD_*`, `ITEM_BNETACCOUNTBOUND`, `ITEM_COOLDOWN_TIME`, `ITEM_REQ_*`,
`RAID_BOSSES`, and `SPELL_FAILED_NOT_READY` were already corrected in the shared string/constant data.

The one live runtime bug this audit did find was deprecated alias exposure: the simulator had the
correct backing values for `ChatFrameConstants` and `Enum.WorldElapsedTimerTypes`, but it was not
exporting the legacy globals `MAX_CHARACTER_NAME_BYTES`, `MAX_COMMUNITY_NAME_LENGTH`,
`MAX_COMMUNITY_NAME_LENGTH_NO_CHANNEL`, `LE_WORLD_ELAPSED_TIMER_TYPE_CHALLENGE_MODE`, and
`LE_WORLD_ELAPSED_TIMER_TYPE_PROVING_GROUND`. That alias gap is now fixed, and the diff file is kept
empty by regression tests.

**Missing constants**: 164 total. The `diff_constants_missing.txt` file has them with their WoW values.
The large `LE_GAME_*`, `LE_AUTOCOMPLETE_*`, and `LE_LFG_*` families are no longer tracked there because
[`constants_api.rs`](../../../src/lua_api/globals/constants_api.rs) already loads
[`missing_constants.lua`](../../../crates/sim-system/src/lua_api/globals/enum_data/missing_constants.lua) at startup, and
runtime coverage now proves those values resolve with the expected numbers. The remaining entries are
the still-unreconciled constants such as item quality color codes, `LE_CHARACTER_UNDELETE_RESULT_*`,
`LE_CHARACTER_UPGRADE_RESULT_*`, and other smaller families.

**Task**: Keep `diff_constants_wrong.txt` at zero and then reconcile the remaining 164 missing constants.

---

## Section 7: Missing Global Functions

**Count**: 107

`diff_global_functions_missing.txt` is now intentionally filtered. It tracks only Blizzard-owned
startup/API globals that still belong in `src/lua_api/globals` or `src/lua_api/globals_legacy.rs`,
and it explicitly drops addon pollution from third-party prefixes like `Angleur_`, `Details`,
`Auctionator`, `AllTheThings`, `DejunkBindings_`, `Plumber_`, `KrowiEVU_`, and similar leak paths.

The remaining missing surface is dominated by the chat stack:

- `ChatEdit_*`
- `ChatFrame_*`
- `Chat_*`

plus the small standalone helper set Blizzard still calls globally:

- `GetCVarTableValue`
- `SetCVarTableValue`
- `GetChatTimestampFormat`
- `GetMobileEmbeddedTexture`
- `ResolvePrefixedChannelName`
- `SubstituteChatMessageBeforeSend`

**Task**: implement the remaining filtered globals without re-expanding this file back into a raw
addon-polluted discovery dump.

This section does **not** own broader Blizzard panel/data blockers that happen to surface during
startup. Those belong in the behavioral backlog, not the global diff pass. Examples already moved
out of this bucket are the old section-29 items for:

- `C_FriendList`
- `C_Macro`
- `C_VideoOptions`
- `C_CombatLog`
- `C_ZoneAbility`
- `C_LossOfControl`

Keep `diff_global_functions_missing.txt` focused on actual missing global symbols. Do not re-expand
it to track panel breakage that is really caused by C_* namespace/data gaps.

---

## Section 8: Extra Stubs to Remove or Investigate

**Extra C_* namespaces**: `0`

`diff_c_namespaces_extra.txt` is now intentionally empty. The previous 11-entry list was a stale
discovery artifact: the simulator namespaces are used by Blizzard UI locally, and several also exist
in Blizzard APIDocumentation. Any remaining drift is tracked in `diff_c_functions_extra.txt`, not as
invented top-level namespace tables.

**Extra enums**: `0`

**Extra global functions** (16 in `diff_global_functions_extra.txt`):
This file is now curated to intentional compatibility aliases only. It no longer tracks addon leak
noise, Blizzard XML/script handler globals, simulator-only helpers like `FireEvent` / `SetScreenSize`
or the internal `__*` globals, and it no longer treats stale raw-diff names as worth owning.

The remaining compatibility aliases are grouped by owner surface:

- Combat log legacy wrappers in [`src/lua_api/globals/c_stubs_api_combat.rs`](../../../src/lua_api/globals/c_stubs_api_combat.rs):
  `CombatLogAddFilter`, `CombatLogAdvanceEntry`, `CombatLogGetCurrentEntry`,
  `CombatLogGetCurrentEventInfo`, `CombatLogGetNumEntries`, `CombatLogSetCurrentEntry`
- Legacy container globals in [`src/lua_api/globals/c_container_api.rs`](../../../src/lua_api/globals/c_container_api.rs):
  `GetContainerItemID`, `GetContainerItemLink`, `GetContainerNumSlots`
- Legacy item globals in [`src/lua_api/globals/c_item_api_globals.rs`](../../../src/lua_api/globals/c_item_api_globals.rs):
  `GetItemID`, `GetTradeSkillTexture`, `IsArtifactRelicItem`
- Old-style aura globals in [`src/lua_api/globals/aura_api.rs`](../../../src/lua_api/globals/aura_api.rs):
  `GetPlayerAuraBySpellID`, `UnitAura`, `UnitBuff`, `UnitDebuff`

Anything outside those four groups should not be in `diff_global_functions_extra.txt`.

**Extra C_* functions** (119 in `diff_c_functions_extra.txt`):
This file is now curated, not a raw discovery dump. It intentionally keeps only compatibility and
legacy surfaces that the simulator still exposes on purpose:
- renamed or moved API shims such as older `C_AchievementInfo`, `C_ActionBar`, `C_Calendar`, `C_Guild`,
  `C_Macro`, `C_Mail`, `C_PlayerChoice`, `C_PlayerInfo`, `C_Tutorial`, and `C_Who` wrappers
- intentionally kept legacy/private hooks such as `C_PingSecure`, `C_UnitAurasPrivate`, `C_NamePlate`,
  `C_CombatLog`, `C_CombatLogSecure`, and `C_MacOptions`
- simulator-side Blizzard UI compatibility shims such as `C_Login`, `C_Minimap`, `C_Sound`,
  `C_Transmog*`, and `C_ScenarioInfo`

Stale false positives that are already documented in Blizzard APIDocumentation or directly referenced
by Blizzard UI were removed from the file during this audit. Examples removed from the raw dump:
`C_CinematicList.GetUICinematicList`, `C_EditMode.ConvertLayoutInfoToHyperlink`,
`C_ContributionCollector.GetContributionCollector`, `C_MountJournal.Summon`,
`C_TradeSkillUI.GetTradeSkillLine`, `C_MythicPlus.GetOverallDungeonScore`,
`C_Reputation.GetFactionInfo`, `C_Scenario.GetCriteriaInfo`, and `C_VoiceChat.IsSpeakingText`.
