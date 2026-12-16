# Edit Mode cache defaults retirement (lanes retire-workarounds-100 / -100b / -100c)

Retires `src/lua_api/workarounds/temporary/edit_mode_cache_defaults.rs` (Lua shim, deleted) in
favour of the Rust model in `src/c_api/c_edit_mode_cache.rs`, corrected to the verified parts of
the clean-room answers (`handoff/retire-workarounds-100/cleanroom-answer.md`,
`handoff/retire-workarounds-100b/cleanroom-answer.md` and the final
`handoff/retire-workarounds-100c/cleanroom-answer.md`, builds Retail 12.1.5 70688,
Forever 1.60.1 70707, PTR 12.1.7 70493 with no byte evidence, Mists 5.5.4). See
[edit-mode-layout-selection.md](edit-mode-layout-selection.md),
[ptr-edit-mode-declarations.md](ptr-edit-mode-declarations.md) and
[forever-edit-mode-enums.md](forever-edit-mode-enums.md).

## Inventory of every former shim item

The shim defined six `C_EditMode` functions when `rawget(C_EditMode, "GetAccountSettings") == nil`.
It served PTR + Mists/Era/Anniversary/Wrath only (Retail/Forever already used the Rust model).

| # | Item | Disposition |
|---|------|-------------|
| 1 | `GetAccountSettings` | Rust model; defaults corrected (below) |
| 2 | `GetLayouts` | Rust model; deep copies (VERIFIED Q7) |
| 3 | `SaveLayouts` | Rust model; drops preset rows (VERIFIED Q6) — shim stored verbatim |
| 4 | `SetActiveLayout` | Rust model; type error raises, out-of-range silent no-op (VERIFIED Q10) |
| 5 | `SetAccountSetting` | Rust model; type error raises; unknown setting creates (INFERRED Q10) |
| 6 | `__LoadCache` | **Deleted.** No native Lua API exists (VERIFIED Q1). Loading is host-side via `c_edit_mode_cache::load_caches` |
| 7 | Account-cache decode | Rewritten to EM1/EM2/EM3 grammar (below) |
| 8 | Character-cache selection | Five slots (VERIFIED Q3); zero-based spec slot selects; fallback slot 4; `-1` reads 0; profile rules below |
| 9 | Preferred-layout override | **Deleted.** No native parameter exists (VERIFIED Q4) |
| 10 | Default account settings | Corrected (below) |

Registration matches shipped declarations/consumers: the 11 cache members are published on
Retail, PTR, Forever, Mists, and also Era/Anniversary (their shipped
`EditModeManagerDocumentation.lua` declares them and their cached consumers call them;
PRESERVATION, no native byte evidence). Wrath has no Edit Mode entry in
`data/blizzard-ui-files/wrath.txt`, no cached Edit Mode consumer and no shipped Edit Mode
declarations, so it publishes no `C_EditMode` members. `GetEditModeDefaultLayout` is
PTR/Forever only; `OnEditModeExit` is a modeled no-op on the six profiles (native side effects
UNKNOWN).

## Native cache grammar

- Account cache: token0 = version (abort if > 2, before committing settings); token1 =
  account setting count, then that many values. Layouts have no count prefix; reading stops at
  the NUL terminator (bytes after NUL are ignored).
- Layout header: earlier evidence supports `<numericField> <name> <systemCount>` for v2 and,
  on Retail, an optional second int when != -1; on Forever token1 is a type, types > 5 are
  rejected even when the system count is zero, and type >= 4 has the optional second int
  (row spec byte = low byte if <= 1 else 0, else 0). **UNKNOWN (Q1, Retail and Forever):**
  the order of the optional integer and the layout name. `2 0 1 7 0` has no authoritative
  reading. The reader retries the supported grammar without the optional int when the
  optional-int parse fails, so an evidence-backed row is not dropped; it makes no native claim
  for the ambiguous reading and no test asserts either reading. Legacy (< 2) is
  `<len> <name> <numericField> <systemCount>` with the byte-counted name (length 1..=50).
- System row token order (VERIFIED EM1/EM3):
  - t1 int → `system`; t2 optional int → `systemIndex` (+1; absent/-1 → nil);
    t3 → `isInDefaultPosition`.
  - Retail: t4 point byte, t5 relativePoint byte, t6 relativeTo string, t7/t8 offsetX/offsetY;
    v2 secondary int: `-1` → no secondary tokens; otherwise four tokens are consumed. The
    secondary block never overwrites the primary anchor.
  - Forever: t4 int → `anchorInfo.point`, t5 string → `anchorInfo.relativeTo`,
    t6/t7 floats → offsets; type >= 5 consumes the secondary int and four tokens when != -1;
    type > 5 is rejected. **UNKNOWN (Q2):** the Forever `anchorInfo.relativePoint` default and
    the destination mapping of the secondary tokens into `anchorInfo2`. The model does not
    fabricate `relativePoint` (the field is omitted on Forever) and does not publish an
    invented `anchorInfo2`; the verified token counts are consumed only.
  - `-1` continuation: skips anchor reads and folds its settings into the previous entry
    (native merge INFERRED Q2; settings merge verified). The exact remaining prefix tokens are
    INFERRED.
- Settings: digit = byte − 35 (value bytes 35..=127); radix-93 most-significant-first on a
  repeated setting; pair (setting, value); setting byte 34 is the −1 escape that adds
  90 × chunk to the previous value. Other out-of-range bytes drop the pair (native rejection
  UNKNOWN).
- Character cache: exactly five integer tokens, no count token, stopping at NUL; slot
  `specIdx` (zero-based, converted from the one-based player spec) selects (fallback 4).
  Missing/`-1` reads active 0. A fresh model seeds the slot from the current player spec so
  the first live write targets the current spec; explicit CLI spec seeding syncs it.
  - Retail file import resets a slot to 0 when its value >= 2 and value − 2 >= customCount
    (EM2 literal 2; the one-custom value 3 case resets). This file rule is not re-applied to
    live selections; selecting the last custom index after import survives a spec round-trip.
  - Live Retail refresh reads the written slot (and `-1` as 0).
  - Forever live refresh: selected >= 3 keeps the index only when the mapped row exists and
    its spec byte matches the slot; otherwise it publishes the manager's preferred fallback
    byte (VERIFIED Q3), except spec slot index 1 forces 2. The preferred byte's static
    initialization is 0 (VERIFIED Q3); later host writers may change it through
    `WowLuaEnv::set_edit_mode_preferred_layout`. No field writer is invented.
  - PTR keeps the preset-derived strict `>` reset (bytes UNKNOWN).
- `SetActiveLayout` accepts the combined 1-based range `0..=presets + visibleCustomCount`;
  `visibleCustomCount` excludes the kind-2 Character bucket unless game rule 14 is active
  (value nonzero, `C_GameRules` activity semantics; presence alone is inactive). An equal
  current index is a silent no-op and must not write `-1` slots; a non-equal write updates the
  current spec slot (and `-1` slots per Q10).
- `GetLayouts` returns kind-1 (Account) rows first, followed by kind-2 (Character) rows only
  when game rule 14 is active (VERIFIED Q4; native flag source UNKNOWN; the model accepts
  either the id-keyed or name-keyed rule row). Unset `activeLayout` is 0 (VERIFIED Q7).

## Defaults (VERIFIED Q5, 70688 seed)

Non-zero account-setting defaults are exactly ids {1:100, 2:1, 22:1, 28:1, 30:1, 31:1, 32:1};
every other id is 0. Ids derive from shipped sequential `Enum.EditModeAccountSetting`
(0=ShowGrid, 1=GridSpacing, 2=SettingsExpanded, 22=EnableSnap,
28=ShowCooldownViewer, 29=ShowPersonalResourceDisplay, 30=ShowEncounterEvents,
31=ShowDamageMeter, 32=ShowExternalDefensives); the name mapping itself is INFERRED. Defaults
are seeded from the profile's own enum rows (so PTR/Forever ids 36 and 37 exist on both cached
and uncached paths); the cache overwrites supplied ids.

## What it must do

- [x] Register the 11 cache members on Retail, PTR, Forever, Mists, Era and Anniversary
      (Mists enumerated; Era/Anniversary declaration/consumer evidence) and publish no
      `C_EditMode` members on Wrath.
- [x] Delete the Lua shim file, its mod/caller lines, `__LoadCache`, and the
      `WOW_SIM_EDIT_MODE_LAYOUT` / ServerSnapshot layout-name override plumbing.
- [x] Load caches host-side (`load_caches`); warn on truncated caches; initialize the preset
      count even when both files are absent; publish the profile-correct preset count in the
      no-file case (2 on Retail/Mists/Era/Anniversary, 3 on PTR/Forever).
- [x] Register `GetEditModeDefaultLayout` on PTR/Forever only and `OnEditModeExit` as a
      modeled no-op on the supported profiles.
- [x] Remove the manager-copy `activeLayout == 0 → 1` fallback; the raw getter and manager
      copy retain 0. Startup tests enter Edit Mode through the real Game Menu opener.
- [x] Keep file-import reset separate from live selection; seed live spec slot; live
      selection survives spec round-trips after file import.
- [x] Exclude hidden Character rows from both `GetLayouts` and the selectable index range;
      rule 14 must be active (zero value is inactive).
- [x] Forever rejected/mismatched selections publish the preferred byte (default 0, host
      mutable, slot index 1 forces 2), reject type > 5 even with zero systems, and do not
      publish a rejected index.
- [x] Decode the −1 setting escape and merge continuation settings into the previous system.
- [x] Expose explicit host preferred-byte state and sync startup player spec selection.

## Implementation inventory

- `src/c_api/c_edit_mode_cache.rs` — modeled state, host loader, decoder, defaults, validation.
- `src/c_api/c_edit_mode_cache/additions.rs` — `OnLayoutAdded`/`OnLayoutDeleted`; filtered
  custom count.
- `src/c_api/registration.rs` — profile registration including Wrath exclusion.
- `src/saved_variables.rs` — host import + truncation warning.
- `src/lua_api/workarounds/editmode/setup_layout_info.lua` — prepends presets only; no
  unset-sentinel remap.
- `src/lua_api/env_runtime.rs` — explicit host preferred-byte setter.
- `src/bin/wow_sim/startup.rs` — initial spec sync and profile-specific GUI reload fixture.

## Tests asserting this spec

- `tests/edit_mode_api/cache.rs` — direct API behaviour, host-load decode, defaults, radix-93,
  −1 escape, NUL stop, legacy length + numeric field, version guard, integer slots, profile
  preset counts, equal-index no-op preserving `-1` slots, live selection survival after file
  import and spec changes, kind-2 active-rule and filtered range, continuation merge, invalid
  digits, Forever rejected-index fallback and type>5 rejection.
- `tests/edit_mode_profile_registration.rs` — published member surface by profile.
- `tests/edit_mode_cache_startup.rs` — file-cache import through real startup (Retail/PTR/
  Forever), empty-cache and file-backed Game Menu opener, original consumer switch.
- `tests/edit_mode_bootstrap_boundaries.rs` — shim strings absent from runtime/shared
  bootstrap and `__LoadCache` absent at runtime.

## Known gaps

- [ ] Q1 (Retail and Forever): header optional-int versus numeric-name order is UNKNOWN.
  Parser fallback recovery is not a native claim; `2 0 1 7 0` has no asserted reading.
- [ ] Q2 (Retail and Forever): Forever `anchorInfo.relativePoint` default is UNKNOWN (field
  omitted, no invented nil/point value) and the five-token `anchorInfo2` mapping is UNKNOWN
  (no `anchorInfo2` field is published from the consumed tokens).
- [ ] Legacy numeric-field meaning is UNKNOWN (kept internal only).
- [ ] Id→name mapping for account settings is INFERRED from the shipped sequential enum.
- [ ] Per-profile default seeds beyond 70688 are UNKNOWN; the 70688 seed applies to all six.
- [ ] `GetLayouts` kind-2 bucket flag source is UNKNOWN (game rule 14 accepted with active
  value semantics).
- [ ] `GetEditModeDefaultLayout` inputs (flag byte, manager byte) are UNKNOWN.
- [ ] `OnEditModeExit` native side-effects beyond callability are UNKNOWN.
- [ ] `systemId == -1` continuation prefix token shape is INFERRED; the settings merge is
  INFERRED native behavior.
- [ ] PTR byte grammar is UNKNOWN (no decompilation); PTR keeps the preset-derived model.
- [ ] Era/Anniversary/Wrath native `C_EditMode` presence is UNKNOWN; Era/Anniversary publish
  the declared 11 members, Wrath publishes none.

## Out of scope

- Vendor Lua changes; native share-codec grammar.
