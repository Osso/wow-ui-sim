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

- [ ] ReloadUI removes all overrides and forgets the releases of held keys. Normal bindings stay (INFERRED).

## Tests asserting this spec

- [override_bindings.rs](../../tests/override_bindings.rs)

## Implementation inventory

- `src/lua_api/sim_substates/mod.rs`: `OverrideBinding` and the winner rule.
- `src/lua_api/globals/keybindings.rs`: the Lua functions.
