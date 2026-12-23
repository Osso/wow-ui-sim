# Mists reforging

Client: Mists. Consumer: `Blizzard_ReforgingUI`. Only the Mists `UIParent` registers `FORGE_MASTER_OPENED`, so Era and Anniversary never open it.

- `A_Admin.SetReforgeItemStat(itemID, statID, value)` supplies a secondary stat: Spirit 6, Dodge 13, Parry 14, Hit 31, Critical Strike 32, Haste 36, Expertise 37, Mastery 49.
- `A_Admin.OpenReforge()` fires `FORGE_MASTER_OPENED`. `C_Reforge.CloseReforge` empties the slot and fires `FORGE_MASTER_CLOSED`.
- The slot takes a bag or equipped item with supplied stats from the cursor.
- VERIFIED: reforge IDs 113-168 and their 40% multiplier are `ItemReforge` 5.5.4.71089.
- VERIFIED: the fee is the item's vendor sell price, at least 1 gold, and 10 gold when the sell price is 0.
- VERIFIED: the moved amount is truncated.
- VERIFIED: `GetReforgeItemInfo` returns index -1 for an unreforged item; option indices start at 0.
- EMULATED: without an item in the slot, `GetReforgeItemInfo` returns no values.
- INFERRED: the options are the rows, in row order, whose source stat the item has and whose destination stat it lacks. An index is a position in that list; `GetNumReforgeOptions` counts it.
- INFERRED: restoring is free.

## Not modeled

A reforge changes no item stat outside `C_Reforge`: tooltips and character stats keep the base values.
