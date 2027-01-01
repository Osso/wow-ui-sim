# Wowless pass W9–W10 modeled namespaces

Clean-room evidence: `cleanroom-answer-3.md` (Retail 70688, Forever 70707).
Only functions with a real backing model or an evidenced offline shape are
published. Everything else stays a documented gap with its `not-yet`
baseline entry intact. PTR and legacy profiles are unchanged.

## What it must do

- [x] `C_EndOfMatchUI.GetEndOfMatchDetails()` (Retail + Forever): no
  arguments, always 1 table — an empty MatchDetail table when unavailable
  (VERIFIED). The simulator has no end-of-match producer.
- [x] `C_TalkingHead` and `C_Trophy` have the same modeled members on Retail,
  PTR and Forever. The capture of the running Forever client has them, and its
  own `TalkingHeadUI.lua:49,143,275` and `SplashFrame.lua:16,24` call them.
  Clean-room answer 3 called both tables empty on Retail and Forever; that
  agrees with neither client's Lua.
- [x] Forever `C_WowSurvey.OpenSurvey` / `TriggerSurveyServe` and
  `C_ExpansionTrial.OnTrialLevelUpDialogClicked` /
  `OnTrialLevelUpDialogShown`: reuse the existing Retail receipt models,
  returning 0 values on the unrestricted arm (VERIFIED returns 0 values
  when restricted; success effects UNKNOWN).
- [x] `C_WowTokenUI.StartTokenSell(guid)`: published on every client except Wrath
  (VERIFIED registration + GUID-tag gate + packet effect). Success effect
  and returns UNKNOWN. VERIFIED (W19): the gate checks GUID kind 0x15. INFERRED: accept the item GUID format supplied by `WoWTokenSellFrameMixin:GetSellToken` via `C_Item.GetItemGUID`, record the request and return no values. Reject other kinds without submission. No pending server errors or auction completion are modeled.
- [x] `C_DuelInfo` stays absent on both builds (VERIFIED absent).

## How it works

- `crates/sim-system/src/c_api/c_end_of_match_ui.rs` — EndOfMatch query.
- `crates/sim-system/src/c_api/c_wow_survey.rs`, `crates/sim-system/src/c_api/c_expansion_trial.rs` — existing
  receipt models, now also registered on Forever.
- `src/c_api/c_wow_token_ui.rs` — `StartTokenSell` on all clients except Wrath; PTR and
  Forever publish `ShouldDisplayInAuctionHouse`.
- `src/c_api/registration.rs`, `src/c_api/mod.rs` — profile gates
  (Retail/Forever only).

## Level squish, quest item use, system visibility, art files and feedback

Retail, PTR and Forever (clean-room answer 516; VERIFIED on Retail unless marked).

- [ ] `C_LevelSquish.ConvertPlayerLevel(level)` reads a constant table of 121 levels and clamps the level to 0..120.
- [ ] `ConvertFollowerLevel(level, maxFollowerLevel)`, with `m` the maximum clamped to 1..120, gives `table[m] + max(level, m - 10) - m`. A level above `m` is not capped.
- [ ] `C_SystemVisibilityManager.IsSystemVisible(system)` is true while the bit of the system is clear, as at the start. Each write of the bit sends `SYSTEM_VISIBILITY_CHANGED`. Only `A_Admin.SetSystemVisible` writes it. INFERRED: another system value is an argument error.
- [ ] `C_QuestItemUse.CanUseQuestItemOnObject(item, unit [, checkRange])` is an argument error for an empty slot (text INFERRED). A valid item gives false: the simulator tracks no quest item uses.
- [ ] `C_InterfaceFileManifest.GetInterfaceArtFiles()` gives no value (INFERRED for an ordinary session).
- [ ] `C_UserFeedback.SubmitBug` and `SubmitSuggestion` give false and send no message. INFERRED: no server is a disabled feature. The restricted-caller report is not modeled.

Code: `src/c_api/{c_level_squish,c_system_visibility_manager,c_unavailable_services}.rs`.

## Tests asserting this spec

- `tests/wowless_namespaces.rs` — event table publication, unavailable match details, token request kind and survey/trial calls.

## Known gaps (unmodeled, baseline entries kept)

- [ ] W10 restricted branches (survey/trial/feedback) and `StartTokenSell`
  success effect/returns: gate inputs UNKNOWN in the simulator; left
  explicitly unmodeled. General taint is not the restricted gate.
