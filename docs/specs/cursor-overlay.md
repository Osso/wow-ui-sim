# The pointer

In the window the pointer of the system shows the picture of the game, thus a move needs no redraw. A screenshot draws the same picture into the scene.

## What it must do

- [ ] The picture comes from the cursor state: the display selector (`Cursormode`), the text of `SetCursor`, or the held content. The files of the modes are VERIFIED on Retail, PTR, Forever and Mists (answer 626) and INFERRED on Wrath, Era and Anniversary. The error pictures start at 47, on PTR and Forever at 48 because 47 is `GamepadInteract`.
- [ ] `SetCursor` knows the native names. Which name selects which mode is INFERRED; the native switch has eight more names that are UNKNOWN. Without an argument it restores the base cursor. Any other text is the file of a picture until the next change and gives no error; UNKNOWN: whether it gives `CURSOR_CHANGED` (here it does not).
- [ ] `CURSOR_CHANGED` has the type of the held content, not the picture. An unchanged selector sends nothing.
- [ ] The point that the pointer shows is its top left corner. The crosshair pictures, which use their centre, are not supported: nothing selects them.
- [ ] `cursorSizePreferred` 0 to 4 gives 32, 48, 64, 96 or 128 pixels. -1, the default, uses the display scale: above 1.3, 2, 3 and 4 gives the next size; on Mists only 1.3 (INFERRED on Wrath, Era and Anniversary). The atlas member of that size is used, then the next smaller one, then the file with 32 pixels.
- [ ] Held content is one picture with the pointer: each pixel of the mask `Item` that is not clear replaces the pixel of the icon. The mask has 32 pixels, or 64 for a larger size. VERIFIED for items on Retail, INFERRED for all other content.
- [ ] `HideCursor` hides the pointer and the held picture; the held content stays. `IsCursorVisible` starts with true.
- [ ] Held spells, actions, pet actions, mounts, talents, items, macros, equipment sets, currencies, flyouts, battle pets and outfits show their icon. A talent ID may be a node, an entry or a definition ([talent spell](../../src/c_api/talent_spell.rs)); a Mists talent ID gives the spell of its Mists talent.
- [ ] Only a changed picture or size gives the window system a new picture. A move gives none, and it asks for no redraw, also with held content.
- [ ] The picture has physical pixels, thus the scale of the canvas does not change it; the scale of the window only selects the automatic size. On macOS the window scale is left out, because the system takes points.
- [ ] The window scene has no pointer quad. Thus the picture of `Screenshot()`, which copies the window, has no pointer.
- [ ] Live IPC screenshots append the pointer after all UI quads, with the size for display scale 1. There a partly clear mask pixel mixes with the icon. Without a canvas mouse position the simulator mouse position is used, for host-driven input. Standalone screenshots have no pointer.
- [ ] If a picture file is missing, the arrow of the system stays and the log names the file. An invisible pointer would make the window unusable.

## UNKNOWN

- The picture of held spells, macros, money, currencies, pets and equipment sets.
- The size of a picture by file: 32 here.
- How the client computes the display scale, and what the system does after it.
- The mode 47 picture of PTR and Forever: no file or atlas member with its name is in the data, thus the pointer of the system stays.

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

## Implementation inventory

- `crates/sim-frames/src/lua_api/globals/real/cursor_picture.rs`: state to picture; the only table.
- `crates/sim-gui/src/iced_app/system_pointer.rs`: textures to one picture, change check.
- `iced-winit-patched/src/pointer.rs`: picture to the pointer of the system.

## Tests asserting this spec

- `cursor_picture_tests.rs`, `system_pointer_tests.rs`
- `iced_app::render::tests::{cursor_talent_icon_renders_in_overlay, cursor_overlay_uses_sim_mouse_position_when_app_position_is_empty, cursor_overlay_is_last_in_screenshot_batch}`
- `iced_app::update::tests::mouse_move_with_cursor_item_requests_no_redraw`
