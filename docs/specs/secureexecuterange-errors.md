# secureexecuterange errors

The client reports the Lua errors of `secureexecuterange` callbacks. Vendor callback registries dispatch most internal events through it.

- [ ] A failing entry is reported once, on the path of `securecallfunction`: `lua-errors` records it, then the error handler receives it.
- [ ] The entries after a failing one still run.
- [ ] A failing error handler does not stop the traversal.

Native details (handler context, taint, traversal under mutation) are UNKNOWN: clean-room request 97.

Tests: `tests/security_api.rs`; rilua `stdlib::taint`.
