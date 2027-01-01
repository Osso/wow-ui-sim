# Secure attribute delegation

Registered `OnAttributeChanged` scripts on explicitly protected frames provide the dispatch boundary used by unchanged Blizzard `SecureHandlersUpdateFrame`. Implementation lives in `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/attributes.rs`; see [protected-frame enforcement](../protected-frame-enforcement.md).

## What it must do

- [ ] Run registered handlers under their [stored source](script-taint-source.md) on every frame, without inheriting the setter's stack taint; restore the caller's taint afterward.
- [ ] Preserve the callback closure's own addon taint. An addon-supplied handler must not gain permission to mutate protected state in combat.
- [ ] Enforce protected-write restrictions before dispatch; delegate handling cannot rescue a prohibited attribute write.
- [ ] Allow unchanged Blizzard secure-handler execution and wrapping from an out-of-combat addon caller; a subsequent host click must execute the installed restricted wrapper.

## How it works

- [Protected frames](../protected-frame-enforcement.md)
- [Attribute error recovery](../wiki/investigations/attribute-callback-error-recovery.md)

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/attributes.rs` — registered-callback boundary and protected write gate.
- `src/lua_api/script_helpers.rs` — `run_script_entry` saves, replaces and restores the stack taint.

## State snippet ownership

`_onstate-*` snippets run only through the vendor
`SecureHandler_StateOnAttributeChanged` callback, which frames get from
`SecureHandlerStateTemplate`. It dispatches them with `self, stateid, newstate`.
The restricted `self` handle provides `RunAttribute` and frame references in the
managed environment. Plain frames receive only their ordinary attribute
callbacks. The simulator has no snippet dispatch of its own.

## Tests asserting this spec

- `tests/blizzard_restricted_addon_environment_loads.rs` — actual vendor execution/wrapping, host click, caller taint and addon-handler combat denial.
- `tests/protected_attribute_enforcement.rs` — secure/insecure, combat/out-of-combat write controls.
- `tests/secure_attribute_delegate.rs` — existing forbidden-frame delegate behavior.
- `tests/security_state_drivers.rs` — snippets run on the state template and not on a plain protected frame.
- [Forever state dispatch](../../tests/forever_secure_state_dispatch.rs) — restricted
  callback arguments and exactly-once execution after a late tainted template replacement.

## Known gaps (current cycle)

- [ ] Corrected runtime verification pending. Vendor execution and wrapping fail before the fix; the bounded prefork RED completes in 16.1 seconds.

## Out of scope

Vendor changes, making addon closures secure, relaxing combat restrictions, inherited-only protection semantics, and full native security conformance.
