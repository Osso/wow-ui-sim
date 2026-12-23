# secureexecuterange errors

The client reports the Lua errors of `secureexecuterange` callbacks as warnings (VERIFIED for Retail, Forever and Mists, clean-room request 97). Vendor callback registries dispatch most internal events through it.

- [ ] A failing entry does not call the error handler. Its error and the stack after the unwind are queued (limit 100) and arrive as `LUA_WARNING`, text `<err>\n|cffffd200Stack:|r\n<stack>`.
- [ ] The entries after a failing one still run. The traversal is live, as with `next`.
- [ ] Each entry runs with the caller's taint plus the taint of its table slot.
- [ ] Wrong arguments raise `Usage: secureexecuterange(table, callback)` (INFERRED outside Mists).
- [ ] `lua-errors` lists these messages with `"warning": true` and exits with a failure.

## Taint of entries

A tainted caller reached the callback before this change. The new behaviour: an entry that tainted code wrote taints its one call. Addons write into these vendor lists: `CallbackRegistry.lua:181,204,213`, `Blizzard_SettingsRegistrar.lua:17`, `Blizzard_MapCanvas.lua` (data providers, pins), `EditModeManager.lua` (registered system frames), `ScrollingMessageFrame.lua:173`, `ChatFrameUtil.lua:811` (slash commands), `EventUtil.lua:62`, `SecureTypes.lua:74,197`. UNVERIFIED: whether one of these calls reaches protected code.

## Known gap

rilua has no taint tags on stack values, so tags of the arguments (key, value, function, extra arguments) do not taint a call.


Tests: `tests/security_api.rs`; rilua `stdlib::taint`.
