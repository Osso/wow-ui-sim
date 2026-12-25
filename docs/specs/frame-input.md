# Frame input

The input that a frame takes when it is created, and the script handlers that
switch input on. Native behaviour: Retail and Mists are VERIFIED, other clients
are INFERRED. Attributes that switch input on are in
[XML frame attributes](xml-frame-attributes.md).

## What it must do

Defaults:

- [ ] Button, CheckButton, EditBox, Slider and ColorSelect take mouse clicks and
  mouse motion. All other types take neither.
- [ ] EditBox takes keyboard input. All other types do not.
- [ ] No type takes the mouse wheel.
- [ ] A SimpleHTML takes no mouse input, and its links stay clickable.

## Implementation inventory

- `src/widget/frame.rs`: `initialize_input_for_type` sets the defaults.

## Tests asserting this spec

- `src/loader/tests/input_switch_on.rs`
- `crates/sim-gui/src/iced_app/hyperlink_tests.rs`:
  `a_link_of_a_simple_html_frame_without_mouse_is_clickable`

## Known gaps (current cycle)

- [ ] Hit testing treats an EditBox as mouse-on also after `EnableMouse(false)`.
