# Frame attribute name

`Frame:GetAttribute` reads an attribute by name or by prefix, name, and suffix.

## What it must do

**Native evidence: VERIFIED (clean-room 2026-12-20 item 21 and item 21 follow-up, Retail 70688 and Wowforever 70707).**

- [ ] The prefixed lookup needs exactly three arguments after the receiver and a string or number as the second one, the name. All other calls read only the first argument after the receiver. There is no extra-argument error (VERIFIED on Retail, PTR, Forever and Mists, clean room 426).
- [ ] Prefix and suffix: a string stays, a number becomes text, all other types count as empty. The first existing attribute wins: `prefix..name..suffix`, `"*"..name..suffix`, `prefix..name.."*"`, `"*"..name.."*"`, `name`. A stored `false` is returned (VERIFIED, clean room 426; for types other than nil, boolean and table: INFERRED).
- [x] The one-name lookup accepts a string or number. An omitted or invalid name on a valid frame raises `Arguments: ("name")` followed by a literal newline and `No Lua Taint`, or `Lua Taint: <source>` when the call is tainted. There is no method prefix.
- [ ] Names are compared without regard to ASCII case: two spellings are one attribute (VERIFIED on Retail, PTR, Forever and Mists, clean room 426). This applies to all readers and writers of the attribute map, also to those in Rust and to XML attributes (INFERRED for the native readers).
- [ ] `OnAttributeChanged` gets the name of the current call in lower case (ASCII), always as a string. It runs for each write, also for an equal value and for nil. `SetAttributeNoHandler`, `ClearAttribute`, `ClearAttributes` and XML attributes do not run it (VERIFIED on Retail, PTR, Forever and Mists, clean room 430).
- [ ] Only a script gets the change: a plain field `frame.OnAttributeChanged` is never called (VERIFIED on Retail, Forever and Mists, clean room 472; INFERRED on the other clients).
- [ ] `SetAttribute` and `SetAttributeNoHandler` treat an absent value as nil. Stock code makes such calls (`Blizzard_ClassTrial.lua:187`). The value is stored before the handler runs, so `GetAttribute` in the handler gives the new value, also `false` (VERIFIED on the same clients, clean room 431).
- [ ] A caller that may not change a protected frame gets no argument error: nothing is stored and no handler runs (VERIFIED, clean room 431). The call returns no values and sends [`ADDON_ACTION_BLOCKED`](protected-frame-state.md). `ClearAttribute` tests its argument first (VERIFIED, clean room 432).
- [ ] `SetAttribute` and `SetAttributeNoHandler` convert a number as the name to text (`%.14g`). A missing, nil, boolean or table name raises `Arguments: ("name", value)` with the taint line of `GetAttribute`; nothing is stored and no handler runs (VERIFIED, clean room 430; for `SetAttributeNoHandler` INFERRED from the shared code).
- [ ] `ClearAttribute` and `ExecuteAttribute` convert a number in the same way. For another type, `ClearAttribute` raises `bad argument #1 to 'ClearAttribute' (Usage: local cleared = self:ClearAttribute(attributeName))`, and `ExecuteAttribute` raises `Arguments: ("name" [, ...])` with the taint line (VERIFIED, clean room 431).

## How it works

- [Lua API](../lua-api.md#attributebackdrop-methods)

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/attributes.rs`: attribute lookup and name validation.
- `crates/sim-base/src/widget/frame_attributes.rs`: the attribute map and the one function that makes its keys.
- `src/lua_api/taint.rs`: shared formatting for runtime errors with a taint suffix.

## Tests asserting this spec

- `tests/protected_attribute_enforcement.rs`: exact arity selection; prefix, name and suffix types; omitted and invalid names with and without taint; distinct numeric keys; two spellings of one name; the name that the handler gets; the errors for a bad name; an absent value; a refused write.
- `tests/blizzard_calendar_loads.rs`, `tests/classic_calendar_panel.rs`: the original panel manager reads the `yOffset` of the calendar.
- `tests/wowless_uiobjects.rs`: wildcard lookup with explicit nil prefix or suffix.

## Known gaps (current cycle)

- [ ] Non-UTF-8 Lua strings pass the one-name type check, but the simulator cannot store them as attribute names. A lookup returns `nil` because the attribute map uses UTF-8 keys. Native round-trip behavior for these keys is **UNVERIFIED**.
- [ ] The client cuts a joined name at about 255 bytes (VERIFIED on Retail, INFERRED on PTR, Forever and Mists, clean room 426). The simulator does not cut it.

## Out of scope

Native error formatting for invalid receivers is **UNKNOWN**.
