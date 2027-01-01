# `pcallwithenv(f, env, ...)`

A protected call of `f` that uses `env` as the environment of `f` for this call only. VERIFIED on Retail, PTR, Forever and Mists (answers 374 and 375 a1-a8), INFERRED on Era and Anniversary. Wrath 3.3.5a predates it. No stock file of the seven caches calls it.

## What it must do

- [ ] It is in `_G` and in the secure environment. Wrath has it in neither.
- [ ] `f` must be a function and `env` a table. If not, it raises `Usage: local success, ... = pcallwithenv(f, env, [args...])`.
- [ ] The arguments after `env` go to `f`. A success returns `true` and all results; an error returns `false` and the error value, and calls no error handler.
- [ ] A Lua function gets `env` for the call, and its old environment after a success and after an error.
- [ ] The environment is set on the function object: a second call of the same object inside the call uses `env` too. Functions that `f` calls keep their own (INFERRED).
- [ ] A native function is called normally; `env` has no effect.
- [ ] It raises `cannot use pcallwithenv on a function with a protected environment` when the metatable of the current environment of `f` has `__environment`. `env` has no such check.
- [ ] It has no taint check. Called from tainted code, `f` runs tainted (INFERRED).

## How it works

`crates/sim-system/src/lua_api/globals/security/pcall_with_env.rs`. The registration runs before `create_secure_environment`, which copies the name.

## Tests

`tests/pcall_with_env.rs`; `tests/sandbox_dangerous_globals.rs` for both environments.
