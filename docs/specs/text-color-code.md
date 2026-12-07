# Text color codes

VERIFIED: Retail and Forever `ColorUtilDocumentation.lua:91,107,124` and Mists `ColorUtilDocumentation.lua:87,102,118` declare the three text color functions. The selected Mists `Blizzard_SharedXMLBase.toc:32` loads `Color.lua`, which calls the functions at lines 57–77. INFERRED: preserve the former simulator Lua implementation on normalized colors.

## What it must do

- [ ] Generate lowercase ARGB color code with opaque alpha and truncation of normalized RGB channels.
- [ ] Prefix supplied text with the color markup and suffix with the reset markup, using either an RGB color or a supplied code.

## Implementation inventory

- `src/c_api/color_conversions.rs`: RGB-to-code and wrapping functions.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: selected Retail and Forever ColorMixin and wrappers with two distinct inputs.
- `tests/patch_5_5_0_publication_sweep.rs`: selected Mists ColorMixin and wrappers with two distinct inputs.

## Out of scope

- Exact native handling of malformed or secret color values.
