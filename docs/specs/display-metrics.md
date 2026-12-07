# Display metrics

The simulator distinguishes physical display pixels from its base layout canvas. `WowLuaEnv` owns these inputs in `src/lua_api/env_runtime.rs`; see [layout coordinates](../layout-system.md) and [[layout-system]] for frame resolution.

## What it must do

- [x] Preserve `set_screen_size(width, height)` as an explicit one-to-one canvas/output input, including existing screen API behavior.
- [x] Accept physical display dimensions through `set_display_size(width, height)`, retain them for `GetPhysicalScreenSize`, and derive the base UI canvas using Blizzard PixelUtil's 768-unit reference height.
- [x] Apply UIParent scale separately: physical 3440×1440 at scale 0.8 must report approximately 2293.333×960 through `GetScreenWidth`, `GetScreenHeight`, and `UIParent:GetRect`, while `GetEffectiveScale` remains 0.8.
- [x] Resize physical displays without losing UI scale, and reject nonpositive/nonfinite dimensions without mutating screen state.
- [x] Convert pixels to UI units using `pixels * 768 / (physicalHeight * frameScale)`, matching Blizzard's `PixelUtilSecure.lua`.

### Forever gamepad aim position

- [x] `GetCursorCenterPosition()` returns the horizontal midpoint of the base canvas and its height multiplied by `CursorCenteredYPos`. **Best guess (R88h55):** `Blizzard_Gamepad/Blizzard_Gamepad.toc` selects Camelot and loads `UI/Reticle/GamepadReticle.lua:21–25`, which divides the Y result by the reticle effective scale. `Blizzard_APIDocumentationGenerated/InputDocumentation.lua:10–19` declares two numbers. The Forever 70959 cached source is INFERRED for 70707. Native coordinate basis and the exact CVar mapping remain UNKNOWN.
- [x] The selected reticle reacts to display-size changes using the configured aim position. This is independent of the current mouse location.

### Captured layout replay

- [x] Reproduce selected frames from the captured physical `3440×1440` display, effective scale `0.8`, and raw saved `Ultrawide` EditMode cache through normal Blizzard startup, without assigning measured outputs. Simulator startup repairs must not replace Blizzard-owned ObjectiveTracker anchors or height in either default or custom layouts.
- [x] Remove every ObjectiveTracker anchor/height repair from post-event layout and startup. Native Blizzard/EditMode layout owns tracker geometry for both default and custom layouts.

### Display scale inputs

- VERIFIED (Blizzard Lua): `Blizzard_SharedXMLBase/FrameUtil.lua` uses
  `GetDefaultScale()` in `ApplyDefaultScale`, clamps it to optional caller
  bounds, and applies it with `SetScale`. The original
  `Blizzard_SettingsDefinitions_Shared/Graphics.lua` uses the minimum and
  maximum render-scale getters as slider bounds.
- INFERRED (simulator mapping): `set_display_scale_inputs(default, min, max)`
  supplies these values explicitly, independently of physical pixels, render
  resolution, and UIParent scale. Inputs must be finite and positive, and
  render-scale bounds must be ordered. The simulator retains its earlier
  neutral startup inputs (1.0, 0.5, 1.0), not claimed as Blizzard defaults.
- UNKNOWN: native calculation, defaults, initialization, and profile-specific
  rules for all three getters. No display-geometry formula is inferred.

### Backend DPI scale

- **VERIFIED (R88h204, Retail 70688 and Forever 70707):** `GetScreenDPIScale` returns the backend multiplier times `current / reference` in single precision, or `1.0` if either unsigned size is zero. Both cached `ScreenDocumentation.lua:29–37` entries declare a numeric result.
- **VERIFIED (cached UI):** `Blizzard_SimpleCheckout.toc:2–8` selects secure `Blizzard_SimpleCheckout.lua:113–132`. The checkout normalizes the live multiplier and caps its desired size against physical pixels. The same physical dimensions can produce different checkout sizes.
- **INFERRED (simulator input mapping):** `set_screen_dpi_inputs` supplies the backend scalar and the two size inputs independently of physical pixels and frame scale. The simulator starts with neutral inputs. Native startup and monitor event rules remain **UNKNOWN**.

## How it works

- [Layout system](../layout-system.md)
- [Live frame-position investigation](../wiki/investigations/frame-position-baseline-drift.md) — causal replay diagnosis and parity limits

## Implementation inventory

- `src/lua_api/env_runtime.rs` — explicit canvas/display setters and screen globals.
- `src/lua_api/state/sim_state.rs` — literal `screen_width`/`screen_height` base-canvas fields and separate `physical_screen_width`/`physical_screen_height` pixel fields.
- `src/lua_api/state.rs` — initial one-to-one dimensions.
- `src/lua_api/workarounds/temporary/post_event_frame_layout.rs` — remaining unrelated frame repairs; no ObjectiveTracker repair remains.
- `src/startup.rs` — startup orchestration; no duplicate headless tracker-height clamp remains.

## Tests asserting this spec

- `tests/blizzard_store_ui_loads.rs` — distinct supplied DPI inputs change the original checkout dimensions.
- `src/lua_api/globals/real/display_scale.rs` — live ratio and zero-size tests.
- `tests/screen_mode.rs` — existing canvas contracts, captured physical/UI metrics, resize, and invalid-input behavior; 9/9 passed for commit `b8d098059`.
- `tests/frame_position_replay.rs` — captured-configuration replay remains within the existing one-UI-unit tolerance after commit `c6a452dfc`; focused display/replay/probe verification passed 12/12. This is selected-frame causal replay, not bitwise-exact UI parity: the empty right managed container is width `0` in simulation versus about `1` live.

- `tests/frame_positions.rs` — 28/28 named default-canvas cases pass with state/parent checks and unchanged tolerances.

## Known gaps (current cycle)

No failing check remains in the bounded input/replay scope. Cache `12.1.0.69497` and live capture `12.1.0.69587` are not claimed byte-identical; source extraction could not establish that identity. Selected-frame comparisons retain their one-UI-unit tolerance.

## Out of scope

- Changing existing GUI/headless canvas callers in this input-model slice.
- Detecting host OS DPI or monitor change events automatically.
- Assigning measured frame rectangles or anchors as simulator setup values.
- Whole-client, all-addon, or byte-identical-source parity claims.
