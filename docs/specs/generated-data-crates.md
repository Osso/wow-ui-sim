# Generated data crates

Generated Rust catalogs live under `crates/sim-data` and `crates/sim-data-profile`. The root library preserves existing catalog API paths. See [design](../wiki/design/generated-data-crates.md).

## What it must do

- [x] Preserve generated catalog bytes and observable lookup behavior when moving files between crates. The original extraction matched all 23 file hashes and passed its bounded behavior tests.
- [x] Preserve the pinned Retail 12.1.5.70391 Paladin tree (790): 233 nodes, including `110862` and excluding `81472`, `81473`, `81475`, `81500`, and `81629`.
- [ ] Compile common catalogs independently of client selection.
- [ ] Preserve atlas, global-string and aura attribute selection through forwarded features.
- [ ] Preserve root exactly-one-client validation.
- [x] Retail spell and area-name APIs return names from pinned DB2 exports and preserve missing-ID results.
- [ ] Preserve the existing spell and description rows for `171851` (Garn Nighthowl), even though the mount is no longer seeded. Restore the missing spell and description rows for `23227` (Swift Palomino), `171850` (Llothien Prowler), and `2656` (Mining Journal) from the pinned Retail 12.1.5.70391 generation.
- [ ] Generators and Docker builds use the moved files.
- [x] **VERIFIED (DB2 70391 enUS):** Every default heirloom has a matching catalog item ID, name, inventory type and icon. The original Retail and Forever journal hover must display the corresponding item title, and `C_Item.GetItemNameByID` must return the same name. Native scaled stat amounts and upgrade wording remain UNKNOWN.

## How it works

- [Crate boundary](../wiki/design/generated-data-crates.md)

## Implementation inventory

- `crates/sim-data/`: common catalogs and profession item overrides.
- `crates/sim-data-profile/`: profile-selected catalogs.
- `src/lib.rs`, `src/c_api/c_secrets.rs`: compatibility re-exports.
- `Cargo.toml`, `Dockerfile`: dependency and build context wiring.
- `tools/gen*.py`: Python generator paths, including `tools/gen_mythic_plus_season_maps.py` for the pinned Retail 12.1.5.70391 `MythicPlusSeasonTrackedMap` export.
- `crates/sim-data/data/traits.rs`: generated trait catalog and Paladin tree regression; the pinned input hashes are in `data/spell-catalog/70391-refresh-source.json`.
- `crates/sim-data/data/gen_spell_names.rs`, `crates/sim-data-profile/data/gen_area_table.rs`: Rust name-index generators.
- `crates/sim-data/data/spells.rs`, `crates/sim-data/data/spell_descriptions.rs`: generated spell metadata and description rows. The [Retail mount tooltip spec](tooltip-spell-mount-identifiers.md#retail-ui74-mount-regression) defines the consumer checks for `23227` and `171850`.
- `src/bin/wow_cli/main.rs`: path-based generator module registration.
- `src/bin/wow_cli/gen_items.rs`, `crates/sim-data/data/items.rs`, `crates/sim-data/data/item_categories.rs`: include default heirloom IDs and their pinned DB2 rows.
- `src/c_api/c_spell.rs`, `src/c_api/c_map.rs`: Retail public name lookups.
- `src/lua_api/workarounds/temporary/map_runtime_state.rs`: non-Retail area-name fallback.

## Tests asserting this spec

### Historical extraction proof

- `tests/c_item_probes.rs`, `tests/c_spell_probes.rs`, `tests/texture_atlas_regressions.rs`: 52 integration preservation cases passed.
- `tests/generated_data_refresh_coverage.rs`: one Lua refresh-manifest preservation case passed; it did not exercise Rust catalogs.
- `crates/sim-data/data/*.rs`: 37 common catalog unit tests passed.
- `crates/sim-data-profile/data/global_strings_retail.rs`: four selected-string unit tests passed.
- Six Python generator tests passed. See the [extraction proof summary](../wiki/design/generated-data-crates.md#proof-status) for the original build, hash, feature, and Docker COPY checks.

### Later tests and evidence

- `tests/heirloom_probes.rs::owned_heirloom_journal_hover_uses_collected_item_identity`: original journal hover for five previously missing IDs and one control.
- `tests/spell_api.rs::test_retail_spell_name_overrides_match_db2_rows` and `test_spell_get_spell_name_unknown`: Retail SpellName values and missing-ID behavior.
- `src/lua_api/workarounds/temporary/map_runtime_state.rs::tests::retail_area_names_match_db2_rows`: AreaTable values and unknown/nil behavior.
- `mythic_plus_season_maps.rs` is checked through the original ChallengesFrame integration test.
- `crates/sim-data/data/traits.rs::tests::test_paladin_tree_790`: VERIFIED on `a6e60ae754`: the regenerated test passed alone and the other 41 common catalog tests passed separately.

**VERIFIED (`f9368d72ee` build and test receipts):** The common catalog run passed 41 of 42 cases. The Paladin test expected the old count of 237 and found 233. Retail built the common tests without client features; PTR, Forever, Mists, and Wrath reused the same common test executable. Selected catalog tests passed for Retail (13/13), PTR (8/8), Forever (8/8), and Mists (7/7); Wrath was compile-only. The selected dependency files record atlas, global-string, and aura inputs. A compile-only harness for the root profile selector accepted five single-profile cases and rejected zero profiles and all ten pairs among those five.

**VERIFIED (70391 source join and regeneration receipts):** All 13 Trait CSV hashes matched the pinned manifest. The ordered node IDs matched the catalog for all 196 trees (11,878 nodes). Compared with the old Paladin grouping, tree 790 added `110862` and removed `81472`, `81473`, `81475`, `81500`, and `81629`, leaving 233 nodes. The regenerated file hash matches `86db5def72`; this verifies the generated output, not a test pass.

**VERIFIED (local `handoff/dots/generated-data-f9368d72ee/spell-delta.json`):** The recorded 70391 generation adds `23227`, `171850`, and `2656` to both spell catalogs, drops `171851` from both, and changes no other existing rows. The drop is an observed generator result, not an approved catalog removal. The existing `171851` description is `Summons and dismisses your Garn Nighthowl.` The generated `2656` description is `Access info about mining skills, deposits, and specializations. Also manage your mining equipment.` These are simulator catalog strings, not native tooltip observations.

## Known gaps (current cycle)

Common catalog independence, profile forwarding, exactly-one-client validation, and generator/Docker path wiring remain unchecked: the audit evidence does not replace dedicated committed regressions for those requirements.

## Out of scope

Other crate cuts, test-harness restructuring, data regeneration, pushes and runtime changes.
