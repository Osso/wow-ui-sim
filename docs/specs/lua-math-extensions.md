# Lua math extensions

Retail 12.1.5 adds native functions to the Lua `math` table. The simulator exposes the documented numeric surface used by PTR `Blizzard_SharedXMLBase/MathUtil.lua`.

## What it must do

- [x] Under `retail-12-1-5` or `client-wowforever`, publish `math.clamp`, `isfinite`, `isinf`, `isnan`, `lerp`, `normalize`, `remap`, `round`, `saturate`, `sign`, and `wrap`.
- [x] **VERIFIED (W6 and clean-room item 7, Retail 70688 / Forever 70707):** `clamp` (`0x141307cc0` / `0x1412c9660`) takes three Lua numbers, including infinities and NaN. Missing arguments and numeric strings cause an indexed argument error with reason `Usage: local clampedValue = math.clamp(value, minimum, maximum)`. Inverted bounds return the maximum, on PTR too (INFERRED: wowless client suite). **UNKNOWN:** NaN comparison order.
- **WOWLESS-ONLY:** Item 7 verifies C entry registration for all eleven functions, not the argument-error details for the other ten.
- [x] `round` rounds halfway values away from zero at positive or negative decimal places.
- [ ] `sign` and `wrap` accept numeric text. A value that is no number, NaN and infinity give `must be a finite number - <usage>`; nil gives the usage alone. **VERIFIED** Retail, **INFERRED** PTR and Forever (clean-room answer 350).
- [x] `wrap` uses `[minimum, maximum)` and returns `minimum` when endpoints are equal.
- [ ] Do not publish these extensions to earlier API epochs.

## How it works

- [Lua API](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/math_extensions.rs` — native `math` table functions.
- `src/lua_api/globals/register.rs` — PTR 12.1.5 and Forever registration; Forever does not enable a retail epoch.

## Tests asserting this spec

- `tests/wowless_debug_math.rs` — strict arguments, inverted bounds and nonfinite numbers.
- `patch-tests/patch_12_1/math_extensions.rs` — PTR numeric behavior.
- `tests/wowforever_math.rs` — real Forever `MathUtil.lua` aliases and consumers, all eleven documented primitives, and earlier-profile exclusion. Source: Forever 1.60.1.69913 `LuaMathExtensionsDocumentation.lua`. This proves simulator behavior, not native conformance.

## Known gaps (current cycle)

- [ ] Exact live-client behavior for invalid or degenerate ranges beyond equal-endpoint `wrap` is not captured.

## Out of scope

- Secret-value propagation semantics from the API documentation.
