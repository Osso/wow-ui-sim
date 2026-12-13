# Retail visible UI audit 86: Professions survey serve, expansion-trial dialog, Wardrobe usable refresh

Simulator contracts INFERRED from original Retail consumers; native details
UNKNOWN where noted. The decompilation session
(`623b7b8c-22b8-437c-8327-b9ed1c76b728`) answered the follow-up questions
(clean-room retail-ui87, retained evidence only): registration and integer
publish are VERIFIED there, synchronous `SURVEY_DELIVERED` dispatch is
explicitly **not** supported by retained native text, and an unknown
transmog source returning nil contradicts the retained shape. Labels below
follow that answer.

## What it must do

- [x] INFERRED: `C_WowSurvey.TriggerSurveyServe(moment)` records the moment
  in sim state and returns nothing; it never fires `SURVEY_DELIVERED`
  synchronously (no client dispatch in retained native text — only a
  conditional packet submit). `C_WowSurvey.OpenSurvey()` records the open
  and, when the host has pended a survey (`A_Admin.SetSurveyPending`),
  consumes it and fires the documented `SURVEY_DELIVERED` event exactly
  once. Consumers: `Blizzard_Professions/Blizzard_ProfessionsFrame.lua:489`
  (close path via `ShowProfessionsFrame()` + `HideUIPanel`), and the
  `WOW_SURVEY` popup first button (`Blizzard_WowSurveyUI.lua:12`). Native
  delivery timing, throttle limits, and nil-argument behavior UNKNOWN
  (the strict required-integer read here errors on nil — a labeled guess).
- [x] INFERRED: `C_ExpansionTrial.OnTrialLevelUpDialogClicked()` and
  `OnTrialLevelUpDialogShown()` exist, return nothing, and are recorded in
  sim state. Consumers:
  `Blizzard_ExpansionTrial/Mainline/Blizzard_ExpansionTrial.lua:115`
  (original dialog button `OnClick` script, reached via `ExpansionTrial_LoadUI`
  + the dialog's own `ShowDialogType`), `:158/:167/:175` (level/campaign/
  entering-world callbacks). VERIFIED forwarding to distinct external
  actions; what those actions record natively is UNKNOWN.
- [x] INFERRED: `C_TransmogCollection.UpdateUsableAppearances()` exists and
  recomputes each known source's usable flag from the appearance model
  (`PlayerKnowsSource` follows it; sources read unknown before the refresh).
  Consumer: `Blizzard_Collections/Mainline/Blizzard_Wardrobe.lua:351`
  (timer-deferred from `WardrobeCollectionFrameMixin:UpdateUsableAppearances`).
  VERIFIED: retained text proves only that a native update helper runs; the
  refresh predicate is UNKNOWN.
- [x] INFERRED: `C_TransmogCollection.GetAppearanceCameraIDBySource(sourceID, variation?)`
  publishes an integer (never nil — VERIFIED no nil path in retained text).
  Unknown source yields zero (INFERRED, mirroring the plain variant's
  missing-group zero). Equality with
  `GetAppearanceCameraID(visualID of the source)` is UNKNOWN (different
  entry paths VERIFIED) and is not asserted. Consumers:
  `Blizzard_Transmog/Blizzard_TransmogTemplates.lua:1129`,
  `Blizzard_Collections/Mainline/Blizzard_Wardrobe.lua:1060`.

All four surfaces are Retail-gated (`#[cfg(feature = "client-retail")]`),
matching their secure-publication rows (context Game on the Retail 12.1.5
manifest: flag 3, context 0). Forever/PTR/Mists/Wrath/Era/Anniversary keep
their existing surface unchanged (0 warnings on `cargo check --lib --tests`
for all seven profiles).

## Tests asserting this spec

- `tests/retail_ui86_panels.rs` — original-consumer selectors:
  - `retail_ui86_panels::retail86_professions_frame_closes_without_survey_namespace_error`
    (prefork full-UI env; real `ShowProfessionsFrame()`/`HideUIPanel` round-trip,
    error-handler delta must be empty, no delivery without a pending survey).
  - `retail_ui86_panels::retail86_wow_survey_records_serve_moment_and_serves_only_when_pended`
    (moment recorded; serve never fires synchronously; open consumes a
    host-pended survey exactly once; missing moment errors).
  - `retail_ui86_panels::retail86_expansion_trial_dialog_button_completes_through_original_click`
    (original button `OnClick` script records the click; shown notice recorded).
  - `retail_ui86_panels::retail86_expansion_trial_level_up_event_reports_dialog_shown`
    (trial account at the level limit; `PLAYER_LEVEL_CHANGED` reports shown once).
  - `retail_ui86_panels::retail86_wardrobe_level_up_refresh_and_source_camera_query`
    (camera query integer for seeded/unknown sources; known-source flag flips
    only after the frame's own `UpdateUsableAppearances` entry runs).

RED bound to base `bc52de85c7`: all five selectors failed on the clean base
binary (`retail86-red2`) before the fix. Each test alone rejects a
constant/no-op producer (recorded moments/counts/flags must move).

## Known gaps

UNKNOWN: native survey throttle limits/intervals and whether/when the real
client fires `SURVEY_DELIVERED` (server reply vs client code outside the
retained window); `TriggerSurveyServe` nil behavior; `OpenSurvey` normal-path
return (restricted arm returns zero results VERIFIED); external
trial-dialog action signatures/effects; usable-refresh predicate details;
camera-ID values for known sources (the seeded appearance row is the only
camera source this model has; `GetAppearanceCameraID` already answered 0);
BySource-vs-plain camera equality.

Note: `WardrobeCollectionFrame` never receives `PLAYER_LEVEL_UP` in this
simulator (its XML declares no `<Events>` registration, matching the
original XML). That is an original-panel registration shape, not changed
here; the Wardrobe test therefore drives the frame's own
`UpdateUsableAppearances` entry (the method its `OnEvent` handler calls).
