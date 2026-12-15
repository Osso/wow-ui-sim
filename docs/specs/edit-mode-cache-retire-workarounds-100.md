# Edit Mode cache defaults retirement (lane retire-workarounds-100)

Retires `src/lua_api/workarounds/temporary/edit_mode_cache_defaults.rs` (Lua shim, deleted) in
favour of the Rust model in `src/c_api/c_edit_mode_cache.rs`, corrected to the clean-room native
shape (handoff/retire-workarounds-100/cleanroom-answer.md; builds Retail 70688, Forever 70707,
PTR 12.1.7, Mists 5.5.4). See [edit-mode-layout-selection.md](edit-mode-layout-selection.md),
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
| 7 | Account-cache decode | Rewritten to clean-room grammar (below) |
| 8 | Character-cache selection | Five slots (VERIFIED Q3); spec index selects; fallback slot 4; `-1` reads 0; over-range slot resets to 0 |
| 9 | Preferred-layout override | **Deleted.** No native parameter exists (VERIFIED Q4) |
| 10 | Default account settings | Corrected (below) |

Related surface: `IsValidLayoutName`, `OnLayoutAdded`/`OnLayoutDeleted`,
`ConvertLayoutInfoToString`/`ConvertStringToLayoutInfo`, `OnEditModeExit` (now a modeled no-op;
native side-effects UNKNOWN) are registered on Retail/PTR/Forever/Mists (VERIFIED Q8);
`GetEditModeDefaultLayout` on Forever/PTR only. Era/Anniversary keep base behaviour. Wrath is
UNKNOWN and keeps base behaviour.

## Native cache grammar (VERIFIED Q2/Q3, field names INFERRED)

- Account cache: token0 = version (abort if > 2); token1 = account setting count, then values.
  Layouts have no count prefix; read until the NUL terminator.
  Header: `<numericField> <name> <systemCount>`. The name-length prefix exists only for
  version < 2 (length 1..=50). The numeric field meaning is UNKNOWN — see Known gaps.
- System row token order (fixture-proven): system, systemIndex, isInDefaultPosition, point,
  relativePoint, relativeTo, offsetX, offsetY, secondaryAnchor, settings string.
  Index -1 reads nil on version >= 2, -1 on legacy; other indices store one-based.
- Settings: digit = byte - 35 (bytes 35..127); radix-93 most-significant-first on a repeated
  setting; pair (setting, value); setting == -1 means previous value += 90 * chunk.
- Character cache: exactly five ints, no count token; slot `specIdx` selects (fallback 4);
  missing/`-1` reads active 0; a slot `>= presets` with custom index beyond the saved count
  resets to 0.

## Defaults (VERIFIED Q5, 70688 seed)

Non-zero account-setting defaults are exactly ids {1:100, 2:1, 22:1, 28:1, 30:1, 31:1, 32:1};
every other id is 0. Ids derive from shipped sequential `Enum.EditModeAccountSetting`
(0=ShowGrid, 1=GridSpacing, 2=SettingsExpanded, 22=EnableSnap,
28=ShowPersonalResourceDisplay, 30=ShowEncounterEvents, 31=ShowDamageMeter,
32=ShowExternalDefensives); the name mapping itself is INFERRED. Unset `activeLayout` is 0
(VERIFIED Q7).

## What it must do

- [x] Register the 11 cache members from `src/c_api/c_edit_mode_cache.rs` on Retail, PTR,
      Forever and Mists (compile-gated for Mists). Era/Anniversary/Wrath keep base behaviour.
- [x] Delete the Lua shim file, its mod/caller lines, `__LoadCache`, and the
      `WOW_SIM_EDIT_MODE_LAYOUT` / ServerSnapshot layout-name override plumbing.
- [x] Load caches host-side (`load_caches`); warn on truncated caches.
- [x] Register `GetEditModeDefaultLayout` on Forever/PTR (modeled value 0; native inputs
      UNKNOWN) and `OnEditModeExit` as a modeled no-op on the four profiles.

## Implementation inventory

- `src/c_api/c_edit_mode_cache.rs` — modeled state, host loader, decoder, defaults, validation.
- `src/c_api/c_edit_mode_cache/additions.rs` — `OnLayoutAdded`/`OnLayoutDeleted` (preset count
  from modeled state, not Meta lookup).
- `src/c_api/c_edit_mode.rs` — `GetEditModeDefaultLayout` (Forever/PTR gate).
- `src/c_api/registration.rs` — profile gates. `src/saved_variables.rs` — host load + warning.

## Tests asserting this spec

- `tests/edit_mode_api/cache.rs` — direct API behaviour, host-load decode, defaults, radix-93.
- `tests/edit_mode_cache_startup.rs` — file-cache import through real startup (Retail/PTR/Forever).
- `tests/edit_mode_bootstrap_boundaries.rs` — shim strings absent from runtime/shared bootstrap.

## Known gaps

- [ ] `Enum.EditModePresetLayoutsMeta.NumValues` per build is UNKNOWN (Q4). Presets = 2 on
      70688 is INFERRED; the model reads Meta when present, else 2.
- [ ] Per-layout numeric field meaning is UNKNOWN (Q2). The loader keeps only its low byte
      plus an optional second int when not -1; `layoutIndex` is not modeled from it.
- [ ] Id→name mapping for account settings is INFERRED from the shipped sequential enum.
- [ ] Per-profile default seeds beyond 70688 are UNKNOWN; the 70688 seed applies to all four.
- [ ] `GetLayouts` kind-2 (character) bucket and game rule 14 source are UNKNOWN (Q4).
- [ ] `GetEditModeDefaultLayout` inputs (flag byte, manager byte) are UNKNOWN (Q8).
- [ ] `OnEditModeExit` native side-effects beyond callability are UNKNOWN (Q8).
- [ ] `systemId == -1` settings merge into the previous entry (INFERRED Q2) is not modeled
      beyond token consumption.
- [ ] Era/Anniversary/Wrath native `C_EditMode` presence is UNKNOWN (Q9); base behaviour kept.

## Out of scope

- Era/Anniversary/Wrath registration; vendor Lua changes; native share-codec grammar.
