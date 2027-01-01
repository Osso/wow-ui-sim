# Class color data

`C_ClassColor.GetClassColor` supplies class colors to the stock `RAID_CLASS_COLORS` initializer and global `GetClassColor` helper.

## What it must do

- [x] VERIFIED base data: select 15 Retail rows and nine Forever rows, using the exact `ChrClasses` RGB bytes. The paired `ClassColors.tsv` files are projections of the committed profile `ChrClasses.csv` columns Filename, ClassColorR, ClassColorG and ClassColorB.
- [x] INFERRED: the documented `MayReturnNothing` result applies to missing names, and lookup is case-insensitive to accommodate the stock uppercase ADVENTURER request. The actual native missing-record return and input case matching are UNKNOWN.
- [x] VERIFIED matched-record byte rule: optional tint replaces each channel with `(base * tint + 255) / 256` using integer division; alpha is 255. INFERRED: normalized tint input is rounded to the nearest byte.
- [x] INFERRED publication from the verified packed channel arithmetic: Retail 70688 multiplies each byte by the binary32 reciprocal of 255; Forever 70707 divides in binary32. Widen the result only after that operation. The full native class-color return path is UNKNOWN.
- [x] VERIFIED stock helper: cache miss returns `1, 1, 1, "ffffffff"`; cache hits return the stored channels and hex string. The namespaced API has no white fallback.

## How it works

- [Lua API](../lua-api.md)

## Implementation inventory

- `crates/sim-combat/src/c_api/c_class_color.rs`: selected data and Lua projection.
- Both `Blizzard_APIDocumentationGenerated/ClassColorDocumentation.lua:11-24` declarations specify optional tint and a possible empty result.
- Both `Blizzard_SharedXML/ClassColors.lua:1-29` and `ColorUtil.lua:66-78` are stock cache consumers.

## Tests asserting this spec

- `tests/panel_harness_runtime.rs`: original cached helper, membership, missing class and tinted query.

## Known gaps

- UNKNOWN: native arbitrary tint input conversion, native miss result and exact case matching.
- INFERRED: other profiles use Retail base colors as scenario inputs; no native parity claim.
