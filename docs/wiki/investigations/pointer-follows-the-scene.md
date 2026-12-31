# The pointer moved only with a finished frame

The window scene drew the pointer as a quad and hid the pointer of the system. Thus each move waited for a full redraw, and during a scene redraw the pointer stood still. Now the pointer of the system shows the picture of the game.

## Content

- Cause (VERIFIED in the source): `mouse_interaction` returned `Hidden`, and `build_overlay` drew `Interface\\Cursor\\Point`. The overlay reached the screen only with a completed frame.
- Fix: `iced-winit-patched` replaces the hidden pointer with a picture. iced 0.14 has no custom pointer, and winit makes one only in its event loop, so the patch adds one control message. The library gives the picture as layers; the window composes it only when it changes.
- Not a fix: a faster redraw. The pointer would still depend on the frame time.
- UNKNOWN: the behavior on the GPU and Wayland compositor of the user.

## Sources

- [the pointer](../../specs/cursor-overlay.md): rules, limits of each system, gaps.
- `iced-winit-patched/README.md`: source and difference of the patch.

## See Also

- [[rendering-pipeline]]: what a frame draws.
