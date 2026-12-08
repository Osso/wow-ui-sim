# Retail original basic consumers

INFERRED simulator policies for the following Retail 12.1.5 APIs; see [consumer route records](../wiki/investigations/consumer-selection-and-red-proof.md#retail-original-quest-input-specialization-reporting-and-item-consumers).

## What it must do

- [x] `C_ArtifactUI.IsArtifactItem(itemLocation)` resolves a supplied owned item and reports whether its catalog `ArtifactID` is nonzero. Missing items return false. The original profession gear service excludes the artifact candidate. Native classification rules are UNKNOWN.
- [x] **VERIFIED (R88h223, Retail 70688):** `IsInsane()` declares one Boolean and searches the player's aura entries for spell ID 194249, without a class or resource gate. **INFERRED:** the simulator uses its existing player aura collection; the original InsanityBar toggles its visual regions and animation on `UNIT_AURA`. Which non-priests may acquire the aura in live gameplay remains UNKNOWN. `Blizzard_UnitFrame_Mainline.toc:41` selects `Mainline/InsanityBar.xml:3`, which loads `InsanityBar.lua:15–26`.
- [x] `NotWhileDeadError()` emits a synchronous `UI_ERROR_MESSAGE` using shipped `LE_GAME_ERR_PLAYER_DEAD` and `ERR_PLAYER_DEAD`. The original panel manager calls it only when rejecting a dead player. Native event timing and exact error code are UNKNOWN. Forever also declares this function in `GameErrorDocumentation.lua:28`; the selected `Shared/UIParentPanelManager.lua:213` uses the same error path (INFERRED shared event contract).

## Tests asserting this spec

`tests/retail_visible_ui_audit6.rs`: `profession_tutorial_rejects_artifact_candidate`, `insanity_bar_projects_each_supplied_form_state`, `blocked_dead_panels_publish_error_without_blocking_living_player`.

## Out of scope

Server responses, spell/aura derivation of insanity, additional artifact predicates, and all unrelated legacy globals.
