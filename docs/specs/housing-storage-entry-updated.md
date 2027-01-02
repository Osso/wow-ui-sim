# Housing storage entry updated input

Bounded 12.0.5 event slice: explicit simulator input `A_Admin.SetHousingCatalogVariantStoredCount(entryVariantID, numStored)` updates an existing [catalog variant](housing-catalog-variants.md). This is not a native API or a `DestroyEntry` implementation. [Event dispatch](../event-system.md) supplies the existing synchronous admin pattern. Producer follows parent-observed compiled prerequisite RED; bounded independent acceptance is recorded below.

## What it must do

- [x] Select an existing variant by the complete `(recordID, entryType, variantIdentifier)` key. Change only `num_stored`; preserve independent `destroyable_instance_count`, every dye field, base entries and other variants, including another entry type with the same record/variant identifiers. Use existing Rust catalog records; no fake records, new model types or production seeds.
- [x] Changed storage, including an explicit transition to zero, dispatches a real `HOUSING_STORAGE_ENTRY_UPDATED` frame listener before input returns. Emit exactly one argument, a full `entryVariantID` table containing the three identity fields. Listener queries observe changed storage and untouched destroyable/dye data. Do not queue a duplicate storage event.
- [x] Release model borrows before synchronous callbacks. Reentrant reads and second input calls on both the same and another variant finish inside the listener; nested events observe their own changed state. Outer completion must not overwrite nested changes.
- [x] **Inferred edge-only simulator policy:** repeating current count succeeds without mutation/event. Changed and unchanged successful calls return zero Lua values.
- [x] **Explicit simulator error policy, not native validation parity:** unknown full keys and malformed selectors/counts fail with a nonempty error, without mutation, insertion or event. Selector must be an accessible public table with three nonnegative integer identity fields representable by `i32`. Count must be an ordinary, finite, nonnegative integer representable by the existing `i32` storage field. No string coercion, truncation, fake-record creation or alternate-key lookup.
- [x] Ordinary public inputs work from tainted addon callers without clearing caller taint. Secret whole selectors, nested identity fields and counts reject safely in secure and tainted callers, without unwrapping/declassification, mutation or event. This conservative simulator boundary is not native secret-access parity.
- [x] State changes and listeners remain local to their `WowLuaEnv`.

### Cached grounding and inference boundary

Inspected 2026-10-01: `~/.cache/wow-ui-sim/blizzard-ui/retail/AddOns/Blizzard_APIDocumentationGenerated/HousingCatalogUIDocumentation.lua:481–490` declares `HOUSING_STORAGE_ENTRY_UPDATED`, `UniqueEvent = true`, and one nonnil `entryVariantID: HousingCatalogEntryVariantID`. **It does not declare `SynchronousEvent = true`.** The inspected PTR declaration has the same distinction. Synchronous dispatch above is an implementation-inferred simulator admin-producer policy, not a user-requested or observed native event-timing guarantee.

`HousingCatalogConstantsDocumentation.lua:86–96` defines the compound variant identifier with `recordID`, `entryType` and `variantIdentifier`. Retained [12.0.5 register](../../data/project/patch-api/sources/12.0.5-register.json) rows `events-HOUSING_STORAGE_ENTRY_UPDATED-555` / `-556` rename the first argument from `entryID` to `entryVariantID` and change its type from `HousingCatalogEntryID` to `HousingCatalogEntryVariantID`. These rows establish payload shape, not native emission conditions, uniqueness/coalescing behavior or destruction policy. Cached provenance limits are recorded in the [catalog contract](housing-catalog-variants.md#cached-declaration-provenance-2026-10-01).

The admin name and explicit count input define the simulator input surface. Mutation-before-callback ordering, synchronous timing, change-only emission, error/no-op rules and conservative secret rejection are implementation-inferred simulator policies, not native behavior claims. No fabricated automatic native destroy transition is inferred from this event declaration.

## How it works

- [Catalog identity and snapshot contract](housing-catalog-variants.md).
- [Independent destroyable-count contract](housing-destroyable-count.md).
- [Existing event subsystem](../event-system.md).
- [Party admin transition pattern](party-connection.md) and [quest confirmation pattern](quest-accept-confirmation.md).

## Implementation inventory

- `tests/housing_storage_entry_updated.rs`: eleven input-only behavioral fixtures using existing Rust catalog types, actual `RegisterEvent` listeners and unchanged public catalog queries. Automatically discovered by the existing grouped `integration` harness; no Cargo target added.
- `src/c_api/c_housing/catalog.rs`: unchanged existing model types; wires shared guards and storage producer.
- `crates/sim-housing/src/c_api/c_housing/catalog/input.rs`: catalog selector/access and public integer guards extracted without changing query policy; storage input adds nonnegative validation before mutation.
- `crates/sim-housing/src/c_api/c_housing/catalog/queries.rs`: existing snapshots/count reads reuse extracted guards.
- `crates/sim-housing/src/c_api/c_housing/catalog/storage.rs`: updates only `num_stored` on the exact existing variant, releases the borrow, then synchronously publishes a rooted full-ID table on changes. No event queue or post-callback overwrite.
- `crates/sim-housing/src/c_api/c_housing/catalog/snapshot.rs`: existing full-ID serializer reused; table stays stack-rooted across field allocation and dispatch, stack top restored on dispatch success/error.
- `src/lua_api/globals/admin_party_target_helpers.rs`: reference pattern releases state borrow before `dispatch_event_now`; unchanged.
- `crates/sim-quests/src/lua_api/globals/admin_quests.rs`: reference explicit confirmation input; unchanged.
- `src/lua_api/globals/admin.rs`: registers the producer unconditionally alongside the existing unconditional catalog surface; no new profile gates, taint clearing or alternate producer path.

## Tests asserting this spec

All eleven cases first require the setter to be callable. Invalid-input `pcall` rejection cannot accidentally pass because registration is missing. Listener observations are captured and asserted after dispatch; reentrant completion is also asserted outside the callback, so swallowed callback errors cannot count as success. Rust checks exact record counts, storage values, independent destroyable counts, all dye fields, unchanged base metadata and absence of a queued duplicate event.

| Case in `housing_storage_entry_updated` | Observable contract |
|---|---|
| `changed_storage_publishes_one_full_id_after_state_before_return` | Exact one-argument full ID, changed state inside listener, decrease to zero, zero returns |
| `full_key_distinguishes_variant_and_entry_type` | Distinct variant and type transitions, independent destroyability/dyes |
| `identical_count_is_inferred_noop_with_zero_returns` | Initial/repeated same-count no event, zero returns |
| `unknown_full_keys_error_without_inserting_or_emitting` | Missing record/variant/type errors, no fake variant |
| `malformed_selectors_error_without_mutation_or_event` | Missing/wrong/fractional fields and non-table selectors reject |
| `malformed_negative_fractional_and_nonfinite_counts_error_atomically` | Missing/wrong/negative/fractional/nonfinite/out-of-range counts reject |
| `listener_can_read_and_reenter_input_before_outer_return` | Same-key and other-key nested inputs dispatch/read synchronously without retained borrow |
| `public_addon_input_preserves_caller_taint` | Public addon-created selector/count succeeds without clearing taint |
| `secret_selectors_and_counts_reject_secure_and_tainted_callers` | Host-wrapped secrets reject at whole-selector, each nested field and count boundary |
| `storage_input_and_event_are_environment_local` | Populated environments retain independent storage/listeners |
| `empty_catalog_rejects_unknown_key_without_fake_records` | Default empty model stays empty after explicit rejection |

### Proof ledger

- Initial clean checkout: `3068e48d27fa104e071397be58688b0e4f7f34e3`; inspected model already includes independent destroyable count. Existing count/variant source, fixtures, contracts and accounting remain untouched.
- `rustfmt --edition 2024 --config skip_children=true tests/housing_storage_entry_updated.rs`: exit 0 on the new test file; formatting only, not compilation or behavioral proof. Later test edits invalidate that formatting scope.
- Parent RED at tests `19dfb2674f5763815a6780fb273107b956cc63e6`: `cargo test --test integration --no-run --message-format=json`, exit 0 in 62.74s (`/tmp/patch-12.0.5-batch20-red-build-result.json`, companion build log/json). Saved bounded binary command with `housing_storage_entry_updated:: --nocapture --test-threads=1` exits 101, 0/11 PASS; every failure reaches the explicit missing-setter prerequisite, not eleven independently exercised behavior boundaries (`/tmp/patch-12.0.5-batch20-red-run.log` / `.json`). Inspected before producer implementation; not rerun.
- `rustfmt --edition 2024 --config skip_children=true` on the six changed Rust producer/guard/registration files: exit 0; formatting only, not compilation or behavioral proof.
- Producer task was format/commit only; subsequent bounded acceptance supersedes its pending-GREEN checkpoint.

### Reconciled bounded proof — 2026-10-01

[Independent report](/tmp/patch-12.0.5-housing-storage-independent-proof.md) accepts producer `5afd73d498340952f0e2a2c59ae1a718f92d5b6a`: independently inspected saved **11 storage + 24 catalog (10 count + 14 variant) + 5 quest + 28 party = 68 PASS**, not independently re-executed. GREEN integration build exit 0, 93.79s; integration SHA256 `0c01926ecb1b50d04e099647c4fd993c5f32e7043322ff179d3f7002e32dc24b`. Fresh default fmt/check each exit **0** for the hash-bound producer snapshot; later concurrent untracked `tests/housing_destroy_entry.rs` is excluded, not a current whole-worktree gate claim.

Parent `/tmp/patch-12.0.5-batch20-green-startup-run.json` records startup exit **0**, **[]**, zero errors, 4.01s; saved evidence only, not independently executed. [Canonical coverage](../../data/project/patch-api/sources/12.0.5-page-coverage.json) credits only `events-HOUSING_STORAGE_ENTRY_UPDATED-555`/`-556` for first-argument rename/full variant type via explicit admin state producer. All 362 IDs/source hash and unrelated rows remain unchanged; totals **308 pending / 40 bounded / 14 partial**. No whole-row/page completion.

| Capability | Proof level |
|---|---|
| Exact variant/type storage-only mutation, full one-argument payload, zero transition, no queued duplicate | Saved behavioral PASS |
| Reentrant same/other-key reads and mutations; zero returns; environment isolation | Saved behavioral PASS; synchronous/edge-only policy inferred |
| Invalid/unknown inputs atomic; public addon taint retained; tested host-secret boundaries rejected | Saved behavioral PASS; not native security parity |
| Rooted payload and restored stack on dispatch result/error | Source-only; no forced-GC/error-path runtime fixture |
| Storage-specific guarded or true secret-wrapped table selectors | Not independently exercised; catalog guard controls are narrower |

## Known gaps (current cycle)

- [ ] Forced-GC dispatch, dispatch-error stack cleanup and storage-specific secured/true secret-table selectors lack dedicated runtime proof.
- [ ] Native emission conditions, coalescing/uniqueness, timing, invalid-input and secret-access behavior remain unknown. No native, all-profile or whole-row/page completion credit; exact payload rows have bounded coverage only.

## Out of scope

`DestroyEntry`, automatic destruction/native emission conditions, placement, dyes mutation, destroyable-count/variant-accounting changes, filters/search refresh and all other housing producers. Count/variant fixtures and their existing accounting remain unchanged. Docs reconciliation performs no builds, checks, delegation or push; in-progress DestroyEntry tests/spec and PLAN remain excluded. Event declaration availability alone does not establish implementation on earlier profiles; test gating follows the existing 12.0.5 catalog fixtures, without adding a production feature gate.
