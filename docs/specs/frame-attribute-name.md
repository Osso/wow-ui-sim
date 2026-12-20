# Frame attribute name

`Frame:GetAttribute(name)` reads an attribute by a single Lua name argument.

## What it must do

- [x] **VERIFIED (clean-room 2026-12-20 item 21, Retail 70688 and Wowforever 70707):** A number is accepted as a name. An invalid single name on a valid frame raises `Arguments: ("name")` followed by a literal newline and `No Lua Taint`, or `Lua Taint: <source>` when the call is tainted. There is no method prefix.

## How it works

- [Lua API](../lua-api.md#attributebackdrop-methods)

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/attributes.rs`: attribute lookup and name validation.
- `src/lua_api/taint.rs`: shared formatting for runtime errors with a taint suffix.

## Tests asserting this spec

- `tests/protected_attribute_enforcement.rs`: invalid names with and without taint; numeric names read distinct stored attributes.

## Known gaps (current cycle)

None for a single name argument.

## Out of scope

Native error formatting for omitted names, wildcard lookup with multiple arguments, and invalid receivers.
