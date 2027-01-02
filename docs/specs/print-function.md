# `print` in both Lua environments

No client has a native `print` in `_G` or in the secure environment: VERIFIED on Retail, PTR, Forever and Mists (answer 375 c2), INFERRED on Era and Anniversary, UNKNOWN on Wrath. `Blizzard_PrintHandler/Blizzard_PrintHandler.lua` defines it in Lua, with `tostringall`, `setprinthandler` and `getprinthandler`. The file is identical in the six stock caches (VERIFIED).

## What it must do

- [ ] The simulator has its own `print` in `_G` only. It is there for the time before the stock file and for runs without that file, and it writes to stderr and to the console of the GUI. The stock file replaces it.
- [ ] Before the stock file is loaded for the secure environment, `print` is nil there (INFERRED, answer 375 c4).
- [ ] An ordinary addon that a secure addon depends on is loaded for the secure environment too (VERIFIED on Retail, PTR, Forever and Mists). `Blizzard_SharedXML` depends on `Blizzard_PrintHandler`, so secure code gets a second copy of `print`.
- [ ] The secure copy has its own print handler: `setprinthandler` in `_G` does not change it (INFERRED).
- [ ] The default handler of the stock file adds the text to `DEFAULT_CHAT_FRAME`. If that name is nil in the secure environment, a secure `print` is silent. Whether the client has the frame there is UNKNOWN; the simulator adds nothing for it.
- [ ] `--exec-lua` and the tests keep an output: `A_Print` always writes to stderr, and `lua-errors` gives its script a `print` that writes to stdout.
- [ ] Wrath keeps the simulator `print` in both environments.

## How it works

- `src/lua_api/globals/compat_overrides.rs`: the simulator `print` and `A_Print`.
- `crates/sim-loading/src/lua_api/workarounds/temporary/secure_env_global_snapshot.rs`: the copy of `_G` leaves `print` out. Retail and Forever have no such copy.
- `src/loader/addon.rs`: Retail loads all dependencies again, Forever replays the dependency closure, the other clients replay a fixed list with `Blizzard_PrintHandler`.

## Tests

- `tests/secure_print.rs`: nil before the stock file, a separate stock function after it, a separate handler.
- `tests/sandbox_dangerous_globals.rs`: no copy of `_G` brings `print` into the secure environment.
