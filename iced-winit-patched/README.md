# iced_winit 0.14.0, modified

Source: `iced_winit` 0.14.0 of crates.io (checksum `8b7dbedc47562d1de3b9707d939f678b88c382004b7ab5a18f7a7dd723162d75`). `git log -- iced-winit-patched` has the unmodified copy as its first commit.

Difference:

- `src/pointer.rs` (new): `set_picture` sets a picture that a window shows while a widget asks for the hidden pointer.
- `src/lib.rs`: `Control::SetPointer`, because only the event loop can make a custom cursor.
- `src/window.rs`: `update_mouse` sends that control when the pointer changes.

Remove the copy when iced has a custom pointer.
