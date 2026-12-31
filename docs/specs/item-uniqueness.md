# Item uniqueness

## What it must do

- Every client but Wrath: `C_Item.GetItemUniqueness(itemInfo)` consults the item’s ItemSparse uniqueness flag and limit category.
- A present item with flag `524288` selects the inferred success result. Otherwise, a nonzero category and an existing ItemLimitCategory record are required. A missing item, zero category or missing category record returns zero values.
- The inferred success result is two numeric zero values. Required invalid arguments raise an error.
- [ ] Every client but Wrath: `C_Item.GetItemUniquenessByID(itemInfo)` gives `isUnique, limitCategoryName, limitCategoryCount, limitCategoryID`. VERIFIED (clean-room 508-A): this order, and that the flag and the category are independent. INFERRED: the count is `ItemLimitCategory.Quantity` without player conditions; an unknown item gives nothing.
- [ ] Retail, PTR and Forever: `C_Item.GetFirstTriggeredSpellForItem(itemID, quality)`: VERIFIED (508-A) the first nonzero spell of an effect of one type, else nil. INFERRED: trigger type 9, which each item with an effect in the equipable spell slots has.
- [ ] Retail, PTR and Forever: `C_Item.GetItemLearnTransmogSet(itemInfo)`: VERIFIED (508-A) the set comes from the item effects, else nil. INFERRED: a spell of the item has the effect 255 (learn transmog set).
- [ ] Retail, PTR and Forever: `C_Item.GetDelvePreviewItemLink(itemID, context)`: VERIFIED (508-A) a link that the client builds for item and context. UNKNOWN: the bonus lists of a context; the link has none.

## Best-guess basis

Retail `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua:1016` declares two numeric returns and `MayReturnNothing`. WM36 and its follow-up for retail 12.1.5/70688 establish the lookup decisions and caller initialization. The normal-success `(0, 0)` pair is inferred; fragment publication is emulated, not observed on a live client. `tools/gen_item_rules.py` makes the data of each client from ItemSparse, ItemLimitCategory and SpellEffect. The classic clients have their own rows; Anniversary uses those of Era. Wrath has the table for its tooltip only (`docs/specs/tooltip-item-detail-rows.md`).

## Known gaps

- The success pair is inferred from bounded native control flow and emulated fragments, not full protected-client execution. Dynamic item modifiers, player context and load completion remain unverified.

## Tests asserting this spec

- `tests/item_uniqueness_api.rs`
