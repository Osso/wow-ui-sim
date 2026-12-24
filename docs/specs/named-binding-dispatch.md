# Spell, item and macro bindings

A key bound to `SPELL <name>`, `ITEM <item>` or `MACRO <name or index>` runs that target. `SetBindingSpell/Item/Macro`, their override forms and `SetBinding` make these actions.

## What it must do

- [ ] Key down casts the spell, uses the item or runs the macro (INFERRED). Key up does nothing.
- [ ] A spell runs through `CastSpellByName`. An item runs through `C_Item.UseItemByName`, or the global `UseItemByName` on the classic profiles. A macro body from `GetMacroInfo` runs through `C_Macro.RunMacroText`.
- [ ] A missing macro runs nothing.

## Tests asserting this spec

- [named_binding_dispatch.rs](../../tests/named_binding_dispatch.rs)

## Implementation inventory

- `src/lua_api/globals/keybindings_named_actions.rs`: the three actions.
