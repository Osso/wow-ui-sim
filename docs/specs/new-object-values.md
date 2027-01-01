# Values of a new object

`CreateFrame`, `CreateLine`, `CreateAnimation` and `CreateControlPoint` give a new object the values below, before a template or XML attribute changes them. INFERRED from the wowless data, which has the same values for Retail, PTR, Forever, Mists and Era; Wrath takes them too.

## What it must do

- [ ] Slider: `VERTICAL`, range 0 to 0, value step 0.001, 0 steps per page. StatusBar: `HORIZONTAL`, range 0 to 0.
- [ ] Line: thickness 4. GameTooltip: strata `MEDIUM`, not fixed; `TOOLTIP` comes from the stock template.
- [ ] Alpha: `GetToAlpha()` 0. RadialProgress: `GetToPercent()` 0. Control point without an order argument: order 99.
- [ ] Browser and Checkout: resizable, and they take mouse clicks, mouse motion and the wheel.
- [ ] PlayerModel: `GetDoBlend()` true. Model: fog from 0 to 1. ModelScene: fog from 1e7 to 1e8.
- [ ] Cooldown: `GetEdgeScale()` is the square root of 2, `GetCountdownAbbrevThreshold()` 120 ([text](cooldown-abbreviation-threshold.md), [edge](toy-cooldown-visibility.md)).
- [ ] A new Slider has no regions. A new EditBox has its text as a region. Neither has a key for a region; keys such as `Low`, `High` and `Text` come from templates.

## Known gaps

- [ ] A new Font object has keys that begin with `__`; the client has none.

## Implementation inventory

- `crates/sim-base/src/widget/frame_defaults.rs`, `crates/sim-base/src/widget/frame.rs` (`initialize_for_type`), `crates/sim-widget/src/widget/frame_types.rs`
- `src/lua_api/globals/create_frame/helpers_shared.rs` (`build_initial_frame`, `install_editbox_text`)
- `crates/sim-base/src/lua_api/animation.rs`, `crates/sim-base/src/lua_api/frame/methods/button_anchor_hierarchy/animations/path.rs`

## Tests asserting this spec

- `tests/frame_creation.rs`: `a_new_object_has_the_values_of_the_client`, `a_new_model_and_browser_have_the_values_of_the_client`, `a_new_slider_or_edit_box_has_no_keys_for_its_regions`
- `tests/startup_api_widgets.rs`: `editbox_exposes_backing_fontstring_region`
