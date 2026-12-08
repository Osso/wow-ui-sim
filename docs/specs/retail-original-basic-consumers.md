# Retail original basic consumers

INFERRED simulator policies for the following Retail 12.1.5 APIs; see [consumer route records](../wiki/investigations/consumer-selection-and-red-proof.md#retail-original-quest-input-specialization-reporting-and-item-consumers).

## What it must do

- [x] `C_ArtifactUI.IsArtifactItem(itemLocation)` resolves a supplied owned item and reports whether its catalog `ArtifactID` is nonzero. Missing items return false. The original profession gear service excludes the artifact candidate. Native classification rules are UNKNOWN.
- [x] `IsInsane()` returns the supplied player insanity visual flag (default false); the original InsanityBar toggles its visual regions and animation. Native activation conditions are UNKNOWN.
- [x] `NotWhileDeadError()` emits a synchronous `UI_ERROR_MESSAGE` using shipped `LE_GAME_ERR_PLAYER_DEAD` and `ERR_PLAYER_DEAD`. The original panel manager calls it only when rejecting a dead player. Native event timing and exact error code are UNKNOWN.

## Tests asserting this spec

`tests/retail_visible_ui_audit6.rs`: `profession_tutorial_rejects_artifact_candidate`, `insanity_bar_projects_each_supplied_form_state`, `blocked_dead_panels_publish_error_without_blocking_living_player`.

## Out of scope

Server responses, spell/aura derivation of insanity, additional artifact predicates, and all unrelated legacy globals.
