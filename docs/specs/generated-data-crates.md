# Generated data crates

Generated Rust catalogs live under `crates/sim-data` and `crates/sim-data-profile`. The root library preserves existing catalog API paths. See [design](../wiki/design/generated-data-crates.md).

## What it must do

- [x] Preserve generated catalog bytes and observable lookup behavior when moving files between crates. The original extraction matched all 23 file hashes and passed its bounded behavior tests.
- [x] Preserve the pinned Retail 12.1.5.70391 Paladin tree (790): 233 nodes, including `110862` and excluding `81472`, `81473`, `81475`, `81500`, and `81629`.
- [x] Compile common catalogs independently of client selection.
- [x] Preserve atlas, global-string and aura attribute selection through forwarded features.
- [x] Preserve root exactly-one-client validation.
- [x] Retail spell and area-name APIs return names from pinned DB2 exports and preserve missing-ID results.
- [x] Preserve the existing spell and description rows for `171851` (Garn Nighthowl), even though the mount is no longer seeded. Restore the missing spell and description rows for `23227` (Swift Palomino), `171850` (Llothien Prowler), and `2656` (Mining Journal) from the pinned Retail 12.1.5.70391 generation.
- [x] The atlas, atlas element and global string tables of Retail, PTR and Forever are direct `phf::Map` data, with the hash key, displacements, entry order and values that `phf_map!` gives.
- [ ] Generators and Docker builds use the moved files.
- [x] **VERIFIED (DB2 70391 enUS):** Every default heirloom has a matching catalog item ID, name, inventory type and icon. The original Retail and Forever journal hover must display the corresponding item title, and `C_Item.GetItemNameByID` must return the same name. Native scaled stat amounts and upgrade wording remain UNKNOWN.

## How it works

- [Crate boundary](../wiki/design/generated-data-crates.md)

## Implementation inventory

- `crates/sim-data/`: common catalogs and profession item overrides.
- `crates/sim-data-profile/`: profile-selected catalogs.
- `crates/sim-data-profile/src/native_widget.rs`: native methods and parents of each widget type, from `tools/gen_widget_methods.py`. The Wrath list is empty. No runtime code reads it yet.
- `src/lib.rs`, `src/c_api/c_secrets.rs`: compatibility re-exports.
- `Cargo.toml`, `Dockerfile`: dependency and build context wiring.
- `tools/gen*.py`: Python generator paths, including `tools/gen_mythic_plus_season_maps.py` for the pinned Retail 12.1.5.70391 `MythicPlusSeasonTrackedMap` export.
- `crates/sim-data/data/blizzard/traits.rs`: generated trait catalog and Paladin tree regression; the pinned input hashes are in `data/project/spell-catalog/70391-refresh-source.json`.
- `crates/sim-data-profile/data/project/gen_area_table.rs`: Rust name-index generator. `tools/gen_spell_table.py`: names, icons and attributes of all spells of each client ([client spell table](client-spell-table.md)).
- `crates/sim-data/data/blizzard/spell_descriptions.rs`: generated description rows. The [Retail mount tooltip spec](tooltip-spell-mount-identifiers.md#retail-ui74-mount-regression) defines the consumer checks for `23227` and `171850`.
- `src/bin/wow_cli/direct_maps.rs`: writes `phf_map!` tables as direct data (`wow-cli generate direct-maps FILE…`); `generate atlas` uses it. The Classic tables still use the macro.
- `src/bin/wow_cli/main.rs`: path-based generator module registration.
- `src/bin/wow_cli/gen_items.rs`, `crates/sim-data/data/blizzard/items.rs`: include default heirloom IDs and their pinned DB2 rows.
- `src/c_api/c_spell.rs`, `src/c_api/c_map.rs`: Retail public name lookups.

## Tests asserting this spec

### Historical extraction proof

- `tests/c_item_probes.rs`, `tests/c_spell_probes.rs`, `tests/texture_atlas_regressions.rs`: 52 integration preservation cases passed.
- `tests/generated_data_refresh_coverage.rs`: one Lua refresh-manifest preservation case passed; it did not exercise Rust catalogs.
- `crates/sim-data/blizzard/data/*.rs`: 37 common catalog unit tests passed.
- `crates/sim-data-profile/data/blizzard/global_strings_retail.rs`: four selected-string unit tests passed.
- Six Python generator tests passed. See the [extraction proof summary](../wiki/design/generated-data-crates.md#proof-status) for the original build, hash, feature, and Docker COPY checks.

### Client selection regressions

**VERIFIED (`5638c22963`):** The three Python tests passed for the five profiles below. The feature checks complement the common executable reuse measured at `f9368d72ee`.

| Boundary | Test | Assertions |
|---|---|---|
| Linux Cargo resolution | [`tools/test_client_selection.py`](../../tools/test_client_selection.py) | Locked, offline root metadata for `x86_64-unknown-linux-gnu`, with default features off and `sound,gui,casc` plus one of Retail, PTR, Forever, Mists, or Wrath. Asserts an empty feature set on `sim-data` and the exact forwarded feature set on `sim-data-profile` for each client. This checks resolution, not standalone compilation of `sim-data`. |
| Isolated root selector compile | `tools/test_client_selection.py` | Compiles the actual `src/client_profile.rs` from a harness with `rustc --emit=metadata`. Asserts the expected `ACTIVE` and empty stderr for each of the five Cargo-resolved root feature sets. Asserts the exactly-one-profile diagnostic for an empty feature set and all ten pairwise unions of those sets. The invalid cases are direct `rustc` probes, not Cargo resolutions or simulator builds. |
| Catalog behavior | [`crates/sim-data-profile/tests/catalog_selection.rs`](../../crates/sim-data-profile/tests/catalog_selection.rs) | Asserts shared atlas element and geometry lookups and a Forever-only entry that is absent on the other clients, and the rows of the Mists and Era atlas exports. Asserts distinct `WORLD_MAP` and `WOWHACK_STAT_LINE_MANA` result pairs for all five clients. With `aura-containers`, asserts raw aura flags for both bits, each bit alone, and neither bit. |

**VERIFIED (`1cfe2e162a`):** `catalog_selection` passed three exact tests each on Retail, PTR and Forever and two on Mists, which has no aura table. Wrath compiled without warnings; its lookups were not executed.

**VERIFIED (`c0a664d408`):** `tools/tests/test_gen_mythic_plus_season_maps.py` reproduced all 119 pinned rows byte-for-byte at the common crate path in an isolated directory. The seven `tools/tests/test_gen_cvar_info.py` tests passed, including the selected crate output path and check-mode behavior.

### Later tests and evidence

- `tests/heirloom_probes.rs::owned_heirloom_journal_hover_uses_collected_item_identity`: original journal hover for five previously missing IDs and one control.
- `tests/spell_api.rs::test_retail_spell_name_overrides_match_db2_rows` and `test_spell_get_spell_name_unknown`: Retail SpellName values and missing-ID behavior.
- `tests/c_map_api.rs::retail_area_names_match_db2_rows`: AreaTable values and unknown/nil behavior.
- `mythic_plus_season_maps.rs` is checked through the original ChallengesFrame integration test.
- `crates/sim-data/data/blizzard/traits.rs::tests::test_paladin_tree_790`: VERIFIED on `a6e60ae754`: the regenerated test passed alone and the other 41 common catalog tests passed separately.

**VERIFIED (`f9368d72ee` build and test receipts):** The common catalog run passed 41 of 42 cases. The Paladin test expected the old count of 237 and found 233. Retail built the common tests without client features; PTR, Forever, Mists, and Wrath reused the same common test executable. Selected catalog tests passed for Retail (13/13), PTR (8/8), Forever (8/8), and Mists (7/7); Wrath was compile-only. The selected dependency files record atlas, global-string, and aura inputs. A compile-only harness for the root profile selector accepted five single-profile cases and rejected zero profiles and all ten pairs among those five.

**VERIFIED (70391 source join and regeneration receipts):** All 13 Trait CSV hashes matched the pinned manifest. The ordered node IDs matched the catalog for all 196 trees (11,878 nodes). Compared with the old Paladin grouping, tree 790 added `110862` and removed `81472`, `81473`, `81475`, `81500`, and `81629`, leaving 233 nodes. The regenerated file hash matches `86db5def72`; this verifies the generated output, not a test pass.

**VERIFIED (`3c95c9b2b5`):** The generator retains `171851` independently of the current mount list. The 70391 replay added `23227`, `171850`, and `2656` without changing any prior keyed spell, description or first effect. Spell power remained byte-identical. `tests/c_spell_probes.rs::pinned_mount_and_mining_spells_keep_their_names_icons_and_descriptions` passed on Retail, PTR and Forever. The two Retail `ui_fix_74` Mount Journal hovers showed the generated descriptions. These checks establish simulator behavior, not native wording.

## Known gaps (current cycle)

The two Python generator fixtures do not verify every generator or the final Docker image. The Linux metadata tests do not establish client startup or native parity.

## Out of scope

Other crate cuts, test-harness restructuring, data regeneration, pushes and runtime changes.
