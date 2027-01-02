# Toy, container, equipment set, cosmetic and appearance rows of an item tooltip

Keys, colors, types and places are VERIFIED on Retail and Forever by the clean room answer 681-2, if a rule does not say INFERRED. The toy, cosmetic and appearance rows exist on Retail, PTR and Forever only.

## What it must do

- [ ] Toy, in front of the slot row: "Toy" (`TOY_LINK_COLOR`), then `ITEM_TOY_ONUSE` (green). A toy that the player has also gets `ITEM_SPELL_KNOWN`. INFERRED: every item of the toy list has these rows.
- [ ] A row about something that the player already has is red (`ERROR_COLOR`), has the type `UsageRequirement`, `requirementType` 14 and `usable` false.
- [ ] Container: one row in the place of the slot row, `CONTAINER_SLOTS` with the number of slots and the name of the item subclass, for example "16 Slot Bag". INFERRED: its type 0 and its place.
- [ ] Equipment sets: `EQUIPMENT_SETS` with the names, separated by a comma, gold, behind the open hint and in front of the sell price. Only an item that the player has shows it. The names are those of `GetContainerItemEquipmentSetInfo`.
- [ ] Cosmetic: "Cosmetic" (`TRANSMOGRIFY_COLOR`) behind the item level, and `ITEM_COSMETIC_LEARN` (green) in front of the sell price. When the player has the look, `ERR_COSMETIC_KNOWN` follows. An item is cosmetic by its armor subclass or by a supplied flag; `C_Item.IsCosmeticItem` gives the same answer.
- [ ] Appearance, behind the sell price (`CONTEXT_FEEDBACK_COLOR`): the player does not have the look, or he has it from another item. An item without a row in the wardrobe data has no such row. INFERRED: no other condition hides it.

## Gaps

- The header and the name of an applied appearance, and the rows for a locked item, are not shown.

## Tests

`tests/item_collection_rows.rs`
