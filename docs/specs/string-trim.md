# String trimming

`string.trim` trims leading and trailing bytes from a character set. Retail 70688 and Forever 70707 publish the C entry (`0x14130de10` / `0x1412cf440`). The simulator uses `crates/sim-system/src/lua_api/globals/real/string_extensions.rs` for the shared modern API surface and keeps the older bootstrap policy for other profiles. **INFERRED (PTR):** The simulator applies the item 7 `string.trim` behavior to PTR; the verdict covers only Retail 70688 and Forever 70707.

## What it must do

- [x] Omitted characters trim space/CR/LF/tab only; VT/FF stop trimming and remain intact.
- [x] Preserve interior bytes, including whitespace; handle empty and all-default-whitespace strings.
- [x] **VERIFIED (clean-room item 7, Retail 70688 / Forever 70707):** `string.trim` is a C entry. Both pinned `Blizzard_SharedXMLBase/Compat.lua` files assign `strtrim = str.trim`, with `str = string`; this is a Lua alias assignment, not a second native registration.
- [x] **VERIFIED (item 7):** Omitted or nil characters use the default set; an explicit empty set retains every byte. Embedded NUL is an ordinary byte. Empty and all-matching inputs return an empty string.
- [x] **VERIFIED (item 7):** Coerce numbers with `%.14g`. Reject missing or invalid required input as argument #1 and an invalid optional argument as #2, with reason `Usage: local trimmed = string.trim(str [, characters])`.
- [x] Explicit `xy` removes only those edge bytes; an empty character set leaves the string unchanged.
- [x] Return exactly one string for the tested default, nil, custom, and empty cases.

## How it works

- [12.0.0 API audit](../wiki/investigations/patch-12-0-0-api-audit.md)

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/string_extensions.rs`: C registration, argument checks, and shared byte trimming.
- `crates/sim-system/src/lua_api/env_init/shared_bootstrap.lua`: compatibility alias and older-profile implementation.

## Tests asserting this spec

- `tests/utility_api.rs`: five focused `test_string_trim_*` cases plus the existing alias control. Test commit `a3ce6850b` reports RED 4/6 overall: both VT/FF boundaries fail; remaining controls pass. Runtime `0d648ebde` reaches development GREEN 6/6. Independent bounded PASS at `1c3cc302d`: unchanged retail 12.0.0 GREEN 6/6 reused by exact hash; retail 12.0.5 and 12.0.7 freshly pass 6/6 each. Fmt/check/default build/startup `[]`, validator, and readability pass; warnings are existing 6/1/profile and none on default commands. Ledger: `/tmp/verify-string-trim-ledger.json`.

## Known gaps (current cycle)

- [ ] **WOWLESS-ONLY / UNKNOWN:** Native `strtrim` availability before the Blizzard Lua assignment, and the profiles outside Retail 70688 and Forever 70707, are not established by item 7.

## Out of scope

- Secret/security handling and native conformance claims: deferred by the broad audit scope.
- Unrelated string helpers and VM behavior.
