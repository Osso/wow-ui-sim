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
| 7 | Account-cache decode | Rewritten to EM1/EM2/EM3 grammar (below) |
| 8 | Character-cache selection | Five 0-based slots (VERIFIED Q3, item 55); zero-based spec slot selects; fallback slot 4; `-1` is unset; profile rules below |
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

## Native cache grammar

- Account cache: token0 = version (abort if > 2, before committing settings); token1 =
  account setting count, then that many values. Layouts have no count prefix; reading stops at
  the NUL terminator (bytes after NUL are ignored).
- Layout header: earlier evidence supports `<numericField> <name> <systemCount>` for v2 and,
  on Retail, an optional second int when != -1; on Forever token1 is a type, types > 5 are
  rejected even when the system count is zero, and type >= 4 has the optional second int
  (row spec byte = low byte if <= 1 else 0, else 0). **UNKNOWN (Q1, Retail and Forever):**
  the order of the optional integer and the layout name. `2 0 1 7 0` has no authoritative
  reading. A numeric name is not a row boundary: an integer token after a row can be the next
  row's numeric name. The reader tries the optional reading first and prefers a complete
  stream (clean end) over a recovered prefix: a complete parse cannot lose to two incomplete
  rows (Forever `2 0 4 1 0 1 8 0 1 6 UIParent 35 145 ##` keeps system 8 without truncation;
  Retail/PTR add the relativePoint token before `UIParent`). After an optional row its
  continuation is resolved before the non-optional reading. If that continuation is
  complete, the non-optional reading is not tried. If it is incomplete, the non-optional
  reading is compared even when the optional path recovered rows: the non-optional reading
  wins only when its stream is complete over an incomplete stream or recovers more rows
  (optional wins ties). Thus `2 0 4 7 0 0 B 0`, `2 0 4 7 0 0 8 0`, and
  `2 0 4 7 0 0 8 0 3 New 1` keep both complete rows (`7, B` and `7, 8`), mixed headers
  `2 0 4 1 A 0 4 7 0` keep both complete rows (`A`, `7`), `2 0 4 1 A 0 3 New 1` keeps
  validated `A` before the truncated row, and Forever
  `2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145 ##` keeps the complete short reading
  `7,1,B` (including system 8) instead of two incomplete optional rows. The parser precomputes
  one deterministic system transition per token cursor for each used system kind, answers
  all candidate system-run endpoints with an offline linear level-ancestor walk, memoizes
  continuation scores by token cursor, and builds row values only along the chosen path.
  Continuation settings merge into the pending previous system in place: the row settings
  token seeds the pending list and a first-occurrence index by setting id, each continuation
  pair replaces that indexed first match or appends and records its first index, and the
  record table is built once when the system is published. Order, duplicate rows and
  first-match replacement semantics match sequential `replace_or_append_setting`; merge work
  and copies are linear in decoded entries (no per-continuation list clone).
  Header parsing, system transitions, ancestor queries, recovery and chosen-row settings
  publication are therefore linear in tokens for every input: 21 attempts for the 20-row
  truncated fixture, and 100 blocks of
  `4 1 k 0 8 1 0 4 X 0 0 3 0 0` (400 zero-system rows) do not build `k` speculative systems
  (`n(n-1)/2 = 4,950`) even with a truncated `3 New 1` tail. The Retail v2 stream
  `2 0 2 A 0 2 B 0` plus blocks `4 7 0 k 8 2 0 4 1 X 0 0 3 0` for k=99..1 plus suffix
  `4 7 0 0 X 0` parses 400 zero-system rows with no speculative system construction; a
  generalized stream with overlong constant counts also parses its fallback rows linearly.
  The Retail v2 continuation stream `2 0 4 7 {n+1} 0 1 0 0 0 UIParent 0.5 0 -1` plus
  `##$#` repeated n plus ` -1 0 0 -1 #$` repeated n merges its alternating list in place and
  preserves order/first-match value; the same shape on Forever drops the extra
  relativePoint token. A per-setting work counter counts decoded pairs, first-index and
  merge passes, published records, and cloned table entries; it grows at most about 2x from
  n=100 to n=200 for both that input and an adversarial stream with a long alternating
  list whose trailing setting id is updated by every continuation. It makes no native precedence
  claim and no test asserts either reading as native.
  Legacy (< 2) is `<len> <name> <numericField> <systemCount>` with the byte-counted name
  (length 1..=50).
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
- Character cache: exactly five integer tokens, no count token, stopping at NUL. Each token is
  a 0-based layout index (VERIFIED item 55); slot `specIdx` (zero-based, converted from the
  one-based player spec) selects (fallback 4). A missing slot stays `-1` (unset). The model
  stores only these slots; Lua indices are slot + 1 and convert only in the Lua-facing calls.
  The simulator never writes this file; [its own copies](edit-mode-save.md) keep changes. The player's `active_spec_index` is the
  single source of the current spec.
  - Retail file import resets a slot to 0 when its value >= 2 and value − 2 >= customCount
    (EM2). This file rule is not re-applied to live selections.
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
    - A row's style is its `interfaceStyle` field, or the header byte of the account cache.
    - INFERRED: the character file has no tokens for the style-1 bank, so that bank starts unset.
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
- PTR file rows: the account header is UNKNOWN, so an imported PTR layout has no interface style
  and counts as mouse and keyboard (INFERRED). The second slot bank of the PTR character file
  (item 66c) is not read, because its token order is UNKNOWN.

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
      `GetLayouts` read, reject type > 5
      even with zero systems, and do not publish a rejected index.
- [x] Decode the −1 setting escape and merge continuation settings into the previous system.
- [x] Use the player spec as the single current-spec source, validate stored slots against
      the live visible list, and decode the full Q1 layout stream.
- [x] Use one default-layout rule for `GetEditModeDefaultLayout` and `GetLayouts`.

## Implementation inventory

- `crates/sim-edit-mode/src/` — modeled state, decoder, defaults, validation, filtered custom count.
- `src/c_api/c_edit_mode_cache.rs` — Lua functions, value conversion, host loader.
- `src/c_api/c_edit_mode_cache/additions.rs` — `OnLayoutAdded`/`OnLayoutDeleted`
  arguments and events.
- `src/c_api/registration.rs` — profile registration including Wrath exclusion.
- `src/saved_variables.rs` — host import + truncation warning.
- `src/lua_api/workarounds/editmode/setup_layout_info.lua` — prepends presets only.
- `src/lua_api/env_runtime.rs` — no preferred-byte host setter (writer UNKNOWN).
- `src/bin/wow_sim/startup.rs` — profile-specific GUI reload fixture.

## Tests asserting this spec

- `tests/edit_mode_api/cache.rs` — direct API behaviour, host-load decode, defaults, radix-93,
  −1 escape, NUL stop, legacy length + numeric field, version guard, integer slots, profile
  preset counts, equal-index no-op preserving `-1` slots, live selection survival after file
  import and spec changes, kind-2 active-rule and filtered range, continuation merge, invalid
  digits, Forever rejected-index fallback and type>5 rejection, complete-stream recovery
  (`edit_mode_cache_prefers_complete_stream_over_incomplete_rows`, varied payload),
  Forever complete short-stream recovery
  (`edit_mode_cache_forever_complete_short_stream_beats_incomplete_optional_rows`, varied
  payload), mixed-bucket deletion bytes
  (`edit_mode_cache_forever_deleting_character_keeps_account_spec_byte`, including equal
  Account contrasts in mixed storage), exact hidden-Character equal-Account deletion
  (`edit_mode_cache_forever_deleting_equal_account_with_hidden_character_keeps_survivor_byte`),
  equal-row deletion bytes (`edit_mode_cache_deleting_equal_row_keeps_survivor_bytes`), and
  ambiguous Retail/PTR block rows (`edit_mode_cache_retail_ambiguous_blocks_keep_rows_linear`,
  `edit_mode_cache_adversarial_ambiguous_blocks_keep_rows_linear`, with required-system
  controls and one-system assertions in stream summaries).
- `crates/sim-edit-mode` unit tests (`cargo test -p sim-edit-mode`) — linear truncated attempts, complete-stream
  truncation status, exact zero-system winner and one-system control read counts for
  ambiguous blocks, Forever short-stream recovery, reviewer/adversarial
  continuation settings positive/increasing value/order/work scaling from n to 2n,
  deletion-to-storage mapping for all permutations of equal Accounts, mixed Character rows
  and both rule-14 states, hidden-Character deletion comparison scaling from n to 2n, and
  reviewer/adversarial ambiguous-block linear scans with exact zero/one system-read counts.
  Also selection bounds per profile, unset and last spec slots, legacy name length, Forever
  header bytes, settings kept before a damaged header, saved-row equality (absent and nil
  fields, signed zero, NaN) and index shifts after deletion.
- `tests/edit_mode_profile_registration.rs` — published member surface by profile.
- `tests/edit_mode_cache_startup.rs` — file-cache import through real startup (Retail/PTR/
  Forever), empty-cache and file-backed Game Menu opener, original consumer switch.
- `tests/edit_mode_bootstrap_boundaries.rs` — shim strings absent from runtime/shared
  bootstrap and `__LoadCache` absent at runtime.

## Known gaps

- [ ] Q1 (Retail and Forever): header optional-int versus numeric-name order is UNKNOWN.
  Per-row fallback recovery is not a native precedence claim; `2 0 1 7 0` has no asserted
  reading.
- [ ] Native relation between Forever `customCount` (EM2 setter/ApplyLayoutInfo guard) and
  the manager combined list (`presets + saved rows`) is UNKNOWN; the model preserves the
  base manager-list setter contract.
- [ ] Q2 (Retail and Forever): Forever `anchorInfo.relativePoint` default is UNKNOWN (field
  omitted, no invented nil/point value) and the five-token `anchorInfo2` mapping is UNKNOWN
  (no `anchorInfo2` field is published from the consumed tokens).
- [ ] Legacy numeric-field meaning is UNKNOWN (kept internal only).
- [ ] Id→name mapping for account settings is INFERRED from the shipped sequential enum.
- [ ] Per-profile default seeds beyond 70688 are UNKNOWN; the 70688 seed applies to all six.
- [ ] `GetLayouts` kind-2 bucket flag source is UNKNOWN (game rule 14 matches
  `C_GameRules.IsGameRuleActive` per profile).
- [ ] The experience-preset writer of +0x72 is not modeled, and PTR initial +0x72 is UNKNOWN.
- [ ] The replacement for a selected Character row that rule 14 hides is UNKNOWN; the model
  publishes the client default instead of an index with no row.
- [ ] `OnEditModeExit` is a native save point (VERIFIED items 56e and 65); other native side effects
  are UNKNOWN.
- [ ] `systemId == -1` continuation prefix token shape is INFERRED; the settings merge is
  INFERRED native behavior.
- [ ] The PTR account header and the token order of its two slot banks are UNKNOWN.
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
