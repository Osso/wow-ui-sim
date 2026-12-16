# Edit Mode cache defaults retirement (lane retire-workarounds-100 / -100b)

Retires `src/lua_api/workarounds/temporary/edit_mode_cache_defaults.rs` (Lua shim, deleted) in
favour of the Rust model in `src/c_api/c_edit_mode_cache.rs`, corrected to the clean-room native
shape (handoff/retire-workarounds-100/cleanroom-answer.md and
handoff/retire-workarounds-100b/cleanroom-answer.md, EM1–EM3; builds Retail 12.1.5 70688,
Forever 1.60.1 70707, PTR 12.1.7 70493 (no byte evidence), Mists 5.5.4). See
[edit-mode-layout-selection.md](edit-mode-layout-selection.md),
[ptr-edit-mode-declarations.md](ptr-edit-mode-declarations.md) and
[forever-edit-mode-enums.md](forever-edit-mode-enums.md).

## Inventory of every former shim item

The shim defined six `C_EditMode` functions when `rawget(C_EditMode, "GetAccountSettings") == nil`.
It served PTR + Mists/Wrath/Era/Anniversary only (Retail/Forever already used the Rust model).

| # | Item | Disposition |
|---|------|-------------|
| 1 | `GetAccountSettings` | Rust model; defaults corrected (below) |
| 2 | `GetLayouts` | Rust model; deep copies (VERIFIED Q7) |
| 3 | `SaveLayouts` | Rust model; drops preset rows (VERIFIED Q6) — shim stored verbatim |
| 4 | `SetActiveLayout` | Rust model; type error raises, out-of-range silent no-op (VERIFIED Q10) |
| 5 | `SetAccountSetting` | Rust model; type error raises; unknown setting creates (INFERRED Q10) |
| 6 | `__LoadCache` | **Deleted.** No native Lua API exists (VERIFIED Q1). Loading is host-side via `c_edit_mode_cache::load_caches` |
| 7 | Account-cache decode | Rewritten to EM1/EM2/EM3 grammar (below) |
| 8 | Character-cache selection | Five slots (VERIFIED Q3); zero-based spec slot selects; fallback slot 4; `-1` reads 0; reset rules per profile (below) |
| 9 | Preferred-layout override | **Deleted.** No native parameter exists (VERIFIED Q4) |
| 10 | Default account settings | Corrected (below) |

Related surface: `IsValidLayoutName`, `OnLayoutAdded`/`OnLayoutDeleted`,
`ConvertLayoutInfoToString`/`ConvertStringToLayoutInfo`, `OnEditModeExit` (now a modeled no-op;
native side-effects UNKNOWN) are registered on Retail/PTR/Forever/Mists (VERIFIED Q8).
`GetEditModeDefaultLayout` is registered on Forever/PTR only. Era/Anniversary declare the 11
cache members in their shipped `EditModeManagerDocumentation.lua` and keep base shim behaviour
(PRESERVATION; no native byte evidence, Q9). Wrath is UNKNOWN and keeps base behaviour (the
same five cache members, no `__LoadCache`; PRESERVATION).

## Native cache grammar (EM1–EM3; PTR bytes UNKNOWN)

- Account cache: token0 = version (abort if > 2, before committing settings); token1 =
  account setting count, then that many values. Layouts have no count prefix; reading stops at
  the NUL terminator (bytes after NUL are ignored).
- Layout header: `<numericField> <name> <systemCount>` for v2; legacy (< 2) is
  `<len> <name> <numericField> <systemCount>` with the byte-counted name (length 1..=50).
  The numeric field is not exposed to Lua (VERIFIED EM2); Retail consumes an optional second
  int when != -1; Forever reads token1 as a type, consumes an optional second int only when
  type >= 4 (row spec byte = low byte if <= 1 else 0), and rejects type > 5.
- System row token order (VERIFIED EM1/EM3, both builds):
  - t1 int → `system`; t2 optional int → `systemIndex` (+1; absent/-1 → nil);
    t3 → `isInDefaultPosition`.
  - Retail: t4 point byte, t5 relativePoint byte, t6 relativeTo string, t7/t8 offsetX/offsetY;
    v2 secondary int: `-1` → anchorInfo2 nil and no anchor tokens consumed; otherwise a
    4-token secondary block (int, string, float, float) fills anchorInfo2 only; then one
    settings string.
  - Forever: t4 int → `anchorInfo.point`, t5 string → `anchorInfo.relativeTo`,
    t6/t7 floats → offsets; type >= 5 reads a secondary int (and a 4-token block when != -1)
    into anchorInfo2; final token is the settings string. `anchorInfo.relativePoint` has no
    verified store (INFERRED zero); the model keeps the point name and labels it UNKNOWN.
  - `-1` continuation: skips anchor reads and merges its settings into the previous entry
    (VERIFIED Q2). The exact remaining prefix tokens are INFERRED.
- Settings: digit = byte − 35 (bytes 35..=127); radix-93 most-significant-first on a repeated
  setting; pair (setting, value); setting == −1 means previous value += 90 × chunk.
  Out-of-range digit bytes are dropped (native rejection UNKNOWN).
- Character cache: exactly five integer tokens, no count token, stopping at NUL; slot
  `specIdx` (zero-based, converted from the one-based player spec) selects (fallback 4).
  Missing/`-1` reads active 0. Reset rules: Retail resets a slot to 0 iff slot >= 2 and
  slot − 2 >= customCount (literal 2, VERIFIED EM2); Forever keeps a selected custom row iff
  its spec byte matches the spec slot, else spec 1 falls back to 2 (preferred fallback for
  other specs is UNKNOWN and modeled as keep) (VERIFIED EM2); PTR keeps the preset-derived
  `>` reset (bytes UNKNOWN).
- `SetActiveLayout` accepts the combined 1-based range `0..=presets + customCount`; an equal
  current index is a silent no-op (VERIFIED Q10/EM2). The native per-profile rejection
  boundary for the last custom row is UNKNOWN; the range rule is required by the accepted
  first-custom (PTR/Forever index 4) and two-custom (Retail index 4) cases.
- `GetLayouts` returns kind-1 (Account) rows first, followed by kind-2 (Character) rows only
  when game rule 14 is active (VERIFIED Q4; native flag source UNKNOWN; the model accepts
  either the id-keyed or name-keyed rule row).

## Defaults (VERIFIED Q5, 70688 seed)

Non-zero account-setting defaults are exactly ids {1:100, 2:1, 22:1, 28:1, 30:1, 31:1, 32:1};
every other id is 0. Ids derive from shipped sequential `Enum.EditModeAccountSetting`
(0=ShowGrid, 1=GridSpacing, 2=SettingsExpanded, 22=EnableSnap,
28=ShowCooldownViewer, 29=ShowPersonalResourceDisplay, 30=ShowEncounterEvents,
31=ShowDamageMeter, 32=ShowExternalDefensives); the name mapping itself is INFERRED. Unset
`activeLayout` is 0 (VERIFIED Q7). Defaults are seeded from the profile's own enum rows (so
PTR/Forever ids 36 and 37 exist on both cached and uncached paths); the cache overwrites
supplied ids.

## What it must do

- [x] Register the 11 cache members from `src/c_api/c_edit_mode_cache.rs` on Retail, PTR,
      Forever and Mists, and preserve the base five members on Era/Anniversary/Wrath.
- [x] Delete the Lua shim file, its mod/caller lines, `__LoadCache`, and the
      `WOW_SIM_EDIT_MODE_LAYOUT` / ServerSnapshot layout-name override plumbing.
- [x] Load caches host-side (`load_caches`); warn on truncated caches; initialize the preset
      count even when both files are absent.
- [x] Register `GetEditModeDefaultLayout` on Forever/PTR (modeled value 0; native inputs
      UNKNOWN) and `OnEditModeExit` as a modeled no-op on the four profiles.
- [x] Manager preload maps the unset raw active 0 to the first preset so the original
      New Layout dialog opens on an empty cache; the raw getter still returns 0.

## Implementation inventory

- `src/c_api/c_edit_mode_cache.rs` — modeled state, host loader, decoder, defaults, validation.
- `src/c_api/c_edit_mode_cache/additions.rs` — `OnLayoutAdded`/`OnLayoutDeleted` (deleting the
  active row selects preset 1; PRESERVATION of base shim behaviour).
- `src/c_api/c_edit_mode.rs` — `GetEditModeDefaultLayout` (Forever/PTR gate).
- `src/c_api/registration.rs` — profile gates. `src/saved_variables.rs` — host load + warning.
- `src/lua_api/workarounds/editmode/setup_layout_info.lua` — unset-sentinel remap on the
  manager's copy.

## Tests asserting this spec

- `tests/edit_mode_api/cache.rs` — direct API behaviour, host-load decode, defaults, radix-93,
  NUL stop, legacy length + numeric field, version guard, integer slots, no-cache presets,
  equal-index no-op, live spec reselect, kind-2 bucket rule, −1 merge, invalid digits.
- `tests/edit_mode_cache_startup.rs` — file-cache import through real startup (Retail/PTR/Forever),
  empty-cache New Layout dialog, original consumer switch without a test-side update.
- `tests/edit_mode_bootstrap_boundaries.rs` — shim strings absent from runtime/shared bootstrap
  and `__LoadCache` absent at runtime.

## Known gaps

- [ ] `Enum.EditModePresetLayoutsMeta.NumValues` per build is read from the shipped enum
      (Retail 2, PTR/Forever 3); the pre-enum fallback matches those values.
- [ ] Per-layout numeric field meaning is UNKNOWN (Q2/EM2). It is parsed and kept internal
      only; `layoutIndex` is not exposed.
- [ ] Id→name mapping for account settings is INFERRED from the shipped sequential enum.
- [ ] Per-profile default seeds beyond 70688 are UNKNOWN; the 70688 seed applies to all four.
- [ ] `GetLayouts` kind-2 bucket flag source (game rule 14) is UNKNOWN.
- [ ] `GetEditModeDefaultLayout` inputs (flag byte, manager byte) are UNKNOWN.
- [ ] `OnEditModeExit` native side-effects beyond callability are UNKNOWN.
- [ ] `systemId == -1` continuation prefix token shape is INFERRED; the settings merge is
      VERIFIED.
- [ ] Forever `anchorInfo.relativePoint` source is UNKNOWN (INFERRED zero).
- [ ] PTR byte grammar is UNKNOWN (no decompilation); PTR keeps the preset-derived model.
- [ ] Era/Anniversary/Wrath native `C_EditMode` presence is UNKNOWN (Q9); base behaviour kept
      as PRESERVATION.

## Out of scope

- Vendor Lua changes; native share-codec grammar.
