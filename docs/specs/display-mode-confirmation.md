# Graphics display-mode confirmation

VERIFIED: The original Graphics setting uses `gxMaximize` and the Settings panel calls `UpdateWindow` for apply and revert. The function is declared in Retail `ClientDocumentation.lua:90` and Forever `:103`.

## What it must do

- [ ] Applying either selection commits the display CVar and opens the original timed confirmation.
- [ ] Keeping the setting leaves it applied; expiry restores the previous setting through the original revert path.
- [ ] INFERRED: A window update requests Windowed or Borderless Fullscreen from the committed CVar. The GUI consumes this request; the headless application does not resize an OS window.

## Implementation inventory

- `src/lua_api/globals/real/window_mode.rs` reads the committed mode and publishes an application request.
- `src/iced_app/update.rs` applies the pending mode to the host window.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: apply both modes, choose Keep once, and let the other prompt expire on the manual clock.

## Out of scope

- UNKNOWN: native host transition timing and platform-specific monitor or resolution behavior.
