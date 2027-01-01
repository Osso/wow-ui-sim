# Forever Camelot catalogs and shipped scenario

Forever 1.60.1.70707 uses the Camelot-specific trait, class, challenge, renown and map catalogs and a Westfall example character instead of Retail fixtures. Simulator-local config IDs and progression rules are INFERRED, not claimed native values.

## What it must do

- [x] Selecting each of the three Legacy trees displays its own database nodes and its own spent-points count. Currency 4225 is shared, while `spentInTree` belongs to the selected tree.
- [x] Legacy Challenges displays original category and challenge cards for both empty and matching searches; nonmatching categories disappear. Completed records precede incomplete records in a category.
- [x] The Legacy reward track displays its four pinned reward milestones (15, 25, 40, 55), and the earned indicators reflect supplied renown.
- [x] Paladin and Mage show their class-specific Camelot tree, atlas and no hero subtree content with this pinned catalog.
- [x] The shipped Forever character displays level 20, Westfall and two Westfall quests, and wears era-appropriate item IDs. Retail defaults remain unchanged.

- [x] The original Camelot currency list and bag tracker use the 70707 visible currency categories, names, icon IDs and authored Westfall balances; hidden currencies are not list rows.
- [x] The original Vanilla-style group finder uses the 70707 activity/category/group identities and inclusive suggested level ranges. At level 20 it displays Dungeons, Quests & Zones, Battlegrounds and Custom; raids require level 60.
- [x] Selecting Copper Chain Pants (2662) and Rough Sharpening Stone (2660) in the original crafting page completes the spell and item load callbacks and displays the correct output name and icon, and positions the favorite control inside the crafting pane.

## How it works

- [Camelot catalog investigation](../wiki/investigations/forever-camelot-catalogs.md)

## Implementation inventory

- `src/c_api/forever_talents/` — Forever trait nodes, entries, definitions, spells, currency and class identity.
- `src/lua_api/globals/missing_surface/traits*` — existing trait query projection over profile catalogs.
- `crates/sim-data-profile/data/achievement_catalog_wowforever.rs` — Camelot challenge catalog.
- `crates/sim-quests/src/lua_api/globals/missing_surface/achievement_info*` — challenge membership, ordering and search.
- `crates/sim-base/src/c_api/c_major_factions/legacy_track.rs` — reward levels and reward metadata.
- `crates/sim-base/src/lua_api/state/shipped_scenario.rs`, `src/lua_api/state/defaults/maps*`, `crates/sim-base/src/lua_api/sim_substates/quest_log.rs`, `src/items.rs` — example character and map/quest/equipment catalogs.

- `src/lua_api/globals/currency_data.rs` — profile-selected currency list and seeded metadata.
- `crates/sim-base/src/lua_api/state/defaults/lfg/forever.rs` — exact category, group and activity rows; `crates/sim-base/src/lua_api/state_defaults.rs` supplies corresponding example listings.
- `src/spell_lookup.rs` — the client rows of the recipe spells for the original asynchronous form loader.

## Tests asserting this spec

- `tests/forever_legacy_tree.rs`
- `tests/forever_legacy_challenges.rs`
- `tests/forever_legacy_rewards.rs`
- `tests/forever_class_talent_identity.rs`
- `tests/forever_shipped_scenario.rs`

- `tests/blizzard_token_ui_loads.rs` — original currency and bag projections.
- `tests/forever_lfg_vanilla_style_apis.rs` — original listing category and bracket selection.
- `tests/professions_api.rs` — original crafting selection and output item projection.

## Known gaps (current cycle)

- [ ] Native config ID, seasonal achievement visibility flags and exact trait/renown entitlement lifecycle remain UNKNOWN (R88h96–h99).
- [ ] Seven trait spell IDs have no matching SpellName or SpellMisc records in the 70707 CSV exports. The exact list is in `camelot-traits-provenance.json`.

## Out of scope

- Bank capacity is owned by the separate bank lane; native per-tab capacity remains unknown.
- Rendering geometry and map art are separate from the data and identity contract.
