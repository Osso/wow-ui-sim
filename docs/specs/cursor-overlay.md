# The pointer

In the window the pointer of the system shows the picture of the game, thus a move needs no redraw. A screenshot draws the same picture into the scene.

## What it must do

- [ ] The picture comes from the cursor state: the display selector (`Cursormode`), a path of `SetCursor`, and the held content below the pointer.
- [ ] `SetCursor` knows the point, cast, buy, interact, inspect, repair, move and resize names, and on Retail, PTR and Forever the ping names. INFERRED: they are the `Cursormode` members with the same name. A name with a path separator is a picture by path until the next change; UNKNOWN: its event and its result without a file.
- [ ] Held spells, actions, pet actions, mounts, talents, items, macros, equipment sets, currencies, battle pets and outfits show their icon. A talent ID may be a node, an entry or a definition ([talent spell](../../src/c_api/talent_spell.rs)); a Mists talent ID gives the spell of its Mists talent.
- [ ] Only a changed picture or scale gives the window system a new picture. A move gives none, and it asks for no redraw, also with held content.
- [ ] The picture has the size of the canvas scale times the scale of the window. On macOS the window scale is left out, because the system takes points.
- [ ] The window scene has no pointer quad. Thus the picture of `Screenshot()`, which copies the window, has no pointer.
- [ ] Live IPC screenshots append the pointer after all UI quads. Without a canvas mouse position the simulator mouse position is used, for host-driven input. Standalone screenshots have no pointer.
- [ ] If a picture file is missing, the arrow of the system stays and the log names the file. An invisible pointer would make the window unusable.

## Data to confirm

UNKNOWN (question 626), present values in one place, `cursor_picture.rs`: size 32, hot spot (0,0), held icon 32 with its centre on the hot spot, the picture of each selector.

## Limits

| System | Size of the picture | Alpha |
|---|---|---|
| X11 | physical pixels | `iced-winit-patched` premultiplies it; winit 0.30 does not |
| Wayland | physical pixels, converted with the window scale; without the viewport protocol the scale is a whole number | winit |
| Windows | physical pixels | winit |
| macOS | points, thus less sharp on a high density display | winit |

winit accepts at most 2048 pixels. Above the size of the hardware cursor the system may draw the pointer itself; UNKNOWN for each machine.

## Known gaps

- Held money and a held stable pet have no icon: their native pictures are UNKNOWN.
- `cursorSizePreferred` has no effect.
- `HideCursor` does not hide the pointer: the state that `IsCursorVisible` reads starts with false.

## Implementation inventory

- `src/lua_api/globals/real/cursor_picture.rs`: state to picture; the only table.
- `crates/sim-gui/src/iced_app/system_pointer.rs`: layers to one picture, scale, change check.
- `iced-winit-patched/src/pointer.rs`: picture to the pointer of the system.

## Tests asserting this spec

- `cursor_picture_tests.rs`, `system_pointer_tests.rs`
- `iced_app::render::tests::{cursor_talent_icon_renders_in_overlay, cursor_overlay_uses_sim_mouse_position_when_app_position_is_empty, cursor_overlay_is_last_in_screenshot_batch}`
- `iced_app::update::tests::mouse_move_with_cursor_item_requests_no_redraw`
