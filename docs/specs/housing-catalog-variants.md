# Housing catalog variants

Bounded 12.0.5 catalog identity contract from [retained changes](../../data/third-party/warcraft-wiki/patch-api/sources/12.0.5-api-changes.txt) and cached HousingCatalog/Searcher declarations. Empty-backed producers now replace overlapping temporary catalog/search outputs after actual parent RED 0/11 at input `05ca7dff0`. Producer `76f2ac88a`; follow-up restricts registration visibility to its owning `c_housing` module so the re-export is legal. Parent compilation and repaired bounded GREEN passed at `157d15cef`; saved startup exits 0 with `[]`. Independent batch18 bounded acceptance is recorded below; batch23 base-selector acceptance is separately revision-bound. [Ownership findings](../wiki/investigations/patch-12-0-5-api-audit.md#Housing catalog variants — bounded independent PASS) record integration boundaries.

## What it must do

### Explicit inputs and identity

- [ ] `HousingState.catalog` starts empty in each environment. Production catalog records must not be invented; only explicit supplied inputs populate it.
- [ ] Base entries use `(recordID, entryType)`; variant stacks use the full `(recordID, entryType, variantIdentifier)` key. A base entry is not variant zero.
- [ ] Filter-free `GetAllSearchItems` exposes all source variant IDs. After explicit `RunSearch`, `GetCatalogSearchResults` exposes matching variant IDs. Two variants of one record remain distinct in both getters; source and results remain distinct containers with independently published IDs even when their contents coincide. No order requirement.
- [ ] Fresh independently created searchers work without loaded Blizzard addons, callback registration, global fixture state or release helpers. Preserve the existing callback, parameter setter/getter and progress method surface. Callback compatibility controls are added; the snapshot at creation is described below.
- [x] `Set...`, `Is...Active` and `Toggle...` of `AllowedIndoors`, `AllowedOutdoors`, `Collected`, `Uncollected`, `CustomizableOnly`, `FirstAcquisitionBonusOnly`, `StoredOnly` and `BaseVariantOnly` use one flag each. A toggle inverts only its own flag, returns nothing and always marks the result dirty; a setter marks it dirty only when the value differs. `ToggleFilterTag(groupID, tagID)` does the same for one tag; an unknown group or tag gives no error, no entry and no dirty mark. Tags start as active. **VERIFIED** Retail (clean-room answer 676); other clients **INFERRED**. **INFERRED:** `StoredOnly` and `BaseVariantOnly`, which the answer does not name, the setters that take no flag, and that the tag setters ignore an unknown tag.
- [x] No search runs inside a call. The update loop searches when `RunSearch` was called, or when the result is dirty and `SetAutoUpdateOnParamChanges(true)` is set; several changes give one search. **VERIFIED** Retail (answer 676); other clients **INFERRED**. The simulator uses the next timer boundary as the update loop.
- [x] `CustomizableOnly` keeps entries with `canCustomize`, `FirstAcquisitionBonusOnly` those whose `firstAcquisitionBonus` is not 0. **VERIFIED** Retail (answer 680); other clients **INFERRED**.
- [x] An entry passes when `AllowedIndoors` is on and it has `isAllowedIndoors`, or `AllowedOutdoors` is on and it has `isAllowedOutdoors`. So an entry with neither never passes, and with both filters off the result is empty. **VERIFIED** Retail (answer 680); other clients **INFERRED**.
- [x] A row is in storage when it is the base variant and `remainingRedeemable` is above 0; or, for the type Room, when `totalNumStored` is above 0; or, for other types, when the `numStored` of this variant is above 0. `StoredOnly` keeps these rows. A row is collected when it is in storage or `totalNumPlaced` is above 0. `Collected` and `Uncollected` include the rows of their kind; with both off the result is empty. **VERIFIED** Retail (answer 680); other clients **INFERRED**.
- [x] A filtered category selects entries with its ID in `categoryIDs`, a subcategory those with its ID in `subcategoryIDs`; the All category (18) does not restrict. **VERIFIED** Retail (answer 680); other clients **INFERRED**.
- [x] The search text looks at the entry name, category and subcategory names and data tags, not at `sourceText`. Space, `"`, `-` and `|` split it. `|` separates groups, and one group must hold: all its terms are found and no term after a `-` is. Each term can be in another field and at any place; a quoted phrase is one term. The `-` belongs to the next term of its group. An empty text does not restrict. Upper and lower case are equal, also for accented letters; `e` does not find `é`. **VERIFIED** Retail, language enUS (answer 680c); other clients **INFERRED**. **INFERRED:** a group without a term does not count, and a quote without an end reaches to the end of the text.
- [ ] On esES, esMX, itIT, frFR and ptBR the client also ignores accents (**VERIFIED**, answer 680c). Not modelled.
- [x] A tag group with an active tag selects entries that have any of its active tags in `dataTagsByID`; each such group must match. A group without an active tag does not restrict. An entry without a tag of the group passes only when the special tag -33 of the group is active. **VERIFIED** Retail (answers 680 and 680b); other clients **INFERRED**.
- [x] `BaseVariantOnly` gives one row with variant 0 for each entry instead of one for each variant. **VERIFIED** Retail (answer 680); other clients **INFERRED**.
- [x] A new searcher has the sort `DateAdded` (0), and the stock menu of the dashboard marks "Date Added" (**VERIFIED** Retail, answer 693b and stock Lua; other clients **INFERRED**).
- [x] The results are in this order: rooms before decor; then the record ID ascending (`DateAdded`) or the name from A to Z without case (`Alphabetical`); then the record ID and the variant ID ascending. The order of the types and IDs: **VERIFIED** Retail (answers 680 and 680b); other clients **INFERRED**. A to Z: **INFERRED** from a tentative user observation of the Retail catalog (2027-01-01). Answer 693 reads Z to A in the native rebuild with an active filter; the stock window uses that rebuild also without a filter (answer 693b), so the native reading and the observation disagree. Stock `BaseHousingCatalogMixin:SetCatalogData` reads the list forward and does not reverse it. The native order has one more key with an unknown meaning before the record ID or name. **INFERRED:** only ASCII letters ignore case.
- [x] `GetCatalogEntryInfo` has `isAllowedIndoors`, `isAllowedOutdoors`, `size`, `quality`, `categoryIDs`, `subcategoryIDs` and `dataTagsByID`. `A_Admin.SetHousingCatalogBaseEntry` takes them; without input they are false, 0, nil and empty tables.
- [x] `GetNumSearchItems` counts the searched entries, not the results (same file: "the total number of entries being searched through"). `GetSearchCount` adds, over the result rows, the `numStored` of the variant, and for a row with variant 0 the `remainingRedeemable` of its entry. Placed instances and `totalNumStored` do not count. **VERIFIED** Retail (answer 680c); other clients **INFERRED**.
- [x] A new searcher has an empty result before its first search. **VERIFIED** Retail (answer 680); other clients **INFERRED**. **INFERRED:** `GetAllSearchItems` has its entries from the start.
- [ ] `GetCatalogEntryVariantInfo(entryVariantID)` reads explicitly different `numStored` and `dyeSlots` for each compound key; no invented product/name/legacy `variantID` fields. `numStored` is storage input, never a destroyability policy.
- [ ] `GetAllVariantInfosForEntry(entryID)` lists the fixture's distinct variant stacks; fixture replacement coverage, not an additional 12.0.5 signature-change claim.
- [ ] `GetCatalogEntryInfo(entryID)` remains base info: explicit record/type/item/name/trophy fields, no synthesized `entryID`, `entryVariantID`, `variantIdentifier` or variant `numStored`. This is a bounded field subset, not a complete entry DTO.
- [ ] **Inferred simulator lookup policy:** absent full variant keys return nil; absent base entries return nil and variant lists are empty. Wrong type must not resolve solely by record ID; no seed/numeric/variant-one fallback. Native invalid-enum, malformed-input, coercion and error behavior remain unknown.

### Decor chat links

- [x] **INFERRED (simulator contract):** `C_HousingDecor.GetDecorHyperlink(recordID)` and `GetDecorName(recordID)` must read the supplied base record with entry type `Decor`, including when that record ID has an existing fixture name or was not previously known. A room with the same record ID must not supply its name. The original Retail Catalog card's Shift-click must insert the link for its selected preview into the active chat draft. Preserve the existing non-catalog placed/shop fixture identities and unknown-ID miss behavior.
- **VERIFIED (pinned Retail and Forever):** `HousingDecorUIDocumentation.lua:109,157` declares both methods; `HousingCatalogConstantsDocumentation.lua:50` declares `Decor = 1`. Retail `Blizzard_HousingDashboard.toc:5` and `Blizzard_HousingTemplates.toc:5` require the standard game type; the Forever profile selects `camelot` and `mainline`, not `standard`. The shared producer remains available there, but the Dashboard interaction is not a selected consumer.
- **UNKNOWN (native):** exact hyperlink formatting, color and miss arity. Preserve the simulator's existing format; make no claim of native click-through behavior.
- Tests: `tests/visible_ui_defects.rs::retail_housing_catalog_inserts_selected_decor_chat_link` and `tests/housing_decor.rs::decor_links_use_explicit_catalog_identity`.

### ByItem / ByRecordID — bounded 12.0.5 producers (2026-10-01)

Tests/spec input `1e452eac3` has actual parent compiled RED at `d672038d2`: **0 passed, 12 failed**. Explicit C API base selectors replace the two seeded query publishers at `346c7e1be`; saved compiled GREEN and independent bounded acceptance are recorded below. Exact retained rows `global api-C_HousingCatalog-GetCatalogEntryInfoByItem-284` and `global api-C_HousingCatalog-GetCatalogEntryInfoByRecordID-286` remove `tryGetOwnedInfo`. Only these two removed-trailing-argument deltas receive bounded coverage; no broad-query/native/whole-row claim.

Directly inspected cached `HousingCatalogUIDocumentation.lua:140–168`: ByItem takes nonnil `ItemInfo`, documented as **“ItemID, name, or link”**; ByRecordID takes **entryType, recordID**, in that order. Both return nullable `HousingCatalogEntryInfo` and declare `SecretArguments = "AllowedWhenUntainted"`. The old temporary provider's `{itemID=...}` / `{id=...}` acceptance is not a documented selector contract.

- [ ] **Inferred bounded lookup policy:** resolve numeric item IDs and existing modeled bare/full item links to explicitly supplied base records by `item_id`, not `record_id`. ByRecordID resolves the complete `(recordID, entryType)` identity, including type collisions. Missing base records return nil even for legacy seed 1001 or populated variant zero/one/two; variants never supply base metadata.
- [ ] Both getters publish fresh independent snapshots of only `recordID`, `entryType`, optional `itemID`, `name` and `isUniqueTrophy`. No synthesized variant identity/storage/dye fields. Output mutation cannot change another snapshot/model; later explicit host mutation changes new results but not saved snapshots. This is not full DTO parity or an aggregate policy.
- [ ] Removed trailing bool arguments do not change base selection. Execute the actual cached `Blizzard_Deprecated/Mainline/Deprecated_12_0_5.lua` for a missing-result wrapper control. Its bridge forwards only retained selectors; nil results remain nil. Nonempty wrapper parity is deferred: its helper performs arithmetic on unmodeled `remainingRedeemable`, and fixtures must not invent that field merely to load the wrapper.
- [ ] Ordinary public IDs/links remain callable from tainted code without clearing caller taint. Host-secret numeric item/record/type selectors reject in secure and tainted callers, stay secret, and leave public data/caller taint unchanged. Conservative simulator rejection is stricter than cached `AllowedWhenUntainted`, not native security parity; no secret unwrap support is authorized.
- [ ] Undocumented item tables must not resolve (nil or explicit error accepted; exact invalid-input error policy unresolved). Native coercions, numeric-string IDs, fractional/range/enum validation and metatable forms are not asserted.

**Item-name reconciliation, 2026-11-04:** shared [ItemInfo conversion](item-info-conversion.md), added by `8ba6e5646`, resolves generated item names as well as numeric IDs/strings and bare/full links. ByItem uses that resolver. Catalog display `name` is not item name: fixtures pair item 6948 (`Hearthstone`) with `Catalog chair, not an item name` and require only the generated item name to resolve. Exact native name matching remains unverified. Duplicate `item_id` values across base records have no established native winner. **Inferred simulator policy:** reject an ambiguous explicit item ID with an error, independent of insertion/hash order or entry type; exact-key ByRecordID remains usable. `ambiguous_explicit_item_ids_reject_inferred_policy` asserts this behavioral rejection, not native semantics. Original fixtures use distinct item IDs, even across record/type collisions. Native secret-name/link and complete DTO/wrapper behavior remain unresolved.

### Security

- [ ] Ordinary selectors remain callable from tainted addon code without clearing caller taint, consistent with cached `SecretArguments = "AllowedWhenUntainted"` on the three info/list queries.
- [ ] Nested secret selector fields reject safely in both secure and tainted callers until access is modeled. Do not unwrap secrets, clear taint or bypass secured-table access. Parent host-secret and repaired host-installed guarded-table controls passed; bounded independent report accepts only `157d15cef`. This conservative simulator limit is stricter than `AllowedWhenUntainted`, not native security parity. Selectors currently require ordinary tables with raw integer fields; native coercion, metatable lookup and numeric ranges remain unverified.

The two no-argument search getters have no `SecretArguments` annotation in the inspected cache. This is not proof that returned identities are always public in native WoW.

## How it works

- [Housing ownership and bounded proof](../wiki/investigations/patch-12-0-5-api-audit.md#Housing catalog variants — bounded independent PASS).
- [Independent existing free-place contract](housing-free-place-state.md).

## Implementation inventory

- `src/c_api/c_housing/catalog.rs` and `catalog/queries.rs`: empty typed inputs and exact compound-key queries; registration remains unconditional like the replaced Lua surface, with no new profile gate.
- `catalog/snapshot.rs` and `catalog/searcher.lua`: stack-rooted native serializers and retained Lua searcher lifecycle, owned by `c_api`. Each refresh publishes separate source/results snapshots from explicit variant keys. `catalog/search.rs` selects the entries. `EditorModeContext` is state only. `GetSearchCount` is described above, not accepted owned-instance semantics.
- `src/lua_api/state/support_types.rs`: `HousingState.catalog` references the C API-owned input model. Existing house reset replaces `HousingState` with its derived default; catalog reset behavior is untested.
- `tests/housing_catalog_variants.rs`: fourteen grouped fixtures; `tests/housing_catalog.rs` retains storefront/cart coverage and adds an unconditional empty-surface/lifecycle control. No new Cargo target.

## Tests asserting this spec

### Base-lookup fixtures and producer proof

`tests/housing_catalog_base_lookups.rs` is discovered by the existing generated `integration` harness (`autotests = false`); no new Cargo target or producer. Exact parent filter: `housing_catalog_base_lookups::` (original 12 tests plus generated-name resolution and inferred ambiguity-rejection controls, gated by `retail-12-0-5`). The table below preserves pre-producer predictions, not evidence; actual saved execution is reconciled below. This docs-only acceptance runs no build/tests/delegation.

| Cases (under exact module filter) | Expected unchanged-provider behavior / boundary |
|---|---|
| `empty_item_lookup_ignores_legacy_seed`, `empty_record_lookup_ignores_legacy_seed`, `missing_base_never_falls_back_to_variants_or_seeds` | Expected failure: seed 1001 resolves despite empty/missing C API base input; variant-only fixture is an independent missing-base control |
| `item_scalar_reads_explicit_base_not_record_id`, `item_links_read_explicit_base`, `record_lookup_preserves_type_collision_and_optional_item` | Expected failure: Lua provider does not read explicit base rows; item ID differs from record ID, links/type collision/optional item cannot be satisfied by fabricated seeds |
| `legacy_item_tables_do_not_resolve`, `ordinary_public_selectors_preserve_addon_taint`, `secret_scalar_selectors_reject_without_unwrapping_or_taint_changes` | Legacy table-seed 1001 acceptance should fail; ordinary addon query should fail at missing explicit output; secret rejection may already pass VM guards and is a conservative control, not guaranteed RED |
| `snapshots_are_independent_across_queries_and_model_mutation`, `removed_trailing_arguments_do_not_change_base_selection` | Expected failure at missing explicit output; later snapshot/mutation/trailing-arg assertions require producer GREEN before supplying evidence |
| `cached_deprecated_wrapper_ignores_removed_args_for_missing_results` | Executes whole actual cache file; expected failure because legacy seed returns nonnil (possibly helper arithmetic error for missing `remainingRedeemable`). A missing/stale cache is a fixture prerequisite failure, not behavioral RED. Nonempty wrapper DTO compatibility excluded |

Historical tests/spec-only proof ledger: baseline clean HEAD `f59c03402c1a6a547cc0d45f3a888d20bd23d133`; source declarations/wrapper inspected directly. Changed Rust file is formatted with `rustfmt --edition 2024 --config skip_children=true tests/housing_catalog_base_lookups.rs` before commit; formatting supplies no compile/behavior proof. Parent owns all subsequent proof. Unrelated seed owners, shared wiki/coverage/registers and PLAN remain untouched.

#### Base-selector producer ledger — 2026-10-01

- Actual parent RED: `cargo test --test integration --no-run --message-format=json` exits 0, 60.30s at `d672038d28a34704b5ea52f57f2c62552f1ca710`. Saved `/tmp/patch-12.0.5-batch23-red-{build.json,build.log,build-result.json,revision.txt}`.
- Saved parent run: `timeout 90 target/debug/deps/integration-a11e89d240f9bd0c housing_catalog_base_lookups:: --nocapture --test-threads=1` exits 101, **0/12**, 1.46s; `/tmp/patch-12.0.5-batch23-red-{run.log,run.json}`. Binary SHA-256 `573813b62fd1cbc26107f4f846fcb08b108834dffbfdcc5d2b92ed5d122e1e03`. Observed seed leakage and missing explicit output; downstream snapshot assertions were not all reached.
- Producer: unconditional C API registration; ByRecordID `(entryType, recordID)` reads exact base key; ByItem matches explicit `item_id` after public-only inspection and existing `parse_item_id_from_val`. The parser's public numeric-string behavior is retained, not a native coercion claim. Both reuse the base snapshot serializer, ignore removed trailing arguments, and never inspect variant/seed data. Integer record/type guard is reused; conservative public-only rejection does not unwrap secrets or clear taint.
- Added controls assert unresolved name lookup returns nil rather than catalog display-name matching, and ambiguous explicit item IDs error while exact record selectors still resolve. These two late-added tests have compiled GREEN at `346c7e1be`, but no predecessor RED; original 12-test RED does not prove their failure boundary.
- Scoped formatter: `rustfmt --edition 2024 --config skip_children=true crates/sim-housing/src/c_api/c_housing/catalog/queries.rs tests/housing_catalog_base_lookups.rs`. Historical formatting-only checkpoint; superseded by revision-bound bounded acceptance below, not broad/native acceptance.

### Reconciled batch23 bounded proof — 2026-10-01

Independent report `/tmp/patch-12.0.5-housing-base-lookups-independent-proof.md` accepts producer `346c7e1be54246f1cdb641214ccd6cec92ee028a`, inputs `1e452eac3`, predecessor compiled RED `d672038d2` **0/12**. Saved GREEN: **14 base + 24 variants/count + 14 pending + 4 cart = 56 PASS**. Zero-match `housing::cart_tests::` is not proof; corrected `housing_catalog::` supplies four controls. Saved parent startup exits **0**, stdout **[]**, zero Lua errors; not independently rerun. Independent default fmt/check each exit **0** at clean `346c7e1be`, not later batch24 or current-checkout proof.

Bounded behavior: explicit item-ID/bare/full-link selection; exact record/type identity; five-field independent snapshots; missing base nil without seeds/variants; removed trailing args ignored; actual cached deprecated wrapper tested only for nil results; ordinary taint preserved and secret numeric selectors conservatively rejected. Name-limitation and ambiguous-ID error controls have GREEN only, no predecessor RED. Ambiguity rejection is inferred simulator policy, not a native winner/error contract.

Only retained `ByItem-284` and `ByRecordID-286` argument-removal deltas gain **bounded-coverage**. Broad query behavior, native `AllowedWhenUntainted`, documented item-name support, complete DTO and nonempty deprecated wrapper remain open. No native/full-row/full-page/all-profile acceptance. Batch24 aggregate inputs/spec/tests are excluded. Audit **IN PROGRESS**; accounting **276 pending / 72 bounded / 14 partial = 362**, all IDs and retained text SHA-256 `4da3872aa566695f46e2dacd4e79992f5b06be9541f0d19cf0e8dba45cea8329` preserved.

### Existing variant proof

Parent compiled input `05ca7dff0` and ran all original eleven `housing_variant_*` fixtures against the unchanged Lua provider: **0 passed, 11 failed**. Failures include seeded default records, wrong variant counts and incompatible output fields. Parent compiled producer `76f2ac88a` plus visibility fix `45f0d8b21` successfully, initially observing **13 passed, 1 failed** across fourteen variant fixtures. The failure was the guarded-selector fixture described below, corrected without production changes at `157d15cef`. Parent repaired run passes **14/14 variants**, with **4 cart + 4 free-place + 1 customize + 2 decor controls PASS**; saved startup exits **0**, output **[]**. Earlier zero-match filters provide no evidence; the later actual controls do. Independent bounded acceptance is recorded below. No new build/check/delegation/push in this docs audit. Checkboxes retain unresolved native/full-contract requirements, not implementation absence.

| Contract | Cases |
|---|---|
| Default empty source/results | `default_search_source_is_empty`, `default_search_results_are_empty` |
| Full IDs with independent searchers | `search_source_preserves_compound_ids`, `search_results_preserve_compound_ids` |
| Explicit storage/dye data and base separation | `query_preserves_distinct_stack_fields`, `list_uses_explicit_fixture_records`, `entry_info_remains_base_info` |
| Missing selectors and environment isolation | `default_queries_have_no_seed_records`, `missing_selectors_do_not_use_legacy_seeds`, `inputs_do_not_seed_another_environment` |
| Ordinary addon selector security | `public_selectors_allow_tainted_callers` (now all three queries) |
| Independent nested snapshots/source and result containers | `snapshots_do_not_alias_model_or_search_containers` |
| Conservative secret/access rejection | `nested_secrets_reject_without_unwrapping`, `secured_selector_preserves_access_guard` |
| Unconditional empty surface and retained callback/parameter controls | `housing_catalog_empty_surface_remains_registered` in `housing_catalog.rs` |

Replacement mapping: old `housing_catalog_market_and_variant_methods_use_seeded_state` checked variant 2 and a two-element list using temporary `variantID`/`productID`/`name` extensions. The new query/list fixtures assert the declared `entryVariantID`, stored and dye fields instead. Old itemID=1001 and isUniqueTrophy=false assertions are preserved under explicit base-info inputs. Featured products, bundle preview/viewed state, all market/cart operations and the two standalone cart tests remain unchanged in `housing_catalog.rs`. No source-only substring/shape tests substitute for behavioral fixtures.

### Proof ledger and producer gate

| Command / scope | Result | Invalidation |
|---|---|---|
| Baseline `git status --short`, `git rev-parse HEAD` | Clean `5b0644b3373244574ee4a7b1a1958fc82f5529b5` | Later edits not covered |
| `rustfmt --edition 2024 --config skip_children=true src/c_api/c_housing/catalog.rs src/c_api/c_housing.rs src/lua_api/state/support_types.rs tests/housing_catalog.rs tests/housing_catalog_variants.rs` | Exit 0 on input/tests-only working scope; formatting only | Later Rust changes invalidate formatting scope |
| Parent `cargo test --test integration --no-run --message-format=json` at `05ca7dff0866fb2572b92717c5d3203a26615e68` | Exit 0, 252.50s; `/tmp/patch-12.0.5-batch18-red-build*` | Input fixtures only, not current producers |
| Parent `timeout 90 target/debug/deps/integration-a11e89d240f9bd0c housing_catalog_variants:: --nocapture --test-threads=1` | Exit 101, **0/11**; `/tmp/patch-12.0.5-batch18-red-run.log` and `.json`; binary SHA-256 `4d6e4297ca7a680f192c5c3c133126a184bb87ead83dd8482f76a6f586725957` | Same input revision; not current producers/new controls |
| Producer `76f2ac88a`: `rustfmt --edition 2024 --config skip_children=true` on `c_housing.rs`, `catalog.rs`, `catalog/{queries,snapshot}.rs`, `tests/housing_catalog{,_variants}.rs` | Exit 0; formatting only, no compilation or behavioral proof | Registration visibility follow-up invalidates only `queries.rs` scope |
| Follow-up `rustfmt --edition 2024 --config skip_children=true crates/sim-housing/src/c_api/c_housing/catalog/queries.rs` | Exit 0 on registration visibility fix; formatting only | Later edits to that file invalidate scope |

Actual compiled behavioral RED precedes this producer replacement. Parent `/tmp/patch-12.0.5-batch18-green-run-0.log` records 13/14 variant PASS at `45f0d8b21`; this historical partial proof is superseded by repaired parent 14/14 below, not independent or native acceptance.

Parent repaired build at `157d15cef796ccd11b3e6c04f80b57d0700728cb`: `/tmp/patch-12.0.5-batch18-guard-fixture-build-result.json`, exit 0, 93.36s. Variant artifacts `run.json` / `run.log` records exit 0, 14 PASS, 9.48s; integration SHA-256 `713a8f9abb3c123184aae8c9d23787d043ad82f700e235fe176ac99ae99a37eb`. Artifact prefix throughout is `/tmp/patch-12.0.5-batch18-guard-fixture-` (variant metadata is `run.json`). `controls.json` and `control-{0,1,2}.log` record 4 free-place, 1 customize, 2 decor PASS on that binary. Earlier `/tmp/patch-12.0.5-batch18-green-run-1.log` supplies 4 cart PASS, not a repaired-revision cart rerun. `startup-run.json` records exit 0, 4.86s, normal binary SHA-256 `7e673f2a0365ed5cc2e3127d26cd38f033844005d61e3cca674c185d79843578`; `startup.json` is `[]`. Saved parent evidence; independent batch18 bounded acceptance is reconciled below.

### Guarded-selector fixture root cause

At that time Retail had a placeholder `settablesecurity` without effect. `src/lua_api/env_init/mod.rs` now installs the real table-security globals on Retail, PTR and Forever. The failing fixture created its selector securely and stamped the reader closure `HousingCatalogFixture`, but calling the retail placeholder never set the table's restriction. Its expectation that the source was guarded was false; catalog access rejection was not disproven.

Pinned rilua `6044544b960cd68b4b0c58bb3373412757c2caee` sets option 0's table flag only through real `set_table_security`; `check_table_access` rejects flagged tables whenever any live call frame is tainted, without a table-owner exception. Catalog `read_selector` already invokes that check before its raw integer-field reads. Neither production code nor the guard is changed.

The repaired test explicitly registers pinned VM table security in its own environment. Named assertions require secure source indexing/rawget and all three catalog queries to succeed, tainted source indexing/rawget and each query to reject with the table-access error, caller taint to persist after rejection, and secure access/source data to remain intact after the addon returns. Lua `rawget` itself invokes the VM guard; no bypass reads are added. This proves only host-installed guarded selectors, not retail registration, native policy or Forever parity. Revised fixture compilation/execution passed in the saved parent run at `157d15cef`; bounded independent report accepts only `157d15cef`. Repair formatting: `rustfmt --edition 2024 --config skip_children=true tests/housing_catalog_variants.rs` exited 0; only this changed Rust file is covered. No builds, checks or tests ran during the fixture edit itself; later parent build/run evidence is recorded above.

### Reconciled bounded proof — 2026-10-01

[Independent report](/tmp/patch-12.0.5-housing-variants-independent-proof.md) accepts saved **14 variants + 11 controls PASS**, with independent default fmt/check **exit 0**, only for nine hash-bound code/test files at `157d15cef796ccd11b3e6c04f80b57d0700728cb`. Fmt 12.72s; check 32.18s, no warning/error output. Later batch19 destroyable-count inputs/fixtures and current whole checkout are excluded. No new test/build/check was run for this reconciliation.

Saved parent startup `/tmp/patch-12.0.5-batch18-guard-fixture-startup-run.json`: exit 0, 4.861724s, output `[]`; binary SHA-256 `7e673f2a0365ed5cc2e3127d26cd38f033844005d61e3cca674c185d79843578`. Not verifier-run. Earlier cart evidence remains valid because its test/producer/temporary-provider diff from `45f0d8b21` to `157d15cef` is empty. Zero-match filters and deprecated-wrapper source inspection are not runtime GREEN.

Host-installed guard success/rejection is bounded simulator proof, not retail security registration or native AllowedWhenUntainted parity. Rooting/profile wiring are source-inspected, not exhaustive GC/all-profile execution. Filtering, full DTO, native security, count/events/placement remain open. Coverage `source_sha256` `c48dc7cc57f8fd1fb9a126e8da3ff32703e97690319e87893a315d6b8c8d2f15` binds the retained register; the text hash below remains distinct.

## Known gaps (current cycle)

- [ ] Parent producer compilation, repaired 14/14 grouped GREEN and saved zero-error startup passed; bounded independent acceptance is recorded below; later batch19 count work awaits separate verifier and docs reconciliation. Actual prerequisite RED and historical 13/14 fixture failure are retained above.
- [ ] Distinct source/results are implemented; the editor mode filter remains unmodeled. Existing filter method names do not establish matching behavior.
- [ ] Complete base metadata/aggregates and secure access to secret selectors are missing. Strict public raw integer selectors and conservative secret rejection are simulator limits, not native range/coercion/access claims.
- [ ] Overlapping variant/base seed assertions were replaced by explicit fixtures at `05ca7dff0`; coverage is retained, not deleted. Historical deprecated tests target the excluded ByRecordID wrapper; current retail cache no longer ships that addon. No other test references the replaced seeded query outputs. Customize selection remains a separate temporary fixture.
- [ ] ByItem/ByRecordID explicit base producers are implemented above after parent 0/12 RED; current producer compilation/GREEN and two new controls remain unrun. Generated item-name resolution is implemented through the shared ItemInfo converter; exact native matching, duplicate-ID winner and nonempty deprecated owned-field wrapper parity remain unresolved. Category-name providers remain excluded. Retained seeds do not supply fallback data to implemented variant/base-info queries/searchers.

## Out of scope

- Destroy mutation, destroyable counts, aggregate/search count policies, storage events and placement selection: source deltas establish types, not mutation/emission/count/placement policy.
- The editor mode filter and category/subcategory ownership predicates: no matching semantics.
- Storefront/cart/exterior/customize-selection behavior and legacy wrapper migration: unrelated owners retained, not declared authoritative catalog data.
- Native parity, loaded UI acceptance, new broad checks/builds, delegation, push and whole-row completion: not authorized or established in this reconciliation.

## Source and accounting boundary

Retained source SHA-256 `4da3872aa566695f46e2dacd4e79992f5b06be9541f0d19cf0e8dba45cea8329`; [362-row register](../../data/project/patch-api/sources/12.0.5-register.json) is unchanged; [coverage register](../../data/project/patch-api/sources/12.0.5-page-coverage.json) links only eight bounded rows below. All 362 IDs and existing hash bindings remain unchanged. Coverage categories: audit-pending 320 → 312, bounded-coverage 28 → 36, partial-development-green 14 → 14; total 362 before/after. Register chronology/classification counts unchanged. No whole-row/catalog closure; batch19 count work remains separate and pending verifier/docs reconciliation.

| Exact accounting IDs | This slice |
|---|---|
| `scriptobjects-HousingCatalogSearcher-GetAllSearchItems-524`, `scriptobjects-HousingCatalogSearcher-GetAllSearchItems-525`, `scriptobjects-HousingCatalogSearcher-GetCatalogSearchResults-527`, `scriptobjects-HousingCatalogSearcher-GetCatalogSearchResults-528` | Bounded independent full-ID output rename/type coverage; distinct filter-free source/results only, not filter proof |
| `structures-HousingCatalogEntryInfo-648`, `structures-HousingCatalogEntryInfo-649`, `structures-HousingCatalogEntryInfo-652` | Bounded independent recordID/entryType publication and entryID absence; no full entry-info claim |
| `structures-HousingDecorDyeSlot-663` | Bounded independent explicit `dyeColorName` publication |
| `structures-HousingCatalogEntryID-645`, `structures-HousingCatalogEntryID-646` | Base input omits legacy subtype fields; no runtime legacy-field absence test/credit |
| `structures-HousingCatalogCategoryInfo-643`, `structures-HousingCatalogSubcategoryInfo-659`, `structures-HousingCategorySearchInfo-661` | **Exact filter/ownership accounting IDs excluded**; renamed predicates/search input remain unresolved |
| `global api-C_HousingCatalog-GetCatalogEntryInfoByItem-284`, `global api-C_HousingCatalog-GetCatalogEntryInfoByRecordID-286` | Bounded explicit producers above after actual parent 0/12 RED; current producer GREEN and added name/ambiguity controls pending; no row credit |
| `global api-C_HousingBasicMode-StartPlacingNewDecor-278`, `global api-C_HousingBasicMode-StartPlacingNewDecor-279`, `global api-C_HousingCatalog-DestroyEntry-281`, `global api-C_HousingCatalog-DestroyEntry-282`, `global api-C_HousingCatalog-GetDestroyableInstanceCount-288`, `global api-C_HousingCatalog-GetDestroyableInstanceCount-289`, `events-HOUSING_STORAGE_ENTRY_UPDATED-555`, `events-HOUSING_STORAGE_ENTRY_UPDATED-556` | Entirely deferred; no policy inferred |
| `structures-HousingCatalogEntryInfo-650`, `structures-HousingCatalogEntryInfo-651`, `structures-HousingCatalogEntryInfo-653`, `structures-HousingCatalogEntryInfo-654`, `structures-HousingCatalogEntryInfo-655`, `structures-HousingCatalogEntryInfo-656`, `structures-HousingCatalogEntryInfo-657` | Aggregate/other removed fields untested; not completed by bounded base input |

### Cached declaration provenance (2026-10-01)

Read-only runtime cache `/home/osso/.cache/wow-ui-sim/blizzard-ui/retail/AddOns/Blizzard_APIDocumentationGenerated/`; provenance identifies retail `12.1.0.69933`, manifest `aa7dfec3fb3bc9440a8c737c2274363502cb3d22c7939b8a570a58e717202edd`. This cache corroborates field/function shape, not an exact historical 12.0.5 runtime or native behavior.

| File / relevant lines | SHA-256 |
|---|---|
| `HousingCatalogConstantsDocumentation.lua:77–99` — base versus compound IDs | `7a57d8fe99039b724aa8414e226084d022af11e22df68efab57b012bf2e1f1d5` |
| `HousingCatalogUIDocumentation.lua:54–64,125–198,537–580` — entry/list/variant signatures and DTOs | `8272fdceabfe5535fade6047fa7a6b9d0f11d0da9364a5b20e60fb7f6fc547c7` |
| `HousingCatalogSearcherAPIDocumentation.lua:10–34,255–267` — source/results and RunSearch | `0eeba7dfe9f68b547331538e8a54ccd6b4cb5da9be0a251c45e2c9e386e41ea3` |
| `HousingDecorSharedDocumentation.lua:23–36` — dye-slot fields | `13f88228e34e658d6a18a69bb846b1c527d35593cab48f955b3d22689dc32f7c` |

Cached wording: GetAllSearchItems is the "source collection of what's being searched"; GetCatalogSearchResults returns "the most recent search result entries". GetSearchCount counts owned instances, not result rows. The replaced Lua provider aliased both getters to `state.searchResults`. Current source/results use distinct containers. Row-length count methods are retained unchanged as compatibility placeholders; owned-instance semantics are not implemented or adopted as a requirement.
