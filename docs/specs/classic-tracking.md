# Classic minimap tracking

Minimap tracking on Wrath, Mists, Era and Anniversary. Source: `src/c_api/classic_tracking.rs`, `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/tracking.rs`.

## What it must do

### Rows

- [ ] A row is a tracking spell that the client has and that the player knows. There are no placeholder rows.
- [ ] The list of tracking spells is authored in one place, from the spell tables `data/blizzard/spellbook/{era,wrath,mists}.tsv`: they have no aura type column.
- [ ] At most one spell is active. A spell that the player no longer knows is not active.
- [ ] A cast of a tracking spell that the player knows makes it active.
- [ ] A change of the active spell sends `MINIMAP_UPDATE_TRACKING`.
- [ ] `UnlearnSpell`, or a class or level change that removes the active spell, turns tracking off and sends the event one time. The tracking stays off when the player learns the spell again (INFERRED).

### API

- [ ] `GetTrackingTexture()` returns the icon of the active spell: a file ID, or on Wrath a path, as its other textures. The stock Wrath button shines only when the icon changes. Without an active spell it returns nil (Mists, Era, Anniversary) or `Interface\Minimap\Tracking\None` (Wrath) (INFERRED).
- [ ] Wrath: `GetNumTrackingTypes()`, `GetTrackingInfo(index)` returns `name, texture, active, "spell"`, `SetTracking(index)` activates a row and `SetTracking(nil)` turns tracking off.
- [ ] Mists, Era, Anniversary: `C_Minimap.GetNumTrackingTypes`, `GetTrackingInfo`, `SetTracking(index, on)`, `ClearAllTracking` and `CancelTrackingBuff` use the same rows. `GetTrackingInfo` gives `subType = -1` (INFERRED).

### Tooltips

All rules here are INFERRED from the stock minimap code.

- [ ] Wrath `GameTooltip:SetTracking()` shows the active spell. Without one it shows `MINIMAP_TRACKING_TOOLTIP_NONE`.
- [ ] Era, Anniversary `GameTooltip:SetTrackingSpell()` shows the active spell. Without one it keeps the old content.

## Tests asserting this spec

- `tests/classic_tracking.rs` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/tracking.rs` (Wrath)

## Known gaps (current cycle)

- [ ] Town services (bankers, trainers, innkeepers and the others) have no rows. The simulator has no data for them.
- [ ] Find Herbs, Find Minerals and Find Fish are not in the spell tables, so they have no rows.
- [ ] `C_Minimap.GetTrackingFilter` has no row data.
