# Wrath item socketing panel

## What it must do

- [ ] `Blizzard_ItemSocketingUI` loads, opens and closes without a Lua error.
- [ ] `SocketInventoryItem` opens the panel for an equipped item with sockets; `SocketContainerItem` for a bag item with catalog sockets (gems come from its [link](item-attachments.md)). Socket types and gems come from the same model as `C_ItemSocketInfo`; the prismatic socket reads "Socket".
- [ ] `ClickSocketButton` proposes a gem held from a bag and clears the cursor; the gem never left its slot. `AcceptSockets` writes it into the item and uses up one gem. `CloseSocketInfo` drops proposals. INFERRED: event order.
- [ ] `Frame:SetBackdrop(info or nil)` replaces or removes the frame backdrop on Wrath. VERIFIED consumer: `Blizzard_ItemSocketingUI.xml:273`, `FrameXML/LootFrame.lua:347`.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/real/wrath_item_socketing.rs`, `crates/sim-items/src/c_api/container_socketing.rs`, `crates/sim-items/src/c_api/gem_socketing.rs` (shared with Mists, Era and Anniversary)
- `crates/sim-loading/src/wrath/backdrop.rs`, `src/wrath/frame_methods.rs`

## Tests asserting this spec

- `tests/classic_item_socketing_panel.rs`

## Known gaps

- [ ] The item dataset has no Wrath-era socket data: only items with a catalog socket type open.
- [ ] Meta sockets accept any gem, and `gemMatchesSocket` and socket bonuses are not modeled.
- [ ] Gems without an item record have no icon.
- [ ] Backdrop textures are not drawn ([backdrops](wrath-backdrop.md)).
