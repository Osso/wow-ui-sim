# Wrath item socketing panel

## What it must do

- [ ] `Blizzard_ItemSocketingUI` loads, opens and closes without a Lua error.
- [ ] `Frame:SetBackdrop(info or nil)` replaces or removes the frame backdrop on Wrath. VERIFIED consumer: `Blizzard_ItemSocketingUI.xml:273`, `FrameXML/LootFrame.lua:347`.

## Implementation inventory

- `src/wrath/backdrop.rs`, `src/wrath/frame_methods.rs`

## Tests asserting this spec

- `tests/classic_item_socketing_panel.rs`

## Known gaps

- [ ] No socketing model: `GetNumSockets`, `GetSocket*`, `ClickSocketButton`, `AcceptSockets` and `SocketInventoryItem` are not registered, so no item can be socketed and the Socket button fails.
- [ ] Backdrop textures are not drawn, and `GetBackdrop` is not registered.
