# Override bindings

`SetOverrideBinding(owner, isPriority, key, action)` and its `Click`, `Spell`, `Item` and `Macro` forms bind a key over the normal binding, for one owner frame. The rules below are VERIFIED on Retail 70688 and Mists 70631 (clean-room answers 127 and 128) unless marked INFERRED.

## What it must do

- [ ] `ClearOverrideBindings(owner)` removes only the overrides of that owner. The override of another owner, or the normal binding, then works again.
- [ ] For one key, a priority override wins over a normal override.
- [ ] Between equal priorities, the last one set wins.
- [ ] An owner has at most one override for a key. A new one replaces it; a nil or empty action removes it, with either `isPriority` value.
- [ ] Key dispatch, `GetBindingAction(key, true)` and `GetBindingKey` use the winning override only (`GetBindingKey`: INFERRED).
- [ ] `GetBindingAction(key)` returns the normal binding, or `""`. Only the boolean `true` as second argument includes overrides.
- [ ] `C_KeyBindings.GetBindingByKey` includes overrides (UNKNOWN natively).
- [ ] The override functions and `ClearOverrideBindings` do not fire `UPDATE_BINDINGS`, so a handler of that event can rewrite its overrides. No later event follows (INFERRED).

- [ ] ReloadUI removes all overrides before the new addons load (VERIFIED on Retail and Mists, answer 182). It forgets the releases of held keys, and saved normal bindings stay; an unsaved change is lost (INFERRED, [ReloadUI](reload-ui.md)).
- [ ] No override function returns a value.

## Undeclared commands

A command is declared when a binding file declares it. `SPELL`, `ITEM`, `MACRO` and `CLICK` actions and the simulator actions need no declaration. The rules are VERIFIED on Retail and Mists (answer 182) unless marked INFERRED; they are INFERRED on PTR, Forever, Era and Anniversary. Wrath is UNKNOWN and treats each command as declared.

- [ ] `SetOverrideBinding` stores an undeclared command. `GetBindingAction(key, true)` returns `""`, `GetBindingAction(key)` returns the normal binding, and `GetBindingKey(command)` does not change.
- [ ] While that override wins, the key runs nothing: not the normal binding, and not the binding of a chord with fewer modifiers (INFERRED). The input goes on as an unbound key does.

## Tests asserting this spec

- [override_bindings.rs](../../tests/override_bindings.rs)
- [classic-binding-bodies.md](classic-binding-bodies.md) has the `SetBinding` rules.

## Implementation inventory

- `src/lua_api/sim_substates/mod.rs`: `OverrideBinding` and the winner rule.
- `src/lua_api/globals/keybindings.rs`: the Lua functions.
