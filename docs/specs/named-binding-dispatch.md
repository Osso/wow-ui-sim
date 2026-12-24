# Spell, item and macro bindings

A key bound to `SPELL <name>`, `ITEM <item>` or `MACRO <name or index>` runs that target. `SetBindingSpell/Item/Macro`, their override forms and `SetBinding` make these actions.

## What it must do

- [ ] Key up casts the spell, uses the item or runs the macro. Key down is handled and runs nothing. No CVar changes this (VERIFIED on Retail 70688 and Mists 70631, clean-room answer 128).
- [ ] A macro that a key starts gets `"LeftButton"` as its mouse button.
- [ ] The target is the one bound at key down (INFERRED).
- [ ] A spell runs through `CastSpellByName`. An item runs through `C_Item.UseItemByName`, or the global `UseItemByName` on the classic profiles. A macro body from `GetMacroInfo` runs through `C_Macro.RunMacroText`.
- [ ] A missing macro runs nothing.
- [ ] `SetBindingSpell/Item/Macro` accept a number and store its decimal text. The override forms take text only (UNKNOWN natively).
- [ ] A macro target of digits is a macro index, 1 to 240.
- [ ] A spell or item target of digits is a name, never an ID (INFERRED).

## Tests asserting this spec

- [named_binding_dispatch.rs](../../tests/named_binding_dispatch.rs)

## Implementation inventory

- `src/lua_api/globals/keybindings_named_actions.rs`: the three actions.
