# Text color codes

VERIFIED: Retail, PTR and Forever `ColorUtilDocumentation.lua:91,107,124`, and Era, Anniversary and Mists `ColorUtilDocumentation.lua:87,102,118` declare the three text color functions. The selected Mists `Blizzard_SharedXMLBase.toc:32` loads `Color.lua`, which calls the functions at lines 57–77. `c_api::color_conversions` registers GenerateTextColorCode/WrapTextInColor/WrapTextInColorCode and the four HSV/HSL/RGB conversions on Retail, PTR, Forever, Mists, Era and Anniversary. The conversions use degrees and limit each argument: VERIFIED on Retail, PTR, Forever and Mists; INFERRED on Era; an assumption on Anniversary. Wrath has no ColorUtilDocumentation declaration or cache consumer, so `C_ColorUtil` stays absent there. The pre-load `CreateColor` factory uses the single modeled producer `c_api::color_conversions::color_code` internally on every profile through a bootstrap-captured Lua local; the temporary global is removed before the secure-env snapshot, without publishing `C_ColorUtil` on profiles that do not declare it. Native Wrath empty-color formatting is UNKNOWN. INFERRED: preserve the former simulator Lua implementation on normalized colors.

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
- `src/lua_api/workarounds/temporary/color_defaults.rs`: preload factory formatting/equality with two distinct RGB triples and unequal cases, `false` alpha normalization, empty-`CreateColor()` producer hex (not asserted on Wrath, whose native empty-color formatting is UNKNOWN), capability-gated GetHSL, Wrath equality omission, profile-selected `Color.lua` factory tests, and profile-gated `C_ColorUtil` presence required by `installs_color_defaults` outside Wrath. `retire98f_preload_formatter_global_is_removed` checks the temporary formatter global is absent from `_G` and `__secureenv` while early `CreateColor(...):GenerateHexColor()` still matches the producer.

## Preservation checks

- `retire98c_arena_cc_default_returns_zero_values` and `installs_pvp_defaults_without_replacing_state_backed_methods` verify existing fallback defaults. They are preservation checks, not RED proofs against their producers.

## Out of scope

- Exact native handling of malformed or secret color values.
