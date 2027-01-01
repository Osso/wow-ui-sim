# Managed frame visibility

The `C_FrameManager.GetFrameVisibilityState` of Retail, PTR and Forever reads a supplied decision for one `Enum.UIFrameType`, independent of whether a matching widget exists. See [original consumer proof](../wiki/investigations/consumer-selection-and-red-proof.md#retail-visibility-color-and-error-audio).

## What it must do

- [ ] Return the stored Boolean for the requested type. The original manager applies it at registration and on `FRAME_MANAGER_UPDATE_ALL`.
- [ ] Keep both types hidden until the host supplies a value. This is an INFERRED scenario default, not a verified 70783 native miss.
- [ ] Let `A_Admin.SetManagedFrameVisibility(frameType, shown)` replace the supplied decision without changing a widget directly or firing an event. Host scenarios publish `FRAME_MANAGER_UPDATE_ALL` to refresh registered frames.

## How it works

- [Original manager and tutorial selection](../wiki/investigations/consumer-selection-and-red-proof.md#retail-visibility-color-and-error-audio)

## Implementation inventory

- `src/c_api/c_frame_manager.rs` owns the host input and Retail query.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs`: the original interrupt tutorial's visibility follows the supplied show and hide decisions on refresh.

## Out of scope

Native sources of visibility decisions and exact invalid-type or absent-entry behavior on 70783 are UNKNOWN (R88h138). Other profiles retain their existing providers.
