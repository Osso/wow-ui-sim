# Equipped item query

## What it must do

- [ ] Retail `C_Item.IsEquippedItem(itemInfo)` compares the shared ItemInfo ID with the supplied player equipment records and returns one boolean. Item ID zero does not match.
- [ ] The original secure item action can pass the link returned by `SecureCmdItemParse` and take its already-equipped branch.
- [ ] ItemInfo secret access follows the shared VM restriction.

## Best-guess basis

Retail `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua:1302` declares the ItemInfo argument and boolean return. `Blizzard_FrameXML/SecureTemplates.lua:430` consumes the query. PTR 12.1.7 native evidence in `native-evidence-12.1.7/C_Item.IsEquippedItem.md` shows a context-dependent equality search and emulated boolean publication, but does not identify the compared fields or equipment slots. Comparing supplied equipment item IDs is a simulator best guess, not established native parity. Shared ItemInfo conversion is described in [ItemInfo conversion](item-info-conversion.md).

## Implementation inventory

- `src/c_api/item_spell/c_item.rs`: Retail registration and query.
- `SimState.player.equipped_items`: supplied equipment records.

## Tests asserting this spec

- `tests/item_equipped_consumer.rs` checks the unchanged secure item action with an inventory link and a different supplied equipment state.

## Known gaps

- [ ] Native search eligibility, full slot selection, nested containers, item identity, invalid arguments and unknown-item behavior remain unverified. PTR and other profiles are not implemented by this contract.

- **VERIFIED (clean-room 99):** Retail keeps the carried bags in inventory slots 31–34 and the reagent bag in 35 (native 30–33 and 34, counted from 0). PTR and Forever use the same numbers: 31–34 VERIFIED from the vendor constant, 35 INFERRED. Bag `n` is slot `CONTAINER_BAG_OFFSET + n`; the vendor constant is 30, on Wrath 19. The profession slots before them are 20–30; 29 and 30 are the fishing accessories (`FishingGear0Slot`, `FishingGear1Slot` in the vendor XML), their numbers INFERRED from the native slot masks. Backpack and bank stores are not carried equipped bags. `GetInventorySlotInfo`, `ContainerIDToInventoryID`, bag metadata, shipped equipment and inventory lookups use this shared mapping. Empty profession slots return no equipped item or bag icon. All of them read one constant in `crates/sim-inventory/src/lib.rs`.
- **VERIFIED (pinned Retail consumer):** `Blizzard_MainMenuBarBagButtons/Mainline/MainMenuBarBagButtons.lua:24–25,97–125,153–163` loads bag button identity using PaperDoll and assumes consecutive slot IDs for bag IDs. `Blizzard_Professions/Blizzard_ProfessionsCrafting.xml:245–265` declares separate tool and accessory names; the original PaperDoll hover in `Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua:1761–1769` uses that slot.
