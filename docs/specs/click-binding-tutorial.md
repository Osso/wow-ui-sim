# Click-binding tutorial

Retail and Forever `Blizzard_APIDocumentationGenerated/ClickBindingsDocumentation.lua:80–86,105–107` declare the tutorial query and no-argument setter. Both profiles select `Blizzard_ClickBindingUI.toc:5` and `Blizzard_ClickBindingUI.xml:3`. The original consumer `Blizzard_ClickBindingUI.lua:603–614,816–818` shows the tutorial if it has not been shown, and marks it as shown on hide.

## What it must do

- [ ] INFERRED: Return the simulated tutorial state; dismissing the tutorial marks it as shown.
- [ ] The next original frame-show callback must not show the dismissed tutorial again.
- [ ] The stock scenario retains the previous already-shown state; this is not a native default claim.

## Implementation inventory

- `src/c_api/c_click_bindings.rs`: tutorial state operations.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: per-environment tutorial state.

## Tests asserting this spec

- `tests/click_targeting.rs`: `original_click_binding_tutorial_tracks_dismissal`.

## Out of scope

- Persistence between client sessions; native persistence scope is unknown.
