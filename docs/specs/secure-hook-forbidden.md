# `setsecurehookforbidden` and the checks of `hooksecurefunc`

VERIFIED on Retail, PTR, Forever and Mists (answer 375 b1-b8) unless a line says more. INFERRED on Era and Anniversary. On Wrath the checks of `hooksecurefunc` are INFERRED: public error reports of addons on 7.3, 3.4.2, 10.x and Mists Classic have the text `hooksecurefunc(): X is not a function`; no report from 3.3.5a was found. On Wrath `setsecurehookforbidden` is absent (3.3.5a predates it).

## What it must do

- [ ] `setsecurehookforbidden(function)` takes a Lua or a native function, returns nothing and marks that function object. It is in `_G` only.
- [ ] Another type raises `Usage: setsecurehookforbidden(function)`. After that check, a tainted caller gets `setsecurehookforbidden(): cannot call from a tainted context`.
- [ ] `hooksecurefunc` checks in this order, in the global and in the table form, for secure and for tainted callers:
  1. bad arguments: `Usage: hooksecurefunc([table,] "function", hookfunc)`;
  2. the value is not a function: `hooksecurefunc(): NAME is not a function`;
  3. the function has the mark: `hooksecurefunc(): NAME is forbidden for hooking`.
- [ ] The mark belongs to the function object, not to the name: a new function in the same slot has none, and a hook that exists stays (INFERRED).
- [ ] The mark does not keep the function alive (simulator requirement).
- [ ] Simulator policy: `hooksecurefunc(C_AddOns, "LoadAddOn", hook)` passes the checks and installs nothing.

Native code marks some API functions itself; which ones is UNKNOWN, so the simulator marks none.

## How it works

- `crates/sim-system/src/lua_api/globals/security/hook_forbidden.rs` sets the mark.
- `crates/sim-system/src/lua_api/env_init/shared_bootstrap.lua` has the weak set of marks, `crates/sim-system/src/lua_api/globals/security/hooksecurefunc.rs` has `hooksecurefunc`. See also [hook taint](hook-taint.md).

## Tests

`tests/secure_hook_forbidden.rs`; `tests/sandbox_dangerous_globals.rs` for both environments.
