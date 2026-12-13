# strsplittable

Status: implemented simulator model over the Rust `strsplit` splitter.
Authority: secure-publication CSV (`_G.strsplittable`, INFERRED row,
Retail 12.1.5.70688). No pinned declaration in
`Blizzard_APIDocumentationGenerated` and no decomp answer.

## What it must do

- [x] `strsplittable(delimiter, input [, limit])` publishes one table
      holding the `strsplit` pieces in order.
- [x] `limit` passes through to `strsplit` semantics: a maximum piece
      count; the last piece keeps the unsplit remainder. Limit 2 on
      `"x,y,z"` yields `{"x", "y,z"}`.
- [x] Unconvertible delimiter/input publishes an empty table, not nil
      (INFERRED from the base Lua producer `{ strsplit(...) }`, where
      `strsplit` publishes a single nil piece; the table shape is the
      function's contract).
- [x] Publication is every profile: the Rust global registers beside
      `strsplit` in `register_utility_globals`
      (`src/lua_api/globals/utility_system_spell/mod.rs`). The two
      temporary Lua copies (`formatting_utility_defaults.rs`,
      `compat_overrides.rs`) are deleted.

## Evidence labels

- Retail registration: INFERRED (secure-publication CSV row).
- Consumer: UNKNOWN — no call site found in the Retail or Forever
  Blizzard caches; this replacement is justified by the audit contract
  (a documented name served only by temporary Lua), not by a selected
  consumer.
- Limit semantics: VERIFIED for the sibling `strsplit` splitter;
  INFERRED identical for `strsplittable` (base Lua pass-through).

## Tests asserting this spec

`tests/keep_models_87.rs::strsplittable_returns_piece_table_with_limit`.
