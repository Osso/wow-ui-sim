# String trimming

`string.trim` trims leading and trailing bytes from a character set. The pinned 12.0.0 register and generated `StringUtilDocumentation.lua` describe space, CR, LF, and tab as the default. Current Retail, PTR, and Forever `LuaStringExtensionsDocumentation.lua` also require a string input and specify a literal byte set; see the [12.0.0 audit](../wiki/investigations/patch-12-0-0-api-audit.md).

## What it must do

- [x] Omitted characters trim space/CR/LF/tab only; VT/FF stop trimming and remain intact.
- [x] Preserve interior bytes, including whitespace; handle empty and all-default-whitespace strings.
- [x] Preserve existing explicit `nil` default behavior and global `strtrim` alias behavior as simulator compatibility, not independently established native contracts.
- [x] Explicit `xy` removes only those edge bytes; an empty character set leaves the string unchanged.
- [x] Return exactly one string for the tested default, nil, custom, and empty cases.
- [ ] On Retail, PTR, and Forever, an omitted or nil input raises an error. Custom trim bytes, including Lua pattern characters and NUL, are literal.

## How it works

- [12.0.0 API audit](../wiki/investigations/patch-12-0-0-api-audit.md)

## Implementation inventory

- `src/lua_api/globals/real/string_extensions.rs`: checked byte trimming on current Retail, PTR, and Forever.
- `src/lua_api/env_init/shared_bootstrap.lua`: public alias and legacy implementation.

## Tests asserting this spec

- `tests/utility_api.rs`: five focused `test_string_trim_*` cases plus the existing alias control. Test commit `a3ce6850b` reports RED 4/6 overall: both VT/FF boundaries fail; remaining controls pass. Runtime `0d648ebde` reaches development GREEN 6/6. Independent bounded PASS at `1c3cc302d`: unchanged retail 12.0.0 GREEN 6/6 reused by exact hash; retail 12.0.5 and 12.0.7 freshly pass 6/6 each. Fmt/check/default build/startup `[]`, validator, and readability pass; warnings are existing 6/1/profile and none on default commands. Ledger: `/tmp/verify-string-trim-ledger.json`.

## Known gaps (current cycle)

- [ ] Exact native coercion and diagnostic text, older-profile availability, and lifecycle behavior remain unverified.

## Out of scope

- Secret/security handling and native conformance claims: deferred by the broad audit scope.
- Unrelated string helpers and VM behavior.
