# Override bindings

`SetOverrideBinding(owner, isPriority, key, action)` and its `Click`, `Spell`, `Item` and `Macro` forms bind a key over the normal binding, for one owner frame. The rules below are VERIFIED on Retail 70688 and Mists 70631 (clean-room answers 127 and 128) unless marked INFERRED.

## What it must do

- [ ] `ClearOverrideBindings(owner)` removes only the overrides of that owner. The override of another owner, or the normal binding, then works again.
- [ ] For one key, a priority override wins over a normal override.
- [ ] Between equal priorities, the last one set wins.
- [ ] An owner has at most one override for a key. A new one replaces it; a nil or empty action removes it, with either `isPriority` value.
- [ ] Key dispatch and `GetBindingAction(key, true)` use the winning override only. An override hides the normal binding of its chord also when its command cannot run, for example a `CLICK` of a missing button.
- [ ] `GetBindingKey(command)` reads the normal bindings only: it never reports an override key, and it still reports a key that an override masks (VERIFIED, answer 185; INFERRED on PTR, Forever, Era, Anniversary and Wrath). So the hotkey text of an action button shows the normal key, also under an override or vehicle binding.
- [ ] `GetBindingAction(key)` returns the normal binding, or `""`. Only the boolean `true` as second argument includes overrides.
- [ ] `C_KeyBindings.GetBindingByKey` includes overrides (UNKNOWN natively).
- [ ] The override functions and `ClearOverrideBindings` do not fire `UPDATE_BINDINGS`, so a handler of that event can rewrite its overrides. No later event follows (INFERRED).

- [ ] ReloadUI removes all overrides before the new addons load (VERIFIED on Retail and Mists, answer 182). It forgets the releases of held keys, and saved normal bindings stay; an unsaved change is lost (INFERRED, [ReloadUI](reload-ui.md)).
- [ ] No override function returns a value.

## Mouse look overrides

Clean-room answer 549, VERIFIED on Retail, Forever and Mists unless marked. Wrath is UNKNOWN and does not have the function.

- [ ] `SetMouselookOverrideBinding(key, command)` stores one command for the key, with or without active mouse look. nil or an omitted command removes it.
- [ ] The key is a string or a number; another value gives `Usage: SetMouselookOverrideBinding("key", "binding" or nil)`. The call returns no value and fires no event.
- [ ] A tainted caller in combat is refused (INFERRED), as for `SetOverrideBinding`.
- [ ] While mouse look is active, the command wins over each other binding of the key. Without mouse look it does nothing (INFERRED). `GetBindingAction` does not report it (INFERRED).

## Undeclared commands

A command is declared when a binding file declares it. `SPELL`, `ITEM`, `MACRO` and `CLICK` actions and the simulator actions need no declaration. The rules are VERIFIED on Retail and Mists (answer 182) unless marked INFERRED; they are INFERRED on PTR, Forever, Era and Anniversary. Wrath is UNKNOWN and treats each command as declared.

- [ ] `SetOverrideBinding` stores an undeclared command. `GetBindingAction(key, true)` returns `""` and `GetBindingAction(key)` returns the normal binding.
- [ ] While that override wins, its chord runs nothing, also not the normal binding under it. The lookup goes on with the chord that has fewer modifiers (VERIFIED, answer 185): with the override on `SHIFT-X` and a binding on `X`, the command of `X` runs. With the override on `X` and nothing on `SHIFT-X`, nothing runs, and the input goes on as an unbound key does.

## Tests asserting this spec

- [override_bindings.rs](../../tests/override_bindings.rs)
- [classic-binding-bodies.md](classic-binding-bodies.md) has the `SetBinding` rules.

## Implementation inventory

- `crates/sim-base/src/lua_api/sim_substates/mod.rs`: `OverrideBinding` and the winner rule.
- `src/lua_api/globals/keybindings.rs`: the Lua functions.
