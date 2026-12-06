# Inventory slot namespace

## Contract

- VERIFIED: Retail and Forever declare separate `C_PaperDollInfo.GetInventorySlotInfo` (string name, three returns) and `GetInventorySlotInfoForInvSlot` (numeric INVSLOT, four returns).
- INFERRED: For a unique numeric ID in the existing slot catalog, return its ID, icon file ID, existing false `checkRelic` and the slot-name key. Unknown or ambiguous IDs return no values. The name-based lookup keeps its prior three-value shape, including bag aliases.
- UNKNOWN: exact native casing, invalid-input policy and numeric mapping where the legacy catalog assigns the same number to bag and profession slots. The simulator does not choose an arbitrary name for a collision.
- Other profiles retain their existing publication policy.

## Evidence and tests

VERIFIED: Forever `Blizzard_APIDocumentationGenerated/PaperDollInfoDocumentation.lua:182–198` and Retail `:173–189` declare the numeric input and four returns. Forever `Blizzard_UIPanels_Game/Blizzard_UIPanels_Game.toc:52–60` selects `Camelot/PaperDollFrame.lua:2255–2272`; the hover calls `ItemUtil.DisplayEquipSlotTooltip`. `Blizzard_FrameXMLUtil/Blizzard_FrameXMLUtil.toc:25–26` selects `ItemUtil.lua:448–483`, which uppercases the returned slot name to obtain its localization. Retail `ItemUtil.lua:379–405` uses the same numeric lookup.

`tests/wowforever_inventory_slots.rs` exercises the original paper doll hover for empty head and neck, the original OnLoad for Head, MainHand and Ammo, and the distinct namespace return contracts. `tests/forever_visible_ui_16.rs` also exercises the Retail `ItemUtil` query for head and neck. Native capitalization, collision precedence and relic behavior are not established by these tests.
