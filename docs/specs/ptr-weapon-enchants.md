# PTR weapon enchant snapshots

PTR publishes `C_Item.GetWeaponEnchantInfo` from the existing per-slot supplied weapon enchant state. The pinned PTR `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua:1141-1154` declares the query and `ItemConstantsDocumentation.lua:819-828` declares its slots. `Blizzard_BuffFrame/BuffFrame.lua:763-766` consumes it during `WEAPON_ENCHANT_CHANGED` updates. Retail has no matching pinned declaration and does not publish this query. Forever retains its existing publication.

Empty slots are simulator scenario defaults, not claims about native state. Supplied charges and remaining time must appear in the BuffFrame enchant entry after the event.

## Classic buff buttons

`CancelItemTempEnchantment(slot)` (main hand 1, off hand 2, ranged 3) is a global on Wrath, Mists, Era and Anniversary: both Classic captures have it, and the stock buff buttons (`BuffFrame.lua`) and the `cancelaura` secure action call it. It removes the temporary enchants of that slot and keeps permanent ones. VERIFIED (Mists, clean-room answer 531): the call itself sends no event. INFERRED: `WEAPON_ENCHANT_CHANGED` comes with a later update, also after `C_PaperDollInfo.CancelTemporaryEnchantment`.

- `tests/classic_request_windows.rs`: right click on the enchant button of the stock buff frame.
- `tests/wrath_weapon_enchants.rs`: the same with the buttons of 3.3.5.
