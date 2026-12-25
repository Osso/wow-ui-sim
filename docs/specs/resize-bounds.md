# Resize bounds

`Frame:SetResizeBounds(minWidth, minHeight, maxWidth?, maxHeight?)` limits a mouse resize. `Frame:GetResizeBounds()` returns the four numbers.

## What it must do

- [ ] `GetResizeBounds` returns 0 for a maximum that is not set, never nil. VERIFIED for Retail, PTR, Mists, Era and Anniversary: the default in the wowless product data, and the stock Retail API documentation says that the values are never nil. INFERRED for Wrath, which has no wowless product.
- [ ] In a mouse resize, a maximum of 0 is "no limit" for that axis (INFERRED for all clients).

## Tests asserting this spec

- `tests/widget_methods.rs`: returned values.
- `crates/sim-gui/src/iced_app/mouse_drag_scaled_tests.rs`: maximum in a mouse resize.
