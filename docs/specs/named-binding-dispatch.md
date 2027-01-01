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

## Commands of the client's binding file

Each client loads the body of every binding in its own file: `Bindings_Standard.xml` (Retail, PTR), `Bindings_Camelot.xml` (Forever), `Bindings_Mists.xml`, `Bindings_Vanilla.xml` (Era, Anniversary) and Wrath `Bindings.xml`. The `Bindings.xml` of an addon loads with the addon.

- [ ] Every body runs on key down, and on key up with `runOnUp`, without a Lua error.
- [ ] A body is compiled when its file loads, in the global environment, also for an addon with `UseSecureEnvironment`; a name of the secure environment is nil there. VERIFIED on Retail 70688 and Mists 70631 (answer 536).
- [ ] `keystate` (`"down"` or `"up"`) is the only parameter of a body, not a global variable (VERIFIED, answer 536).
- [ ] The movement and target commands act on the same state on every client. Pitch keys do not start a movement. `ToggleRun` changes between run and walk speed in `GetUnitSpeed`.
- [ ] The camera commands (views, zoom, `CenterCamera`, `FlipCameraYaw`, `MoveView*`) do nothing: the simulator has no 3D world.

## Panel keys on Mists, Era and Anniversary

- [ ] `TOGGLESPELLBOOK` calls `ToggleSpellBook(BOOKTYPE_SPELL)` and `TOGGLETALENTS` calls `ToggleTalentFrame()`, as the vendor bindings do.
- [ ] Mists `TOGGLEPROFESSIONBOOK` calls `ToggleSpellBook(BOOKTYPE_PROFESSION)`. Wrath, Era and Anniversary have no such binding and do not list it (vendor `Bindings.xml`, `Bindings_Vanilla.xml`).
- [ ] `SetBindingSpell/Item/Macro` and their override forms accept a number and store its `%.14g` text (answer 133).
- [ ] A macro target of digits is a macro index, 1 to 240.
- [ ] A spell or item target of digits is a name, never an ID (INFERRED).

## Tests asserting this spec

- [named_binding_dispatch.rs](../../tests/named_binding_dispatch.rs): Retail
- [binding_bodies.rs](../../tests/binding_bodies.rs): every command of each client
- [classic_named_bindings.rs](../../tests/classic_named_bindings.rs): Mists, Era, Anniversary, full UI
- [keybindings.rs](../../tests/keybindings.rs): the professions binding of each client

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/keybindings_named_actions.rs`: the three actions.
- `src/lua_api/globals/keybindings.rs`: the dispatch of a key.
- `src/loader/xml_file.rs`: the binding bodies.
- `crates/sim-quests/src/lua_api/globals/movement_verbs.rs`, `targeting_verbs.rs`: movement and target commands.
- `crates/sim-loading/src/lua_api/workarounds/permanent/world_camera.rs`: the camera commands.
