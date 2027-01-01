# Text color codes

VERIFIED: Retail, PTR and Forever `ColorUtilDocumentation.lua:91,107,124`, and Era, Anniversary and Mists `ColorUtilDocumentation.lua:87,102,118` declare the three text color functions. The selected Mists `Blizzard_SharedXMLBase.toc:32` loads `Color.lua`, which calls the functions at lines 57–77. `c_api::color_conversions` registers GenerateTextColorCode/WrapTextInColor/WrapTextInColorCode and the four HSV/HSL/RGB conversions on Retail, PTR, Forever, Mists, Era and Anniversary. The conversions use degrees and limit each argument: VERIFIED on Retail, PTR, Forever and Mists; INFERRED on Era; an assumption on Anniversary. Wrath has no ColorUtilDocumentation declaration or cache consumer, so `C_ColorUtil` stays absent there. INFERRED: the functions keep the former simulator Lua result on normalized colors. VERIFIED (clean-room Q5): there is no native `CreateColor`; the stock `Color.lua` (or the Wrath FrameXML) defines it. A native function returns a table with the channels and, when `ColorMixin` is loaded, its members.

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
- `src/c_api/color_conversions.rs::text_color_functions_truncate_channels_and_wrap_text`: two distinct colors, a supplied code and an empty text.

## Out of scope

- Exact native handling of malformed or secret color values.
