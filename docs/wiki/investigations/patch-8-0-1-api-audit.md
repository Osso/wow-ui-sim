# Patch 8.0.1 API audit

Warcraft Wiki page **149302**, current revision **1463362** (2023-07-20T21:26:53Z), refetched 2026-10-08. [Raw source](../../../data/third-party/warcraft-wiki/patch-api/sources/8.0.1-api-changes.wikitext), [provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/8.0.1-api-changes.provenance.json), [HTTP response/receipts](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-fetch-attempts.json). BFA pre-patch page contains 293 lines, mostly event lists; no additional linked-page content is silently inferred.

## Complete source accounting

Opt-in `--bfa-prepatch` handles top-level New namespaces, nested member bullets, prose removals (excluding replacement links after “Use”), plain named removals, and four-level Added/Removed event sections. Distinct from 8.1.5's `--legacy-api-bullets`; both behaviors survive rebase. Namespace roots and repeated glyph occurrences are retained. No numerical source headers exist to reconcile. Extract preserves every change/removal statement, documentation qualification and external reference field without expanding links.

[Register](../../../data/project/patch-api/sources/8.0.1-wikitext-register.json): **269 inventory occurrences**. [Ledger](../../../data/project/patch-api/sources/8.0.1-page-coverage.json): **295 unique IDs**, adding 26 extract rows. Statuses: 151 partial-development-green, 104 bounded-coverage, 27 audit-pending, 13 metadata-only. [Extract scout](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-extract-scout.json) maps each retained line to literal raw/extract coordinates. Counts derive from files, not validator constants.

## Concrete coverage matrix

| Boundary | Handled | Missing/problematic | Proof |
|---|---|---|---|
| Inventory | 252/269 current full-UI observations OK | 17 exact failures; raw namespace lookup is not fabricated-callable lookup | Prefork shared publication classifier; exact known-gap equality |
| World-position projection | Explicit map/continent rectangles; normalized affine result and GetXY; override, updates, reversed axes, edges, miss, overlap, degenerate/nonfinite and isolation | No real geography snapshots, native overlapping-map hierarchy selection or secret-argument parity | Two integration cases with concrete world coordinates; current raw function also observed in full UI |
| Event/aura input changes | Unknown event rejected without registration; UNIT_POWER_UPDATE accepted; string aura index rejected; actual AuraUtil missing-name query returns nil | Exact error wording, populated aura-name ordering/filter parity, power-change payload/lifecycle | One cached full-UI prefork case; no Blizzard Lua patch |
| Retirements | Existing absent/deprecated identities observed; all explicit removal/migration candidates scanned | GLYPH_ADDED/REMOVED retired later on Retail, PTR and Forever (clean-room 412) | 98 unique identities, 392 untruncated whole-word scans; master/8.1.0/8.1.5 register snapshots |
| Prose | Three bounded rows: event rejection, aura index input and three named absent globals; [party map positions](../../specs/party-map-position.md): explicit member input + producer present after `40f380170`; historical actual 1 RED, exit 101 (nil party1), preserved; verified default-Retail GREEN 30 probes + 51 API = 81 actual PASS | Ten substantive prose contracts remain pending; native projection, invalid-token behavior and raid policy remain separately unproven, not prerequisites for internal host input | Exact per-line notes in ledger/scout; frozen 8.0.1 and current Retail MapDocumentation explicitly name party members; [retained RED receipts](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/party-map-red-20261010/assertion-summary.json): `20261010T175747Z`, compile exit 0, unchanged source/artifact, 1 executed failure (`active party1 position must be present`); artifact/compile/execution/stdout/assertion summaries + SHA-256 retained, no binary/raw stderr/vendor payload; [bounded GREEN runtime audit](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/party-map-green-20261010/runtime-report.md) verifies unchanged positive body, captured-source equality and sealed artifact/profile correspondence; later missing-only fmt/default-check exit 0; no native/all-profile/current full-suite or blanket historical parity claim |

Initial discovery found **20 failures**. One closes through the new world-rectangle model. `C_ChatInfo.ReportPlayer` closes through the **merged 8.1.5 removal**, not new reporting behavior. Merged 8.1.0 removal also closes C_Map.GetBountySetIDForMap. Remaining **17 inventory failures**: eight chat members, four map metadata members, two glyph identities repeated twice, and SPELL_TEXT_UPDATE (superseded by the 11.0.0 removal but still registered).

[Per-ID review](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-gap-review.json) retains literal statements, observations, expectations and individual reasons. Chat gaps require report eligibility, indexed roster snapshots, a prefix-interest registry with current result/security/capacity policy, channel classification and retail sender/logged-delivery semantics. Existing outbound-intent senders are explicitly Forever-only; their profile gate is not bypassed. Map gaps require art-help placement, display metadata, point-highlight visuals and dungeon floor catalogs, not guesses from hierarchy/art pixels. [Caller scout](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-gap-caller-scout.json) retains complete src/tests and cached hits.

Pending prose: full chat migration; combat-log no-loadout/current-event timing; power event producer/payload; twenty joined-channel capacity; Vignettes namespace replacement; unnamed “all map API” removals; current-map/WorldMapFrame transition; native party-member map-position semantics beyond supplied simulator input; encounter-journal instance composition; aggregate glyph removal. Publication-only credit does not resolve these contracts.

## Backing model, not shim

`src/c_api/map_world_coordinates.rs` implements `C_Map.GetMapPosFromWorldPos` against environment-local `SimState.map_world_rects`, keyed by uiMapID. Each `MapWorldRect` carries continent identity and world-space extents. Only known maps with explicit finite, nondegenerate rectangles can produce output. Missing/outside/ambiguous inputs return no values. Rectangles begin empty; no native map geometry is fabricated from texture dimensions. The current Retail forward projection uses profile-scoped assignment data; see [Retail map world-position](#retail-map-world-position).

Fixture: continent 42, map 2248, rectangle x=[-200,600], y=[100,500], world point (0,400) → normalized (.25,.75). Changing right extent to 200 changes x to .5. A second overlapping map requires explicit override; reversed x extent maps (100,400) to .25. Independent environments have no snapshot. No registration-only placeholder or vendor monkey-patch supplies this behavior. [Spec](../../specs/patch-8-0-1-publication-sweep.md).

## Retail map world-position

The Retail 12.1.5 path reads the profile-scoped `UiMapAssignment` catalog and preserves explicit `MapWorldRect` precedence. **VERIFIED (repository provenance):** the 12.1.5.70783 CSV export has 22,780 readable rows; generated records retain signed `MapID`, `AreaID`, UI bounds, and Region X/Y endpoints but omit unused `OrderIndex`. **INFERRED:** the rows match the selected 12.1.5.70575 pin, and CSV order approximates the native iterator's first-visited tie rule.

**VERIFIED (Retail 12.1.5.70688, R88i.41):** both conversion APIs accept signed-i32 IDs with truncation toward zero and plain position tables with numeric x/y fields; their exact Usage strings are `Usage: local continentID, worldPosition = C_Map.GetWorldPosFromMapPos(uiMapID, mapPosition)` and `Usage: local uiMapID, mapPosition = C_Map.GetMapPosFromWorldPos(continentID, worldPosition [, overrideUiMapID])`. The forward API returns two values on success and zero on its normal no-result path. It selects the containing row nearest the point to the UI-rectangle center, otherwise the nearest-center outside row, preserving the first visited row on ties. Bounds are inclusive; spans below single-precision epsilon are rejected; coordinates are not limited to 0..1 or clamped.

**VERIFIED:** the axis association swaps and reverses both axes. **INFERRED:** world X blends Region_3 toward Region_0 by normalized map Y, and world Y blends Region_4 toward Region_1 by normalized map X. **VERIFIED (R88x):** a negative `MapID` uses `AreaID` to look up AreaTable; a failed lookup skips only that assignment, and a successful unsigned-16 value is not rejected when it is zero. **INFERRED:** this native u16 maps to DBD `ContinentID`. **VERIFIED (12.1.5.70783 export):** the complete AreaTable export has 10,046 readable rows and no ID 0; ID 14620 has `ContinentID` 2444. **VERIFIED (optional Retail tests at source SHA `0e9b548b1d6e92939ccc3f4e84d48157ef3c89c3`):** map 2147 resolves to 2444 and its point-dependent positions match the committed assignment row. **INFERRED (R88x plus 70783 data):** map IDs 1408 and 2311 reference absent AreaID 0 and therefore have no resolved map number; the 70783 evidence does not support treating them as successful conversions. **VERIFIED (70783 assignment rows and simulator HBD-style probe at source SHA `0e9b548b1d6e92939ccc3f4e84d48157ef3c89c3`):** the catalog-derived no-world Zone set below map 3000 is 997, 1158, 1408, 1523, 2107, and 2311. The four requested no-row zones have no assignment rows; 1408 and 2311 each have only a negative AreaID 0 row. Maps 1148 and 1149 have an earlier positive MapID 1861 row before their negative AreaID 0 row, while map 2147 resolves through AreaID 14620. Native inverse assignment ranking and parent promotion remain unmodeled; only the verified argument/Usage contract was added to `GetMapPosFromWorldPos`. See the [contract](../../specs/map-world-position.md) for the complete coverage and gap matrix.

## Retirement evidence

**No new retirements.** [Scans](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-removal-scans.json) cover every unique source removal plus four migrated chat globals and the Vignettes namespace/UNIT_POWER identity. Scanner: `/usr/bin/grep -R -n -w -F`, cached retail AddOns excluding `*Documentation*`; qualified and bare terms separately. Complete src/tests scans use bare names, so `pcall(Name, ...)` and `and Name then` are included without syntactic filtering. stdout/stderr/exits and exact argv are saved without truncation.

[Decisions](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-retirement-decisions.json) preserve any current cached consumer. GLYPH_ADDED and GLYPH_REMOVED were first kept because `glyph_state.rs` dispatched them. VERIFIED (clean-room 412): they are no events of Retail, PTR and Forever; `AttachGlyphToSpell` sends `ACTIVATE_GLYPH` there, and both names are gone from the event list. Other removed inventory identities already satisfy absence/deprecation/supersession observations. No new global or namespace gate was required. Pinned master, p810-page and p815-page register scans retain every matching re-addition and revision; no other worktree was modified.

## Verification

Cargo target: `/home/osso/.cache/wow-ui-sim-targets/p801-page`. All commands executed from the owned worktree with explicit cwd. No agents/model CLIs, push, merge, full integration suite or synchronous polling.

| Command | Result |
|---|---|
| `cargo test --test prefork_full_ui -- publication_sweep` | 42/42; 41 page sweeps plus factory regression |
| `cargo test --test prefork_full_ui -- patch_8_0_1_cached_` | 1/1 input semantics |
| `cargo test --test integration patch_8_0_1_ -- --nocapture` | 2/2 world-rectangle cases |
| `cargo test --test integration c_map_probes:: -- --nocapture` | 28/28 |
| `cargo test --test integration c_map_api:: -- --nocapture` | 51/51 |
| `python3 -B tools/test_extract_patch_non_inventory.py` | 33/33 |
| `python3 -B tools/test_gen_patch_wikitext_register.py` | 24/24 |
| `python3 -B tools/test_patch_audit_validation.py` | 8/8 |
| Every retained `evidence/*/validate.py` | 18/18 exit 0; full commands/output in `p801-integration-validator-matrix.json` |
| Per-source register regeneration | 41/41 byte-identical |
| Per-source extract `--text-only --check` | 38/41; inherited 12.0.5, 12.0.7, 12.1.0 failures unchanged |
| `cargo check --no-default-features --features sound,gui,casc,client-mists --tests` | Exit 0; zero non-vendor warnings |
| `cargo fmt --check` | Exit 0 |
| Negative register injection | Expected exit 1; exactly one new failure, 17 → 18, no resolved IDs |
| Original `cargo check`, build and startup receipts | Historical exit 0; startup `[]`; not rerun for receipt-only integration |

[Proof receipts](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-proof.json) pin commands, code revisions/scopes, results and log hashes. Initial discovery/behavior REDs, the fixed mid-file Rust doc-comment parse error, and the stale ReportPlayer fixture after 8.1.5 integration remain labeled historical failures. No failing run is represented as green. Inherited iced manifest deprecations remain unsuppressed. Changed Rust was manually audited for readability; no suppression or runtime fallback added.

### Party supplied-input GREEN — verified 2026-10-10

[Runtime audit](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/party-map-green-20261010/runtime-report.md) verifies default-Retail submission `d25c1fdb444c2dd1c8b0c45dd4f8032b1ca75289`: 30 unique probe tests and 51 unique API tests actually PASS, both selections exit 0, exact named-test/source set equality. Original positive party test and separate roster-reset controls both execute successfully. Historical RED remains authentic: compile exit 0, one actual failure, execution exit 101; original positive function body unchanged.

Original worker expected 49 API tests incorrectly: 49 parent tests plus two ordinary `c_map_api::texture::` child-module tests produce 51. Original controller aborted on that count mismatch before checks; do not credit original-worker success. Later missing-only fmt/default-check receipts both exit 0 with source equality; tests were not rerun. Captured 3853-file equality and sealed artifact/profile correspondence independently inspected. Inherited iced manifest deprecations remain unsuppressed; not warning-free.

GREEN closes explicit simulator member-input behavior only. Native coordinate acquisition/projection, invalid-token/raid/secrecy and historical parity remain unknown. No all-profile, current full-suite or whole-HEAD acceptance; external dependency/source-to-artifact provenance, untracked files/index, inherited environment and runtime assets outside fixture inputs excluded. Broader unfinished rows and historical verification table above remain separate.

## Portable evidence and integration

[Validator](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/validate.py) is read-only, derives counts and historical register scope from pinned Git/artifact inputs, and imposes no absolute cwd/target equality. Mutable shared inputs use Git snapshots; later earlier-page additions do not retroactively enlarge this proof. Rebase onto repaired master `ee7aebea7` retained both opt-in parsers and restored the already-truncated base wiki before updates. Full repaired index/log contents were preserved and checked before commits.

Validator **PASS** locally and in a separate temporary clone, invoked from the original checkout. [Portability receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-validator-portability.json) also proves a simulated later register/known-gap closure does not expand historical scope, and protected source tampering fails. Temporary clone was removed. The original p815-page ref disappeared after its merge; its failed lookup is retained as invalid intermediate evidence, and the accepted register scan pins merged endpoint `4f21aa7dade78c22accac3e703dd3ef4e5ae8831`.

Integration onto master `b4ff281a5` replaces the 8.1.0 placeholder with its real register. [Closure receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-later-gap-closures.json) attributes C_Map.GetBountySetIDForMap absence to the 8.1.0 removal: 18 → 17 gaps, 252/269 observations OK. [Later-sweep impact](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-later-sweep-impact.json) records no later gap changes from GetMapPosFromWorldPos, so no new historical-input replacement is authorized. All 41 register/extract recipes include their recorded flags; three inherited extraction failures remain unchanged. Integrated register/sweep scope pins `d14286005`, excluding future pages rather than iterating today's filesystem. [Integrated proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-final-command-ledger.md) separates current commands from original historical proof. Host has no WoW install; no CASC-dependent visual proof is claimed. Remaining 17 inventory gaps, ten prose contracts, real geography/secret parity and three inherited extract failures remain unfinished boundaries.

## Sources

- [Map world-position contract](../../specs/map-world-position.md) — labeled R88i.41/R88x behavior, generated data scope, and unresolved AreaID 0 case.
- [12.1.5.70783 DB2 provenance](../../../data/blizzard/db2/retail-12.1.5.70783/provenance.json) — build key, FDID, listfile, layout, and reduced AreaTable row evidence.
- [AreaTable definition](../../../data/third-party/WoWDBDefs/db2/retail-12.1.5.70783/definitions/AreaTable.dbd) — source field name and unsigned-16 width in the matched layout.
- [Party supplied-input runtime audit](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/party-map-green-20261010/runtime-report.md) — bounded default-Retail GREEN and preserved RED/check/controller boundaries.

- [Pinned source/provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/8.0.1-api-changes.provenance.json).
- [Ledger](../../../data/project/patch-api/sources/8.0.1-page-coverage.json), [source scout](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-extract-scout.json), [gap review](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-gap-review.json).
- [Cached native map signature](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08/p801-map-doc-documentation-grep.txt).
- [Per-page integration procedure](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/handoff-laptop-to-agent-server/HANDOFF.md).

## See Also

- [[patch-8-1-0-api-audit]] — merged bounty-removal supersession and historical proof scope.
- [[patch-8-1-5-api-audit]] — merged reporting retirement supersession and separate bullet parser.
- [[patch-8-2-0-api-audit]] — discovery/retirement/evidence template.
- [[patch-audit-validator-portability]] — historical scope and checkout independence.
