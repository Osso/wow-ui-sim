# Text color codes

Retail and Forever `ColorUtilDocumentation.lua:91,107,124` declare the three color text functions. Their selected `Blizzard_SharedXMLBase/Color.lua:57–77` callers expose the formatting. INFERRED: preserve the former simulator Lua implementation on normalized colors.

## What it must do

- [ ] Generate lowercase ARGB color code with opaque alpha and truncation of normalized RGB channels.
- [ ] Prefix supplied text with the color markup and suffix with the reset markup, using either an RGB color or a supplied code.

## Implementation inventory

- `src/c_api/color_conversions.rs`: RGB-to-code and wrapping functions.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: selected ColorMixin and wrappers with two distinct inputs.

## Out of scope

- Exact native handling of malformed or secret color values.
