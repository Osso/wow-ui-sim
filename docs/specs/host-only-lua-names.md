# Lua names that only the host has

No client has a `debug` table or a name for the secure environment, in `_G` or in the secure environment: VERIFIED on Retail, PTR, Forever and Mists (answer 374), INFERRED on the other profiles. `debugstack` and `debuglocals` are native and stay.

## What it must do

- [ ] After the startup of the Lua state, neither environment has `debug`, `__secureenv`, a name that starts with `__`, or a name of the simulator. The documented commands `A_Admin` and `A_Print` are the exceptions.
- [ ] The simulator keeps its own functions and tables, `debug` and the secure environment in the Lua registry.
- [ ] Code of the host (`--exec-lua`, the Lua console, `env.exec`, `env.eval`, tests) has `debug` and `__secureenv` as locals of its chunk. The line numbers of the chunk do not change.
- [ ] Files of an addon, XML scripts and `loadstring` chunks do not have the two names.

## How it works

- `src/lua_api/env_init/mod.rs::hide_host_tables` removes the two names after the bootstrap.
- `src/lua_api/env_rilua.rs::host_source` declares the locals of a host chunk.
- `crates/sim-base/src/loader/helpers.rs::XML_HELPER_LOCALS`: a generated XML chunk gets the registry as the local `__wow_registry`. The text of a script is compiled apart and does not see it.

## Tests

- `tests/runtime_bootstrap_boundaries.rs::no_simulator_name_is_a_global`
- `tests/secureenv_isolation.rs`
