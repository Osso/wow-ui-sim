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

Scripts in XML, on every route that installs them (`method=`, `function=` and
inline text):

- [ ] `OnEnter`, `OnLeave`, `OnMouseDown`, `OnMouseUp` and `OnDragStart` switch
  on mouse clicks and mouse motion.
- [ ] `OnMouseWheel` switches on the mouse wheel.
- [ ] `OnKeyDown`, `OnKeyUp` and `OnChar` switch on keyboard input. The native
  client keeps key input and character input apart; the simulator has one flag,
  and `IsKeyboardEnabled` is true for either.
- [ ] `OnGamePadButtonDown` and `OnGamePadButtonUp` switch on gamepad buttons,
  and `OnGamePadStick` the gamepad stick. The alias `OnGamepadStick` does the same.
- [ ] No other handler switches input on.
- [ ] `autoEnableInput="false"` stops its own script only. The script is set.
- [ ] No script switches input off.

Scripts from Lua:

- [ ] `SetScript` with a function switches on the same inputs as the XML script,
  but not for `OnDragStart`. No `autoEnableInput` applies.
- [ ] `HookScript` on a frame without the script does the same as `SetScript`.
  On a frame with the script it only chains the handler: after
  `EnableMouse(false)` it does not switch the mouse on again.
- [ ] `SetScript(name, nil)` switches no input on or off.

Mouse buttons (VERIFIED: the middle button and the buttons 4 and 5 go to the frame):

- [ ] The right, middle, 4 and 5 buttons give the frame `OnMouseDown` and
  `OnMouseUp`, and `OnClick` for the edges in `RegisterForClicks`. The names are
  `RightButton`, `MiddleButton`, `Button4` and `Button5`.
- [ ] Their press raises a toplevel frame, as a left press does.
- [ ] A release outside the window ends the press without a click.
- [ ] A button in `RegisterForDrag` that moves 5 pixels from its press starts
  `OnDragStart`; its release gives `OnDragStop` to that frame and `OnReceiveDrag` to
  the frame under the pointer, and no click. VERIFIED from stock files: action
  buttons register the left and the right button. INFERRED: the same for the middle,
  4 and 5 buttons, the button name as argument of all three scripts, and one drag at
  a time.
- [ ] A right release without a drag clears the cursor; after a drag it drops.
- [ ] Ctrl+Shift+middle click opens the inspector of the simulator. The frame gets
  no script. This is not native.

## Implementation inventory

- `crates/sim-gui/src/iced_app/mouse.rs`: `press_secondary_button` and
  `release_secondary_button`.
- `crates/sim-base/src/widget/frame.rs`: `initialize_input_for_type` sets the defaults.
- `src/lua_api/frame/methods/text_attribute_event/script_input.rs`: the input of
  each handler, the XML rule and the Lua rule.
- `src/loader/helpers.rs`: `script_setter` keeps `SetScript` from switching
  input on for an `autoEnableInput="false"` script.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/mouse_tests/secondary_buttons.rs`
- `src/loader/tests/input_switch_on.rs`
- `crates/sim-gui/src/iced_app/hyperlink_tests.rs`:
  `a_link_of_a_simple_html_frame_without_mouse_is_clickable`
- `crates/sim-gui/src/iced_app/mouse_hover_tests.rs`:
  `mouse_edge_scripts_imply_mouse_enabled_and_update_hit_grid`

## Known gaps (current cycle)

- [ ] Hit testing treats an EditBox as mouse-on also after `EnableMouse(false)`.
- [ ] `autoEnableInput="false"` has no effect on a Texture or FontString script,
  and their XML mouse attributes are not read. Do both together: the native
  drop-down menu icon takes mouse motion from its attribute.
