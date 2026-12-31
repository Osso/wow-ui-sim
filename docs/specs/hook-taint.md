# Hook taint and error semantics

Retail 12.1.5 clean-room findings F1-F5 (2026-12-16) define how HookScript, hooksecurefunc, and XML inherit chains run callbacks and report errors. See also [hook callback origin](hook-callback-origin.md).

## What it must do

- [x] HookScript chains per level: call the previous handler unprotected so its error propagates and stops everything, then call the new hook protected so its error goes to the normal error handler and outer levels continue.
- [ ] The entry keeps the [stored source](script-taint-source.md) of the original script. A tagged addon Lua hook runs under its own tag. Any other hook, also a C function, runs under the source that called `HookScript`, or under the source left by the original if that was secure. Restore after each hook; for a hook with closure taint this is INFERRED on Retail and Mists and UNKNOWN on PTR and Forever (request 81, follow-up). VERIFIED instructions on Retail, PTR, Mists and Forever; INFERRED on the other clients.
- [ ] `HookScript` without an existing script stores the hook as `SetScript` does: `GetScript` returns the hook itself. The return value stays `true`. The plain store is VERIFIED on Retail, PTR, Mists (request 80) and Forever (request 89), INFERRED on the other clients.
- [x] `hooksecurefunc` has no taint barrier and never reads the original's tag: its hook runs under caller taint, or its own tag for a tagged addon closure, and the simulator restores caller taint after the call. For a hook with closure taint this is INFERRED on Retail (request 81, follow-up).
- [ ] `hooksecurefunc` puts a new native function in the place of the original for each hook (VERIFIED, answer 593, Retail, PTR, Forever and Mists; INFERRED the other clients). It calls the original first; an error of the original goes to the caller. A hook without its own tag runs under the source of its installer, or under the source left by the original if the installer was secure. The hook runs protected, in the same closure and through the same invoker as a `HookScript` hook (VERIFIED Retail, answers C3 and F2). `OnEvent` handlers use this invoker too (VERIFIED, answer 80 Q5), so an error of the hook goes to the error handler (INFERRED).
- [x] XML `inherit="prepend"` runs the inherited handler first; `inherit="append"` runs the new handler first. Both build one chained function that dispatch runs under the [stored source](script-taint-source.md) of its entry, through a single outer protected call so the first error skips the rest. `GetScript` returns that chained function.
- [x] `GetScript` after `HookScript` on an existing script returns the composite; calling it runs the original first and then the hooks in installation order.
- [x] The simulator per-addon taint notes describe closure stamping, VM frame installation, and declaration-scoped template scripts, not per-dispatch `setobjecttaint` calls.

## How it works

- [HookScript composite](../wiki/systems/taint-system.md): `src/lua_api/frame/methods/text_attribute_event/events/script_binding_args.rs` builds a fixed Rust closure with the previous handler, new hook, frame id, and layout flag. `forbidden_aspects::hook_component_allowed` gates each component. The previous handler is called directly; hook errors are caught and reported through `call_error_handler_state`.
- [Hook taint scope](../wiki/systems/taint-system.md): `src/lua_api/taint.rs` identifies a tagged Lua closure. `src/lua_api/script_helpers.rs` saves active stack taints, installs the hook tag, the hooker or the post-original source on the call frame, runs the hook through the protected Lua call path, restores the saved taints, and reports only hook errors. The tagged-closure predicate accepts only `Closure::Lua`, so C hooks take the untagged branch.
- `hooksecurefunc` (`src/lua_api/env_init/shared_bootstrap.lua`) stores the untagged native closure of `src/lua_api/env_init/hooked_function.rs` under `securecall`; the closure calls the hook as the HookScript composite does.
- XML chains: `src/loader/helpers.rs` and `src/lua_api/globals/create_frame/template_chain/builders.rs` use the registry `__wow_chain_scripts` builder from `src/lua_api/env_init/registry.rs` and `script_helpers::build_chained_script_handler`. The resulting untagged Rust closure calls its two handlers directly in order. Engine dispatch supplies the single outer protected call. The closure keeps declaration-origin addon eligibility in an upvalue for the forbidden-aspect gate without stamping execution taint; `loader_env::apply_loading_scoped_fenv_state` applies scoped environments only to Lua closures so Lua parts keep them while the Rust adapter installs.
- No runtime taint barrier exists for `hooksecurefunc`; HookScript scopes taint only around its protected hook call.

## UNKNOWN (not modeled)

- Normal-dispatch metadata depth for tagged originals; tagged addon originals install their own tag iff depth is nonzero, otherwise inherit caller source.
- Whether the closure tag field (closure+8) equals the HookScript registration metadata tag.
- Prepare-time TValue install behavior in the composite hook call.

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/events/script_binding_args.rs` — HookScript composite and component gating.
- `src/lua_api/script_helpers.rs` — protected scoped hook call, taint restore, chained XML handler builder.
- `src/lua_api/taint.rs` — tagged Lua closure lookup and active stack taint helpers.
- `src/lua_api/frame/methods/forbidden_aspects.rs` — per-component forbidden-aspect gate.
- `src/lua_api/env_init/shared_bootstrap.lua` — checks and store of hooksecurefunc.
- `src/lua_api/env_init/hooked_function.rs` — the replacement function.
- `src/lua_api/env_init/registry.rs` — `__wow_chain_scripts` registry builder.
- `src/loader/helpers.rs`, `src/lua_api/globals/create_frame/template_chain/builders.rs` — XML inherit chain installation.
- `AGENTS.md` — current per-addon taint stamping description.

## Tests asserting this spec

- `tests/hook_script.rs` — hook error reporting and outer continuation, original error stop, tagged/untagged hook taint and restore, hooksecurefunc caller/own/original tag rules, XML prepend/append chain taint and first-error stop.
- `tests/script_taint_source.rs` — source of the hooker, kept source of the original, and `HookScript` without a script.

## Known gaps (current cycle)

- [ ] The source left by the original does not reach a hook that secure code installed. INFERRED on Retail (request 81, follow-up): the closure taint of the original stays the current source in the composite until the whole script ends; taint that the original acquired stays too (request 80). The simulator keeps both on the call frame of the original and drops them when it returns, so the hook runs under the source of the entry. Visible effect: Blizzard code installs a function that an addon created, or an original that reads an addon value, and Blizzard code hooks the script. `issecure()` is then true in the hook, and what the hook writes is not tainted; the client gives the addon as source. A hook that an addon installed is not affected.
- [ ] The taint of a C hook has no dedicated test; it shares the untagged branch of `tagged_lua_closure_taint` with untagged Lua hooks.

## Out of scope

Changing rilua, vendor Lua, `securecall` policy, HookScript binding-type slots other than normal, or other callback boundaries.
