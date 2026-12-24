# Wowless pass W9–W10 modeled namespaces

Clean-room evidence: `cleanroom-answer-3.md` (Retail 70688, Forever 70707).
Only functions with a real backing model or an evidenced offline shape are
published. Everything else stays a documented gap with its `not-yet`
baseline entry intact. PTR and legacy profiles are unchanged.

## What it must do

- [x] `C_EndOfMatchUI.GetEndOfMatchDetails()` (Retail + Forever): no
  arguments, always 1 table — an empty MatchDetail table when unavailable
  (VERIFIED). The simulator has no end-of-match producer.
- [x] Forever `C_TalkingHead` / `C_Trophy` are empty tables (VERIFIED
  event-only publication). Retail keeps its modeled members; nothing is
  removed on Retail.
- [x] Forever `C_WowSurvey.OpenSurvey` / `TriggerSurveyServe` and
  `C_ExpansionTrial.OnTrialLevelUpDialogClicked` /
  `OnTrialLevelUpDialogShown`: reuse the existing Retail receipt models,
  returning 0 values on the unrestricted arm (VERIFIED returns 0 values
  when restricted; success effects UNKNOWN).
- [x] `C_WowTokenUI.StartTokenSell(guid)`: published on Retail and PTR only
  (VERIFIED registration + GUID-tag gate + packet effect). Success effect
  and returns UNKNOWN. VERIFIED (W19): the gate checks GUID kind 0x15. INFERRED: accept the item GUID format supplied by `WoWTokenSellFrameMixin:GetSellToken` via `C_Item.GetItemGUID`, record the request and return no values. Reject other kinds without submission. No pending server errors or auction completion are modeled.
- [x] `C_DuelInfo` stays absent on both builds (VERIFIED absent).

## How it works

- `src/c_api/c_end_of_match_ui.rs` — EndOfMatch query.
- `src/c_api/c_wow_survey.rs`, `src/c_api/c_expansion_trial.rs` — existing
  receipt models, now also registered on Forever.
- `src/c_api/c_wow_token_ui.rs` — `StartTokenSell` on Retail and PTR; PTR and
  Forever publish `ShouldDisplayInAuctionHouse`.
- `src/c_api/registration.rs`, `src/c_api/mod.rs` — profile gates
  (Retail/Forever only).

## Tests asserting this spec

- `tests/wowless_namespaces.rs` — event table publication, unavailable match details, token request kind and survey/trial calls.

## Known gaps (unmodeled, baseline entries kept)

- [ ] `C_LevelSquish.ConvertPlayerLevel` / `ConvertFollowerLevel`: clamps
  VERIFIED (0 outside 0..121; follower clamp at 121) but the conversion
  table is UNKNOWN.
- [ ] `C_InterfaceFileManifest.GetInterfaceArtFiles`: 1 table VERIFIED;
  unavailable value UNKNOWN.
- [ ] `C_QuestItemUse.CanUseQuestItemOnObject`: 1 bool VERIFIED;
  unavailable value UNKNOWN.
- [ ] `C_SystemVisibilityManager.IsSystemVisible`: 1 bool (bit test)
  VERIFIED; visibility bits UNKNOWN — no default chosen.
- [ ] `C_UserFeedback.SubmitBug` / `SubmitSuggestion`: 1 bool and restricted
  error VERIFIED; success value and restriction-gate input UNKNOWN — no
  default chosen.
- [ ] W10 restricted branches (survey/trial/feedback) and `StartTokenSell`
  success effect/returns: gate inputs UNKNOWN in the simulator; left
  explicitly unmodeled. General taint is not the restricted gate.
