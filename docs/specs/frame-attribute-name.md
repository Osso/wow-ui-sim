# Frame attribute name

`Frame:GetAttribute` reads an attribute by name or by prefix, name, and suffix.

## What it must do

**Native evidence: VERIFIED (clean-room 2026-12-20 item 21 and item 21 follow-up, Retail 70688 and Wowforever 70707).**

- [ ] The prefixed lookup needs exactly three arguments after the receiver and a string or number as the second one, the name. All other calls read only the first argument after the receiver. There is no extra-argument error (VERIFIED on Retail, PTR, Forever and Mists, clean room 426).
- [ ] Prefix and suffix: a string stays, a number becomes text, all other types count as empty. The first existing attribute wins: `prefix..name..suffix`, `"*"..name..suffix`, `prefix..name.."*"`, `"*"..name.."*"`, `name`. A stored `false` is returned (VERIFIED, clean room 426; for types other than nil, boolean and table: INFERRED).
- [x] The one-name lookup accepts a string or number. An omitted or invalid name on a valid frame raises `Arguments: ("name")` followed by a literal newline and `No Lua Taint`, or `Lua Taint: <source>` when the call is tainted. There is no method prefix.
- [ ] Names are compared without regard to ASCII case: two spellings are one attribute (VERIFIED on Retail, PTR, Forever and Mists, clean room 426). This applies to all readers and writers of the attribute map, also to those in Rust and to XML attributes (INFERRED for the native readers).

## How it works

- [Lua API](../lua-api.md#attributebackdrop-methods)

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/attributes.rs`: attribute lookup and name validation.
- `src/widget/frame_attributes.rs`: the attribute map and the one function that makes its keys.
- `src/lua_api/taint.rs`: shared formatting for runtime errors with a taint suffix.

## Tests asserting this spec

- `tests/protected_attribute_enforcement.rs`: exact arity selection; prefix, name and suffix types; omitted and invalid names with and without taint; distinct numeric keys; two spellings of one name.
- `tests/blizzard_calendar_loads.rs`, `tests/classic_calendar_panel.rs`: the original panel manager reads the `yOffset` of the calendar.
- `tests/wowless_uiobjects.rs`: wildcard lookup with explicit nil prefix or suffix.

## Known gaps (current cycle)

- [ ] Non-UTF-8 Lua strings pass the one-name type check, but the simulator cannot store them as attribute names. A lookup returns `nil` because the attribute map uses UTF-8 keys. Native round-trip behavior for these keys is **UNVERIFIED**.
- [ ] `OnAttributeChanged` gets the name as the call spells it. The spelling that the client gives is **UNKNOWN**.
- [ ] The client cuts a joined name at about 255 bytes (VERIFIED on Retail, INFERRED on PTR, Forever and Mists, clean room 426). The simulator does not cut it.

## Out of scope

Native error formatting for invalid receivers is **UNKNOWN**.
