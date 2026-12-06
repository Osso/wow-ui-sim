# Retail character-service display catalog

Character Select uses the display catalog to decide which acquired service tokens appear. Display metadata and eligibility remain independent.

## What it must do

- [ ] `A_Admin.SetCharacterServiceDisplayCatalog(jsonArray)` supplies rows `{serviceID, isVAS, priority}`. The original Glue UI consumes these fields and sorts by priority in `Blizzard_GlueXML/Mainline/CharacterSelect.lua:1493–1499,1714–1740`; no generated declaration was found in the pinned cache. Native population and ordering are UNKNOWN.
- [ ] `C_CharacterServices.GetCharacterServiceDisplayInfo()` returns an independent array of supplied rows. The default and an explicitly cleared catalog are empty; row identity is the pair `(isVAS, serviceID)`. This host contract is INFERRED from the original consumer.
- [ ] The original Character Select shows an eligible expansion-trial token when its display row is present and removes it when the catalog is cleared; the display row itself grants no service or time.

- [x] INFERRED: `A_Admin.SetCharacterBoostDisplayData(boostType, json)` supplies a display record keyed by boost type (`flowTitle`, optional `level`, `icon`, `iconTextureKit`, `popupTextureKit`). The original boost button uses the supplied title and icon (`CharacterSelect.lua:1672–1723`). Native missing-record behavior is UNKNOWN; the previous empty offline presentation is retained for expansion-trial startup (`Blizzard_ClassTrial.lua:202–205`).
- [x] INFERRED: `A_Admin.SetCharacterVASDisplayData(serviceType, json)` supplies the same presentation fields independently for VAS tokens; `A_Admin.SetCharacterVASDistributions(jsonArray)` supplies ordered records (`serviceType`, `amount`, `inReview`, `enabledOnRealm`). The original VAS consumer displays the supplied quantity and handles disabled-realm status (`CharacterSelect.lua:1595–1640,1672–1740`). Empty list is the offline scenario; native acquisition, policy and missing-key behavior are UNKNOWN.
- [x] INFERRED: `A_Admin.SetClassTrialHasRequiredBoost(bool)` supplies the observed availability independently of other trial state. The original class-trial event updates Apply/Buy text (`Blizzard_ClassTrialSecure.lua:29–32,47–48`; `Blizzard_ClassTrial.lua:68–70,150–164`). False is the prior offline default, not native evidence.

- [ ] VERIFIED: Existing simulator protected-call policy must remain in force for all four presentation queries.

## How it works

- [Character services and glue state](../wiki/investigations/retail-callback-inputs.md)

## Implementation inventory

- `src/c_api/scenario_observations/character_service_display.rs` — supplied rows and API projection.
- `src/c_api/c_character_services/display_model.rs`, `display_inputs.rs`, `display_queries.rs` — offline service presentation observations and query projection.

## Tests asserting this spec

- `tests/glue_character_select.rs` — original Character Select service refresh, boost presentation and VAS count.
- `tests/blizzard_class_trial_loads.rs` — original event-driven Apply/Buy button text.
- `tests/c_character_services_probes.rs` — existing protected-call enforcement remains active.

## Out of scope

- Account purchases, assignment, entitlement, and WoW Forever display behavior.
