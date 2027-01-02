# PTR Lua string extensions

Five PTR-only string methods provide byte-oriented matching and one-sided trimming in `crates/sim-system/src/lua_api/globals/real/string_extensions.rs`. The pinned [12.1.5 register](../../data/project/patch-api/sources/12.1.5-register.json) records their signatures; [Lua API architecture](../lua-api.md) describes registration.

## What it must do

The byte-set, case-sensitive, literal-matching semantics below are **simulator assumptions requested for this implementation**, not independently observed native behavior. The register establishes two required `stringView` matching arguments and one boolean return; trims accept `str` plus `characters` with default ` \r\n\t` and return one `stringView`.

- [x] PTR publishes `string.contains`, `startswith`, `endswith`, `ltrim`, and `rtrim`; earlier retail omits them.
- [x] Matching operates literally and case-sensitively on arbitrary bytes. Empty needles match, including empty inputs; nonempty needles do not match empty inputs.
- [x] Trimming removes only consecutive bytes belonging to the supplied byte set from the selected edge; the opposite edge remains unchanged. Empty sets remove nothing.
- [x] Omitted trim characters use exactly space, carriage return, line feed, and tab, not vertical tab or form feed.
- [x] NUL and invalid UTF-8 survive matching and trimming unchanged; no text decoding or Lua pattern expansion occurs.
- [x] Keep the [two-sided `string.trim` contract](string-trim.md) separate from the one-sided PTR helpers.
- **VERIFIED (clean-room item 7, Retail 70688 / Forever 70707):** `string.split`, `strsplit`, `string.join`, `strjoin` and `strsplittable` are C entries. **WOWLESS-ONLY / UNKNOWN:** This does not establish the simulator's argument and error details or cross-name closure identity.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/string_extensions.rs`: native byte-oriented operations.
- `src/lua_api/globals/real/mod.rs`: PTR module gate.
- `src/lua_api/globals/register.rs`: PTR registration into the existing string library.
- `src/loader/tests/wow_api_globals/mod.rs`: grouped test wiring.

## Tests asserting this spec

- `src/loader/tests/wow_api_globals/patch_12_1_5_string_extensions.rs`: matching, trimming, binary preservation, legacy behavior, and profile publication.

## Known gaps (current cycle)

- [ ] Confirm modeled byte-set, case, literal, and empty-needle semantics against native PTR observations.
- [ ] Explicit nil currently uses the omitted trim default; this simulator convention lacks focused/native proof.
- [ ] Validate the pinned `AllowedWhenUntainted` security contract independently.

## Out of scope

- Unicode character boundaries, normalization, or locale matching: this model deliberately processes bytes.
- Native coercion, invalid-input errors, secret/taint/protected/forbidden behavior, and string-view identity/lifetime: signatures and ordinary tests do not establish these contracts. Nonstrings produce explicit simulator errors rather than guessed coercions.
- Changes to existing trim/global methods or audit-manifest credit: separate work.
