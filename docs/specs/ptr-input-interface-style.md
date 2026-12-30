# PTR input interface style

PTR 12.1.7.70493 declares `C_InputInterfaceStyle.GetCurrentStyle()` in generated `InputInterfaceStyleDocumentation.lua`. The original TOC-selected `Blizzard_SharedXML/Mainline/InputUtil.lua` uses this query. This contract covers publication of the existing input-style state, not native device selection. See the [investigation](../wiki/investigations/ptr-input-interface-style.md).

## What it must do

- [x] PTR publishes `GetCurrentStyle()` with the non-nil `InputDeviceInterfaceType` result `Mkb`.
- [x] PTR publishes the documented enum members `Mkb = 0` and `Gamepad = 1`.
- [x] The style stays `Mkb` (VERIFIED, 12.1.7.70668: a build setting stops the client from reading the CVar into its style; INFERRED for 70493). No transition event is sent.
- [x] `InputDeviceInterfaceStyle` is not registered, as in the wowless CVar list of 12.1.7.71238. The stock `InputUtil.IsGamepadUISupported()` thus gives false, and the UI has no gamepad checkbox.
- [ ] 70668 still requests a UI reload when this CVar changes. With no registered CVar, `SetCVar` cannot reach that rule here.
- [x] Original, runtime-selected `InputUtil` predicates and immediate setup/init callbacks run for the Mkb style only.
- [x] Preserve existing Forever publication and leave Retail and Classic publication unchanged. The checked Retail manifest and generated input docs do not declare this namespace or enum.

- [x] PTR accepts `INPUT_DEVICE_INTERFACE_TRANSITION` through the strict `all(client-ptr, retail-12-1-5)` epoch exception. Loading the original SharedXML closure must produce no Lua errors; its listener must report registration true and an unrelated event false. Retail and Forever event validity remain unchanged.

## SharedXML listener assumption

The PTR selector expects two listeners, one per environment, without changing normal loading or secure replay. This is an approved expectation correction, not native-count proof.

REVISIT: Assumed twice (normal + secure replay) per user decision 2026-10-25; native count unproven (benlla-re 5875, Clank 5.0.3 audit game-engine acd869efa). Re-check once Retail is decompiled.

Decision key: `sharedxml_twice_default_20261025`.

## How it works

- [Selection, backing state and static contradiction table](../wiki/investigations/ptr-input-interface-style.md).
- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md).

## Implementation inventory

- `crates/sim-input/src/lib.rs` — style values and transition result.
- `src/c_api/c_input_interface_style.rs` — state-backed getter and enum publication.
- `src/c_api/registration.rs` — profile publication boundary; GREEN selects PTR and existing Forever through `client_profile::ACTIVE`.
- `src/lua_api/globals/real/input_interface.rs` — existing Forever legacy query over the same style field; unchanged.

- `src/event/valid_events.rs` — narrow `all(client-ptr, retail-12-1-5)` event exception. Declaration: `Blizzard_APIDocumentationGenerated/InputDocumentation.lua:341-348 in the pinned PTR70493 cache` names `INPUT_DEVICE_INTERFACE_TRANSITION`, marks it synchronous, and declares non-nil `newMode`/`oldMode` input-style enums. This does not change queued delivery policy.

## Tests asserting this spec

- `tests/ptr_input_interface_style.rs` — original SharedXML dependency closure through runtime TOC selection, the Mkb style, the InputUtil event registration and the absent CVar.
- `tests/wowforever_input_style.rs` — prior slot-2 preservation: three pass; case 1 fails on missing `C_GamePad.IsEnabled`. The 70532 API declaration exists, but no backing capability state is modeled. This is a report-only API gap, not a fixture repair; no Forever runtime rerun is claimed here.

## Known gaps (current cycle)

- [x] Current merged-source PTR GREEN and producer-only RED executed; PTR all-target check passes with only the three allowed `fast_handler_late_bind.rs` dead-code warnings; Retail all-target check passes with zero warnings. Exact source/cache/CVar/CPU receipts are linked from the [investigation](../wiki/investigations/ptr-input-interface-style.md#approved-twice-final-proof-2026-10-25). Historical stock/Forever evidence is not replaced by a new runtime claim.
- [ ] Laptop questions: native initial style, relation to the style CVar and physical device state, same-style event behavior, and synchronous transition delivery. Existing simulator policy is not native evidence.

## Out of scope

Host gamepad delivery, CVar/device reconciliation, extra APIs, new default values, Retail publication without declaring docs, vendor edits and general PTR startup cleanup. Generated `InputDocumentation.lua` documents the transition event; this repair does not change its existing simulator queue policy.
