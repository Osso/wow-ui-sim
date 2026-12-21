# Frame attribute name

`Frame:GetAttribute` reads an attribute by name or by prefix, name, and suffix.

## What it must do

**Native evidence: VERIFIED (clean-room 2026-12-20 item 21 and item 21 follow-up, Retail 70688 and Wowforever 70707).**

- [x] Exactly three arguments after the receiver use the prefixed lookup. All other counts read only the first argument after the receiver. There is no extra-argument error.
- [x] The one-name lookup accepts a string or number. An omitted or invalid name on a valid frame raises `Arguments: ("name")` followed by a literal newline and `No Lua Taint`, or `Lua Taint: <source>` when the call is tainted. There is no method prefix.

## How it works

- [Lua API](../lua-api.md#attributebackdrop-methods)

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/attributes.rs`: attribute lookup and name validation.
- `src/lua_api/taint.rs`: shared formatting for runtime errors with a taint suffix.

## Tests asserting this spec

- `tests/protected_attribute_enforcement.rs`: exact arity selection; omitted and invalid names with and without taint; distinct numeric keys.
- `tests/wowless_uiobjects.rs`: wildcard lookup with explicit nil prefix or suffix.

## Known gaps (current cycle)

- [ ] Non-UTF-8 Lua strings pass the one-name type check, but the simulator cannot store them as attribute names. A lookup returns `nil` because the attribute map uses UTF-8 keys. Native round-trip behavior for these keys is **UNVERIFIED**.

## Out of scope

The existing prefixed lookup rules and validation stay unchanged. Native error formatting for invalid arguments in that branch and for invalid receivers is **UNKNOWN**.
