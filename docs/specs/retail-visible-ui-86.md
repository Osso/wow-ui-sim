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
  (no client dispatch in retained native text — only a conditional packet
  submit). `C_WowSurvey.OpenSurvey()` records the open and fires nothing;
  there is no host-pended delivery queue. Consumers:
  `Blizzard_Professions/Blizzard_ProfessionsFrame.lua:489`
  (close path via `ShowProfessionsFrame()` + `HideUIPanel`), and the
  `WOW_SURVEY` popup first button (`Blizzard_WowSurveyUI.lua:12`, via
  `StaticPopup_Show("WOW_SURVEY")`). Native delivery timing, throttle
  limits, and nil-argument behavior UNKNOWN (the strict required-integer
  read here errors on nil — a labeled guess).
- [x] INFERRED: `C_ExpansionTrial.OnTrialLevelUpDialogClicked()` and
  `OnTrialLevelUpDialogShown()` exist, return nothing, and are recorded in
  sim state. Consumers:
  `Blizzard_ExpansionTrial/Mainline/Blizzard_ExpansionTrial.lua:115`
  (original dialog button `OnClick` script, reached by showing the dialog
  through its `PLAYER_LEVEL_CHANGED` callback at line 155-158 and pressing
  `dialog.Button:Click()`), `:158/:167/:175` (level/campaign/
  entering-world callbacks). VERIFIED forwarding to distinct external
  actions; what those actions record natively is UNKNOWN.
- [x] INFERRED: `C_TransmogCollection.UpdateUsableAppearances()` exists,
  records the call, and is otherwise a no-op: it mutates no collected or
  known state, so `PlayerKnowsSource` keeps its base behavior. Consumer:
  `Blizzard_Collections/Mainline/Blizzard_Wardrobe.lua:351`
  (timer-deferred from `WardrobeCollectionFrameMixin:UpdateUsableAppearances`,
  reached from its `PLAYER_LEVEL_UP` handler at line 161 after the frame
  is shown through `ToggleCollectionsJournal(5)` and registers the event
  in `OnShow` at line 200; `PLAYER_LEVEL_UP` payload is `level` first,
  `UnitDocumentation.lua:3711`). VERIFIED: retained text proves only that
  a native update helper runs; the refresh predicate is UNKNOWN.
- [x] Permanent 3D-gap placeholder: `C_TransmogCollection.GetAppearanceCameraIDBySource(sourceID, variation?)`
  publishes integer 0 for every source, the same as the existing plain
  `GetAppearanceCameraID`. The camera ID feeds only 3D model-scene camera
  setup, an intentionally unsupported domain; no camera data is modeled
  and no camera field is added. Unknown-source 0 is INFERRED from
  retail-ui87:237-246 (an integer is always published, never nil —
  VERIFIED no nil path). Known-source 0 is a simulator placeholder only;
  the native value is UNKNOWN. Equality with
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
    error-handler delta must be empty, the recorded serve moment must be
    `ProfessionTable`, and no `SURVEY_DELIVERED` may fire).
  - `retail_ui86_panels::retail86_wow_survey_opens_through_wow_survey_popup_without_delivery`
    (the `WOW_SURVEY` popup button path records one open and fires no
    `SURVEY_DELIVERED`; missing serve moment errors).
  - `retail_ui86_panels::retail86_expansion_trial_dialog_button_completes_through_original_click`
    (dialog shown by its level-change callback, then `dialog.Button:Click()`
    records the click).
  - `retail_ui86_panels::retail86_expansion_trial_level_up_event_reports_dialog_shown`
    (trial account at the level limit; `PLAYER_LEVEL_CHANGED` shows the
    dialog and reports shown once).
  - `retail_ui86_panels::retail86_wardrobe_level_up_refresh_records_without_mutating_ownership`
    (after `ToggleCollectionsJournal(5)` shows the Wardrobe frame, a
    `PLAYER_LEVEL_UP` event with `level` first records one refresh and
    leaves ownership and knows-source unchanged).
  - `retail_ui86_panels::retail86_wardrobe_source_camera_query_publishes_integer`
    (known and unknown sources publish an integer camera ID; the unknown
    source is the inferred zero).

Each selector rejects a missing registration (namespace/type asserts,
error-handler deltas, and recorded counts must move). The professions
selector additionally rejects the previous synchronous-delivery shape by
requiring the real close path to record its serve moment.

## Known gaps

UNKNOWN: native survey throttle limits/intervals and whether/when the real
client fires `SURVEY_DELIVERED` (server reply vs client code outside the
retained window); `TriggerSurveyServe` nil behavior; `OpenSurvey` normal-path
return (restricted arm returns zero results VERIFIED); external
trial-dialog action signatures/effects; usable-refresh predicate details;
native camera-ID values for known sources (simulator 3D-gap placeholder 0;
`GetAppearanceCameraID` already answered 0); BySource-vs-plain camera
equality.

Note: `WardrobeCollectionFrame` registers `PLAYER_LEVEL_UP` in its
`OnShow` handler (not in XML), so the Wardrobe test shows the frame
through `ToggleCollectionsJournal(5)` before firing the event; the
handler's timer-deferred refresh is then recorded without mutating
ownership or knows-source state.
