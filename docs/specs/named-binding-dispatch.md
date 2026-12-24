# Spell, item and macro bindings

A key bound to `SPELL <name>`, `ITEM <item>` or `MACRO <name or index>` runs that target. `SetBindingSpell/Item/Macro`, their override forms and `SetBinding` make these actions.

## What it must do

- [ ] Key up casts the spell, uses the item or runs the macro. Key down is handled and runs nothing. No CVar changes this (VERIFIED on Retail 70688 and Mists 70631, clean-room answer 128).
- [ ] A macro that a key starts gets `"LeftButton"` as its mouse button.
- [ ] The target is the one bound at key down (INFERRED).
- [ ] A spell runs through `CastSpellByName`.
- [ ] An item runs through `C_Item.UseItemByName`; Wrath has only the global `UseItemByName`. Mists, Era and Anniversary declare the member (vendor `ItemDocumentation.lua`); their behavior is that of Retail (INFERRED).
- [ ] A macro runs through `RunMacro(reference, "LeftButton")`, as the `macro` action of a secure button does (vendor `SecureTemplates.lua`).
- [ ] A missing item and a deleted macro do nothing and raise no error.

## Panel keys on Mists, Era and Anniversary

These clients load no vendor binding body, so the simulator's action table runs.

- [ ] `TOGGLESPELLBOOK` calls `ToggleSpellBook(BOOKTYPE_SPELL)` and `TOGGLETALENTS` calls `ToggleTalentFrame()`, as the vendor bindings do.
- [ ] Mists `TOGGLEPROFESSIONBOOK` calls `ToggleSpellBook(BOOKTYPE_PROFESSION)`. Wrath, Era and Anniversary have no such binding and do not list it (vendor `Bindings.xml`, `Bindings_Vanilla.xml`).
- [ ] `SetBindingSpell/Item/Macro` and their override forms accept a number and store its `%.14g` text (answer 133).
- [ ] A macro target of digits is a macro index, 1 to 240.
- [ ] A spell or item target of digits is a name, never an ID (INFERRED).

## Tests asserting this spec

- [named_binding_dispatch.rs](../../tests/named_binding_dispatch.rs): Retail
- [classic_named_bindings.rs](../../tests/classic_named_bindings.rs): Mists, Era, Anniversary, full UI
- [keybindings.rs](../../tests/keybindings.rs): the professions binding of each client

## Implementation inventory

- `src/lua_api/globals/keybindings_named_actions.rs`: the three actions.
- `src/lua_api/globals/keybindings.rs`: the panel keys.
