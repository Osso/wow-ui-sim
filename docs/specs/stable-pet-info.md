# Supplied stable slot observations

Retail/PTR `C_StableInfo.GetStablePetInfo(index)` reads explicit per-slot observations. Source: `crates/sim-housing/src/c_api/c_stable_info/pet_info.rs`. See the [system page](../wiki/systems/stable-pet-info.md).

## What it must do

### Publication

- [x] Publish the slot query and simulator inputs on Retail/PTR via ACTIVE.
- [ ] Execute other-profile publication preservation. Forever's separate producer and other profiles' absence are preserved by source gating and seven-profile compilation; the raw publication fixture is compiled-not-executed outside Retail/PTR. Runtime coverage remains with I1 frozen-SHA acceptance.

### Supplied observations

- [x] Accept a complete profile-specific PetInfo or nil per slot. A slot without a record returns one nil: the documentation declares the result nullable, and the stock `FindFirstPet` reads every slot and tests for nil.
- [x] Return fresh records/ability arrays for populated observations. Never infer a slot record from the active-pet list.
- [x] Preserve independent environment state, copied inputs, transactional input validation, replacement and clearing.
- [x] Feed installed original selected StableFrame.RefreshSelectedPetData and bounded secondary-slot SetPet control flow; changing supplied slots and values changes what the consumers receive.

Pinned declarations: each profile's `Blizzard_APIDocumentationGenerated/StableInfoDocumentation.lua`: Retail70448 function66–79 and PetInfo193–214; PTR70493 function88–101 and PetInfo215–241; Forever70532 agrees with PTR but is unchanged. All declare required luaIndex and nullable PetInfo; none declares MayReturnNothing. Retail has16 fields and PTR21. Numeric/string/boolean/array values are supplied, including documented-default uiModelSceneID; no native values are guessed.

Simulator inputs: `A_Admin.SetStablePetInfo(slot, record_or_nil)` supplies a record or an empty slot; `A_Admin.ClearStablePetInfo(slot)` removes it. Positive integral representable slot and matching record.slotID are simulator validation policies, not native argument-validation claims.

## How it works

- [Per-slot state and shared codec](../wiki/systems/stable-pet-info.md)

## Implementation inventory

- `crates/sim-housing/src/c_api/c_stable_info/pet_info.rs`: supplied-state query and simulator inputs.
- `src/c_api/c_stable_info/active_list.rs`: existing PetInfo decoder/projector reused without policy refactor.
- `src/c_api/c_stable_info.rs`, `src/lua_api/globals/admin.rs`: profile-gated registration wiring.
- `src/lua_api/state.rs`, `state/sim_state.rs`: environment-local observations.

## Tests asserting this spec

- `tests/stable_pet_info.rs`: original selection/secondary consumers and snapshot/input behavior.
- `tests/stable_active_list.rs`: existing original active-slot preservation with explicit empty secondary observation.
- `tests/stable_pet_info_surface.rs`: raw publication, active-list independence and excluded-profile preservation fixture.

## Known gaps (current cycle)

Merged runtime proof uses GREEN6f1f29349 and producer-only RED2c66b42ec: six original-consumer REDs and fourteen GREEN cases, with byte-identical fixtures. Fresh raw stock maps are unchanged per key/count: Retail0/0 and PTR122/138. All100 launch CVar guards pass, including44 merged launches.

All seven canonical all-target checks pass with zero Cargo JSON/plain compiler warnings. Retail/PTR/Forever/Wrath use6f1f29349; Mists/Era/Anniversary use3af7fab2a after the approved Mists-only fixture field repair. That test-only change does not invalidate other profiles or runtime proof. Formatting/readability pass. Only excluded-profile runtime publication coverage remains deferred above.

## Retail opening

VERIFIED (R88h159, Retail 70783): `Blizzard_StableUI.lua:294–297,318–357` refreshes both lists and the counter immediately in `OnShow`. No synthetic `PET_STABLE_UPDATE` is needed to open this panel. The pinned Retail StableUI Lua/XML has no Purchase button; its counter is not a purchase-visibility gate. A later update can refresh the panel; native open/update notification order remains UNKNOWN.

## Retail slot transfer

- [ ] `C_StableInfo.SetPetSlot(origin, destination)` moves an explicitly observed occupied slot into an explicitly observed destination. For an occupied destination, exchange the two records; set each record's `slotID` to its destination. The active list and stable list reflect the same transfer without replacing unrelated observations. Unobserved slots do not manufacture pets.
- [ ] The original Put in Stable / Make Active button must redraw the transfer when `PET_STABLE_UPDATE` is delivered. **VERIFIED:** `StableInfoDocumentation.lua:144–152,183–187` declares the setter and event. `Blizzard_StableUI/Blizzard_StableUI.lua:278–292,318–330,391–401` calls the setter and records the selection after it returns. **INFERRED:** the local acknowledgement is deferred to the next timer-processing boundary so the original selection refresh sees the new slot. Native acknowledgement timing and summoned pet policy remain unknown.
- [ ] `tests/retail_ui_audit10.rs::stable_toggle_moves_active_pet_and_returns_it` exercises both directions through the selected button.

## Out of scope

Native ownership/defaults/acquisition, native timing/selection, full stable-window lifecycle, specialization catalog, classic legacy globals, Forever producer changes and 3D pet rendering are separate contracts.
