# Edit Mode cache defaults retirement (lanes retire-workarounds-100 / -100b / -100c)

Retires `src/lua_api/workarounds/temporary/edit_mode_cache_defaults.rs` (Lua shim, deleted) in
favour of the Rust model in `crates/sim-edit-mode`, corrected to the verified parts of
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
| 7 | Account-cache decode | Rewritten to the file formats below |
| 8 | Character-cache selection | 0-based slots (VERIFIED Q3, item 55); zero-based spec slot selects; fallback slot 4; `-1` is unset; profile rules below |
| 9 | Preferred-layout override | **Deleted.** No native parameter exists (VERIFIED Q4) |
| 10 | Default account settings | Corrected (below) |

Registration matches shipped declarations/consumers: the 11 cache members are published on
Retail, PTR, Forever, Mists, and also Era/Anniversary (their shipped
`EditModeManagerDocumentation.lua` declares them and their cached consumers call them;
PRESERVATION, no native byte evidence). Wrath has no Edit Mode entry in
`data/blizzard-ui-files/wrath.txt`, no cached Edit Mode consumer and no shipped Edit Mode
declarations, so it publishes no `C_EditMode` members. `GetEditModeDefaultLayout` is
PTR/Forever only; `OnEditModeExit` saves [the simulator copies](edit-mode-save.md) on the six
profiles and does nothing without a saving session.

## File formats

One reader (`crates/sim-edit-mode/src/decode.rs`) serves every client. `file_format` holds the
client differences; everything else depends on the version in the file. Items 67b, 67c and 68 replace
the earlier reading of the layout header as a numeric field or type with an optional integer, of
the Forever system as one without `relativePoint`, and of the Retail character file as five numbers
without a version.

| | PTR | Forever | Retail | Mists, Era, Anniversary |
|---|---|---|---|---|
| Newest accepted version | 5 (VERIFIED) | 5 (VERIFIED character, INFERRED account) | 2 (VERIFIED) | 2 (UNKNOWN) |
| Character file | versioned (VERIFIED) | versioned (VERIFIED) | versioned, one bank (VERIFIED) | five slots (UNKNOWN) |
| Name length | 1 to 49 (VERIFIED) | 1 to 49 (INFERRED) | 1 to 49 (VERIFIED) | 1 to 50 (UNKNOWN) |
| Repeated setting | n-th adds `chunk * 90^n` (VERIFIED) | as PTR (INFERRED) | radix 93, first chunk highest (VERIFIED) | as Retail (INFERRED) |

- Tokens are separated by whitespace and end at the NUL terminator. A file with a newer version is
  skipped; there is no lower limit.
- Account file: `version settingCount v0.. [layout]...`. There is no layout count.
- Layout: `nameLength name [interfaceStyle] systemCount [system]...`. The name has `nameLength` bytes
  and can contain spaces (VERIFIED on PTR and Retail; INFERRED on the other clients).
  `interfaceStyle` exists from version 4 on, so not on Retail; every value except 0 and 1 reads 0. Lua
  sees it as `interfaceStyle`. The file gives the layout type: Account or Character.
- System: `system systemIndex flag point relativePoint relativeTo x y (-1 | point2 relativePoint2
  relativeTo2 x2 y2) settings`. `systemIndex` -1 is nil, other values publish + 1. The second anchor is
  `anchorInfo2`; every version has its token (VERIFIED on Retail).
- Settings: one token of byte pairs (setting, chunk), both counted from `#` (35). Setting byte 34 adds
  90 times its chunk to the previous value (VERIFIED on Retail). Pairs with other bytes are dropped.
- Older files: before version 2 `relativeTo` `MainMenuBar` becomes `MainActionBar`; version 0 adds 6 to
  setting 2 of system 13 (VERIFIED on PTR and Retail, INFERRED on the other clients).
- Damaged files, as on Retail (item 68e): the content before the damage stays, a bad number in a system
  reads 0, and a system with a negative id is dropped. [The part is not saved](edit-mode-save.md).
  Deliberate differences: the client reads on after a bad name length without a new start point, fills
  a truncated layout with zeros, and drops systems whose id or index is above the known range. The
  reader stops at a bad header, drops a truncated layout and does not check the upper range.
- Versioned character file: `version s0..s4 [g0..g4] [layout]...`. `s` is the mouse and keyboard bank
  and the only one on Retail, `g` the gamepad bank from version 5 on. An absent bank stays unset. On PTR
  and Forever a slot from 2 on gets + 1 before version 3. The layouts are Character layouts.
- Five-slot character file: exactly five slots. Slots are 0-based and -1 is unset in every file.
- Slot `specIdx` (zero-based, from the one-based player specialization) selects (fallback 4). Lua
  indices are slot + 1 and convert only in the Lua-facing calls. The simulator never writes these
  files; [its own copies](edit-mode-save.md) keep changes. The player's `active_spec_index` is the
  single source of the current specialization.
  - Retail resets a slot to 0 after both files are loaded when its value >= 2 and value − 2 >=
    layout count (VERIFIED item 68a); after a damaged account file the model keeps the slot. This file rule is not re-applied to live selections.
  - Every `GetLayouts` read validates the slot against the visible combined list
    (`presets + visible custom rows`). An unset or out-of-range slot publishes 1; the read
    does not change the slot (VERIFIED item 55 for unset). This also applies when rule 14
    becomes inactive and hides a selected Character row.
  - Forever keeps one bank of slots per interface style (`InputDeviceInterfaceStyle`, the same
    input state as `C_InputInterfaceStyle.GetCurrentStyle`, default 0) and selects the slot in
    the bank by specialization (VERIFIED item 61). `SetActiveLayout` stores the raw slot; these
    rules apply only to the published value:
    - Style 1: presets and an empty slot publish 3. A saved row publishes itself only when its
      style is 1, otherwise 3.
    - Other styles: 1, 2 and rows of the other styles publish themselves. 3, an empty slot and
      gamepad rows publish the default: 1, or 2 with the experience preset (+0x72 = 1).
    - No active specialization: 3 for style 1, otherwise 1; `SetActiveLayout` writes nothing.
    - A row's style is its `interfaceStyle` field, 0 without one.
  - Per-row spec bytes stay attached to their rows across `SaveLayouts` and
    `OnLayoutDeleted`, so validation reads the row that exists at that index. On an
    unchanged round trip each saved row consumes at most one existing row occurrence in
    order, so equal saved rows keep separate bytes (the first equal saved row gets the first
    existing equal occurrence). Matching uses Lua table equality with Nil-valued and absent
    fields equal, so a published row whose nil `systemIndex` was omitted by Lua still
    matches its decoded row. Otherwise the byte defaults to 0 (native SaveLayouts byte
    derivation is UNKNOWN). When `SaveLayouts` reduces the row count, the prior occurrence
    list is retained until `OnLayoutDeleted(index)`: the shipped manager calls
    `table.remove`, `SaveLayouts`, then `OnLayoutDeleted` with the combined index. The
    deletion index addresses the prior visible order (`Account` rows before `Character` rows
    when rule 14 is active, with hidden Character rows omitted), not storage order: the model
    resolves that visible index to the prior storage occurrence, removes it, and rematches
    the saved rows against the survivors. Deletion rematching indexes survivors once by a
    canonical Lua-table value key and consumes first-unused equal survivors from per-key
    queues, so it is linear in survivors plus saved rows even when hidden Character rows
    remain. `SaveLayouts` itself keeps its pre-existing scan-per-saved-row matching cost (a
    known gap). No row-count equality precondition applies: hidden
    Character rows can make the prior storage list longer than the saved rows plus one (for
    example equal Accounts with different spec bytes in mixed `{Account, Character}` storage
    where a hidden Character row is absent from the saved list). Thus deleting the middle or
    last of three equal rows (`[1,0,1]`) leaves `[1,1]` or `[1,0]` respectively, not the
    deleted occurrence's byte; deleting a visible `Character` row after a mixed `{Char, Acct}`
    save preserves the surviving `Acct` row's byte; and deleting either equal Account in mixed
    storage preserves the surviving Account's byte (including byte 0 when the later equal row
    is deleted).
    `OnLayoutDeleted` sets a slot that selects the deleted layout to 0 and shifts higher slots
    by -1. `OnLayoutAdded` shifts slots at or after the new layout by +1 (VERIFIED item 56e).
- **Client differences** are data in `crates/sim-edit-mode/src/selection.rs`. Mists values are
  VERIFIED where item 66c says so; Era and Anniversary follow Mists (INFERRED, no client image).
  Wrath publishes no Edit Mode members.

  | Case | Retail | Forever | PTR | Mists, Era, Anniversary |
  |---|---|---|---|---|
  | Unset slot reads | 1 | 1; 2 with the experience preset; 3 with gamepad | same as Forever | 2 (Classic) |
  | Slot after the last layout reads | 1 | the default above | the default above | 2 |
  | Slot banks | one | one per interface style | one per interface style | one |
  | `SetActiveLayout` compares with | published value | stored slot, or the default when unset | same as Forever | published value |
  | `SetActiveLayout(1)` on unset slots | writes nothing | writes nothing; 0 with the experience preset | same as Forever | writes 0 |
  | Invalid specialization reads | nearest slot (UNKNOWN natively) | 1; 3 with gamepad | as Forever (INFERRED) | 1 |
  | First world-entry event | reconcile `true` | `true` | `true` | `true` (its trigger is INFERRED) |

  Forever and PTR compare the slot in the same way (VERIFIED items 66c, 67a). Item 67a corrects
  item 61b, which said that Forever compares the raw -1 of an unset slot.

- `SaveLayouts` does not apply the `activeLayout` field (VERIFIED item 56e).
- `reconcileLayouts` is one sticky flag in the model (VERIFIED item 62a, Forever; this corrects
  the wording of item 56b about the first load). It starts true, an imported layout sets it, and
  each published event reports and clears it. So the first load passes true, a later
  `SetActiveLayout` false. An import before world entry waits for the next event. VERIFIED on PTR
  and Mists for the first event (item 66c); INFERRED on Era and Anniversary.
- INFERRED: `in_world` becomes true before this event, because the native gate is open for it. So
  a `SetActiveLayout` inside its handlers publishes a second event with false.
- World entry publishes the event before `PLAYER_LOGIN` on every client with Edit Mode. A UI reload
  publishes it again with false and keeps the layouts and slots in memory; the files are not read
  again (VERIFIED item 62c; "not requested again" is Forever only). The order against
  `PLAYER_LOGIN` on the first load is VERIFIED on PTR (item 66c) and INFERRED elsewhere; only
  "before `PLAYER_ENTERING_WORLD`" is VERIFIED on Retail and Forever. On Mists, Era and
  Anniversary it is INFERRED that world entry sends the event.
- Not modeled: Forever sends a second event, `(layoutInfo, true)`, after
  `PLAYER_ENTERING_WORLD` for the experience preset; it does not clear the flag (VERIFIED item
  62a, b). It needs the native writer of +0x72.
- `SetActiveLayout` publishes `EDIT_MODE_LAYOUTS_UPDATED` before it returns,
  also when the index is active, 0 or too large (VERIFIED item 56). It publishes only in the
  world (Retail also with game rule 14); outside it still stores the layout. An index below 0 or
  above 2^32-1 is an argument error without an event.
- `OnLayoutAdded` and `OnLayoutDeleted` publish one event (VERIFIED item 56e) with the same gate
  as `SetActiveLayout` (VERIFIED item 62a for a Forever import, otherwise INFERRED).
  `SaveLayouts` and a specialization change publish none.
- `SetActiveLayout` accepts the combined manager-list 1-based range
  `1..=presets + visibleCustomCount` (VERIFIED item 56d: 0 and larger values change nothing);
  `visibleCustomCount` excludes the kind-2 Character
  bucket unless game rule 14 is active. **UNKNOWN:** how native Forever `customCount` in
  ApplyLayoutInfo relates to the manager combined list; the model keeps the base
  manager-list range contract instead of using the EM2 `selected-3 < customCount` form.
  Rule-14 activity matches `C_GameRules.IsGameRuleActive` on each profile: Forever tests the
  numeric rule value (`zero` inactive); other profiles treat key presence as active. The
  simulator uses the same profile-neutral key resolution as `C_GameRules` (`Id` on Forever,
  enum-name key elsewhere). An equal current index is a silent no-op and must not write `-1`
  slots. The table above names the compared value of each client (VERIFIED items 65, 66c, 67a). A
  non-equal write updates the current spec slot (and `-1` slots per Q10 and item 65). It does
  not save (VERIFIED item 65, Retail). A specialization index outside 1..=5 writes no slot, but
  the event is sent: VERIFIED on Retail (item 65) and below 1 on Forever (item 61); INFERRED
  otherwise. UNKNOWN: the `activeLayout` that Retail
  publishes then; the model reads the nearest slot.
- `GetLayouts` returns kind-1 (Account) rows first, followed by kind-2 (Character) rows only
  when game rule 14 is active (VERIFIED Q4; native flag source UNKNOWN). The table above
  gives the unset `activeLayout` (items 55 and 66c supersede Q7). Visible rows are ordered Account before Character, so the manager puts
  the first Account row at combined index presets+1 and the Character row after it.
- `GetEditModeDefaultLayout` (PTR/Forever only) returns a 0-based layout: 2 when a flag byte is
  1, otherwise +0x72 (VERIFIED Q8). INFERRED: the flag byte is the interface style, because
  `GetLayouts` uses the same default. +0x72 is 0, or 1 with the experience preset; its writer is
  not modeled. PTR's initial +0x72 is UNKNOWN and shares the modeled 0.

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
- [x] Register `GetEditModeDefaultLayout` on PTR/Forever only and `OnEditModeExit` on
      the supported profiles.
- [x] Publish the client default for an unset layout (items 55, 66c); the manager copy is not remapped. Startup tests
      enter Edit Mode through the real Game Menu opener and open the real New Layout dialog on a
      new account.
- [x] Keep file-import reset separate from live selection; seed live spec slot; live
      selection survives spec round-trips after file import.
- [x] Exclude hidden Character rows from both `GetLayouts` and the selectable index range;
      rule 14 activity matches `C_GameRules.IsGameRuleActive` on each profile (presence on
      non-Forever, value on Forever).
- [x] Forever rejected/mismatched selections publish the default (static 1), validate on every
      `GetLayouts` read, and do not publish a rejected index.
- [ ] Read version 5 account and character files on PTR and Forever, with both slot banks, the
      interface style, Character layouts and `anchorInfo2`. Read layout names with spaces on every client.
- [x] Decode the −1 setting escape.
- [x] Use the player spec as the single current-spec source, validate stored slots against
      the live visible list.
- [x] Use one default-layout rule for `GetEditModeDefaultLayout` and `GetLayouts`.

## Implementation inventory

- `crates/sim-edit-mode/src/` — modeled state, decoder, defaults, validation, filtered custom count.
- `src/c_api/c_edit_mode_cache.rs` — Lua functions, value conversion, host loader.
- `src/c_api/c_edit_mode_cache/additions.rs` — `OnLayoutAdded`/`OnLayoutDeleted`
  arguments and events.
- `src/c_api/registration.rs` — profile registration including Wrath exclusion.
- `src/saved_variables.rs` — host import; `src/edit_mode_store.rs` reports a file that was not fully read.
- `src/lua_api/workarounds/editmode/setup_layout_info.lua` — prepends presets only.
- `src/lua_api/env_runtime.rs` — no preferred-byte host setter (writer UNKNOWN).
- `src/bin/wow_sim/startup.rs` — profile-specific GUI reload fixture.

## Tests asserting this spec

- `tests/edit_mode_api/cache.rs` — direct API behaviour, host-load decode, defaults, names with spaces,
  both anchors, repeated settings, version guard, integer slots, profile preset counts, equal-index
  no-op preserving `-1` slots, live selection survival after file import and spec changes, kind-2
  active-rule and filtered range, invalid digits, Forever rejected-index default, and the row style
  after save and deletion, also for equal rows and hidden Character rows.
- `crates/sim-edit-mode` unit tests (`cargo test -p sim-edit-mode`) — `decode/tests.rs`: names, damage,
  both anchors, settings, interface style, old and newer versions, and both character file formats.
  `state/tests.rs`: both files into both banks, deletion-to-storage mapping for all permutations of
  equal Accounts, mixed Character rows and both rule-14 states, linear hidden-Character deletion
  comparisons, selection bounds per profile, saved-row equality and index shifts after deletion.
- `tests/edit_mode_profile_registration.rs` — published member surface by profile.
- `tests/edit_mode_cache_startup.rs` — file-cache import through real startup (Retail/PTR/
  Forever), empty-cache and file-backed Game Menu opener, original consumer switch.
- `tests/edit_mode_bootstrap_boundaries.rs` — shim strings absent from runtime/shared
  bootstrap and `__LoadCache` absent at runtime.

## Known gaps

- [ ] UNKNOWN until clean-room items 68c and 68d: the Mists formats and the Forever account file.
- [ ] Native relation between Forever `customCount` (EM2 setter/ApplyLayoutInfo guard) and
  the manager combined list (`presets + saved rows`) is UNKNOWN; the model preserves the
  base manager-list setter contract.
- [ ] Id→name mapping for account settings is INFERRED from the shipped sequential enum.
- [ ] Per-profile default seeds beyond 70688 are UNKNOWN; the 70688 seed applies to all six.
- [ ] `GetLayouts` kind-2 bucket flag source is UNKNOWN (game rule 14 matches
  `C_GameRules.IsGameRuleActive` per profile).
- [ ] The experience-preset writer of +0x72 is not modeled, and PTR initial +0x72 is UNKNOWN.
- [ ] The replacement for a selected Character row that rule 14 hides is UNKNOWN; the model
  publishes the client default instead of an index with no row.
- [ ] `OnEditModeExit` is a native save point (VERIFIED items 56e and 65); other native side effects
  are UNKNOWN.
- [ ] Era/Anniversary/Wrath native `C_EditMode` presence is UNKNOWN; Era/Anniversary publish
  the declared 11 members, Wrath publishes none.
- [ ] **KNOWN GAP — index growth rehashes wide survivors:** the indexed deletion rematch
  builds `HashMap<MatchKey, VecDeque<usize>>` and inserts every distinct survivor;
  `MatchKey::hash` hashes the full recursive Lua value. Trigger shape: on Forever with rule
  14 off, save `[D, A, C1, …, Cn]` where C1 is a recovered hidden Character with n alternating
  setting ids (each other C has one setting and a distinct offset); remove D, save `[A]`, and
  notify `OnLayoutDeleted(4)`. The total input is linear in n, but C1 is hashed again at each
  map growth, revisiting 500 setting records at n=100 and 1,200 at n=200 (excluding initial
  insertion), while the row comparison counter stays at one. Real caches hold a handful of
  layouts; this known cost gap is recorded and not fixed.
- [ ] **KNOWN GAP — quadratic settings notification comparison:** `rematch_spec_bytes` finds
  the exact canonical key, then calls `lua_table_value_eq` again. Trigger shape: keep one
  hidden Character plus D and A, put n alternating-id settings on A as a dense array with
  distinct numeric keys 1..n, then use getter → remove D → save → `OnLayoutDeleted(4)`.
  `left.iter().all` restarts `right.iter().any` for each key, producing n(n+1)/2 `keys_eq`
  calls (5,050 → 20,100 for n=100 → 200); the requested predecessor did no notification row
  comparison. Real caches hold a handful of layouts; this known gap (new versus the
  predecessor) is recorded and not fixed.
- [ ] **KNOWN GAP — pre-existing `SaveLayouts` quadratic matching:** `SaveLayouts` row matching
  keeps its scan-per-saved-row `match_spec_bytes` cost (O(existing × saved) equality checks).
  Trigger shape: saving many rows where each saved row scans prior existing rows; this was
  already present in the predecessor and is outside this retirement's scope. Deletion
  rematching is indexed, and real caches hold a handful of layouts; this known gap remains
  open.

## Out of scope

- Vendor Lua changes; native share-codec grammar.
