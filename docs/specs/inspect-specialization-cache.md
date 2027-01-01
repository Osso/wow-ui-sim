# Retail inspect specialization cache

`C_SpecializationInfo.GetInspectSpecialization` reads one host-supplied inspect response for the requested unit identity.

## What it must do

- [ ] Require a unit argument and return the supplied specialization ID only when the resolved identity matches the cached identity; otherwise return zero.
- [ ] Apply the same cache match to the player as to other units.
- [ ] VERIFIED (70783 UI/docs, R88h157): `INSPECT_TRAIT_CONFIG_ID` is -1; the original class talent frame selects -1 with an inspected unit and `VIEW_TRAIT_CONFIG_ID` (-3) in inspect mode without a unit. `Blizzard_InspectUI/Mainline/Blizzard_InspectUI.lua:36–44` accepts `INSPECT_READY` only for the shown unit's GUID. `Blizzard_ClassTalentsFrame.lua:861–892` selects the view and clears its configuration and tree when explicitly given a nil config.
- [ ] INFERRED: -1 selects the current remote inspect view, not a remote saved loadout ID. The simulator's read-only config shows supplied purchases and never reads the local player's purchases.
- [ ] INFERRED: `NotifyInspect` clears the existing Retail specialization cache and supplied trait purchases before a subsequent response is supplied.
- [ ] Preserve the simulator's identity-restriction output policy.
- [ ] The login preserves the identity of the Blizzard-published deprecated `GetInspectSpecialization` alias.

## Best-guess basis

`SpecializationInfoDocumentation.lua:97–109` declares the unit and numeric result. `Blizzard_PlayerSpells/Blizzard_PlayerSpellsFrame.lua:292` consumes the API. Retail build 70688 static evidence supports the specialization one-cache decision and specialization request clearing; end-to-end numeric publication and runtime response timing remain unobserved. It does not establish clearing rules for trait replies.

## How it works

- [Lua API](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/c_api/c_spec.rs` reads the inspect cache.
- `src/c_api/inspect_talents.rs` validates host-supplied node purchases and projects the original `INSPECT_TRAIT_CONFIG_ID` tree.
- `src/lua_api/globals/inventory_probes.rs` clears it on `NotifyInspect`.
- `crates/sim-base/src/lua_api/state/sim_state.rs` holds host-supplied identity and specialization.

## Tests asserting this spec

- `tests/retail_visible_ui_8.rs::original_inspect_talents_renders_distinct_remote_loadouts` opens two inspected class trees and checks the original node buttons.
- `tests/patch_12_1_0_publication_sweep.rs::inspected_spec_cache_is_read_by_player_spells` exercises two matching values, a mismatch and request clearing.
- `tests/patch_12_1_0_publication_sweep.rs::inspect_specialization_deprecated_alias_matches_original_publisher` checks alias and namespace member identity after restoration.

## Known gaps (current cycle)

- [ ] UNKNOWN (70688 native, R88h157): what a valid trait reply clears or replaces, and when. The specialization cache's GUID check and specialization update before notification do not establish the trait cache's behavior. Response arrival and `INSPECT_READY` ordering are not modeled by the supplied cache.
- [ ] Numeric unit conversion, exact argument errors and full secret-value parity require further proof.

## Out of scope

Network inspection and inspection cache expiry are not simulated.
