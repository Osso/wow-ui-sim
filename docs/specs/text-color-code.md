# Text color codes

VERIFIED: Retail, PTR and Forever `ColorUtilDocumentation.lua:91,107,124`, and Era, Anniversary and Mists `ColorUtilDocumentation.lua:87,102,118` declare the three text color functions. The selected Mists `Blizzard_SharedXMLBase.toc:32` loads `Color.lua`, which calls the functions at lines 57–77. `c_api::color_conversions` registers GenerateTextColorCode/WrapTextInColor/WrapTextInColorCode on Retail, PTR, Forever, Mists, Era and Anniversary; Era/Anniversary keep their Lua conversion payload. INFERRED: preserve the former simulator Lua implementation on normalized colors.

## What it must do

- [x] Generate lowercase ARGB color code with literal `ff` alpha (VERIFIED, 70688/70707); normalized RGB truncation remains INFERRED.
- [x] Prefix supplied text with the color markup and suffix with the reset markup, using either an RGB color or a supplied code.
- [x] Pass the supplied code through unchanged, including mixed case and any existing markup opener (VERIFIED formatter operands, 70688/70707). The formatter adds its own opener and reset. Public malformed-input acceptance and rendering remain UNKNOWN.

## Implementation inventory

- `src/c_api/color_conversions.rs`: RGB-to-code and wrapping functions.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: selected Retail and Forever ColorMixin and wrappers with two distinct inputs.
- `tests/patch_5_5_0_publication_sweep.rs`: selected Mists ColorMixin and wrappers with two distinct inputs.
- `tests/ptr_startup_color_difficulty.rs`: PTR `GenerateTextColorCode`/`WrapTextInColor`/`WrapTextInColorCode` with two distinct colors and strings.
- `src/lua_api/workarounds/temporary/color_defaults.rs`: preload factory formatting/equality, capability-gated GetHSL, and profile-selected `Color.lua` factory tests.

## Out of scope

- Exact native handling of malformed or secret color values.
