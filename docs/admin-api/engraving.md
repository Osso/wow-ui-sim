# A_Admin: engraving runes

Mists, Era and Anniversary. Contract: [spec](../specs/classic-engraving-runes.md).

| Function | Effect |
|---|---|
| `A_Admin.SetEngravingEnabled(enabled)` | Sets `C_Engraving.IsEngravingEnabled`. The stock UI offers the window only when true. |
| `A_Admin.SetEngravingRune(rune)` | Adds a rune, or replaces the one with the same `skillLineAbilityID`. |
| `A_Admin.ClearEngravingRunes()` | Empties the catalog. |

`rune` needs every field: `skillLineAbilityID`, `itemEnchantmentID`, `name`, `iconTexture`, `equipmentSlot` (an `InventoryType`), `level`, `learnedAbilitySpellIDs` (array), `known`, `equipped`. A missing or wrong field is an error.

```lua
A_Admin.SetEngravingEnabled(true)
A_Admin.SetEngravingRune({
    skillLineAbilityID = 41001, itemEnchantmentID = 42002, name = "My test rune",
    iconTexture = 134400, equipmentSlot = 5, level = 1, -- chest
    learnedAbilitySpellIDs = {}, known = true, equipped = false,
})
```
