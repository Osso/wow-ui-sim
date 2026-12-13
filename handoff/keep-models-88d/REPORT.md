# keep-models-88d report

## Head and scope

- Branch `lane/keep-models-88`, base `bc52de85c7`, start head `f4ba4bb177`.
- New commits on this lane (not pushed):
  - `e3293ae86e` narrow Rust models to Retail/Forever; restore base on other profiles.
  - `2f4cd5c2f6` bind group-buff push result before state push.
  - `6856c8b7b7` keep merchant-item tooltip on base mapping in extended-cost selector.
  - `1fd7801189` restore merchant filter bootstrap-fallback entries (base).
- Final verified head for code: `1fd78011897b95e77febae333feaad17d9d48058`
  (this report commit follows; no `src/` or `tests/` change after it).
- Decision applied: every profile other than Retail and Forever has
  publication and behavior identical to base `bc52de85c7` (PTR, Mists,
  Wrath, Era, Anniversary). Rust models kept only on Retail/Forever.

## What changed

1. Merchant (`GetMerchantItemID`, filter trio): base gates restored.
   Rust trio only on Retail/Forever (`merchant_filter.rs`).
   `merchant_filter_state.rs` restored byte-identical to base (Ptr:
   Lua-local pair + inferred reset; Mists/Wrath/Era/Anniversary:
   Lua-local pair, no reset, no `GetMerchantItemID`). Removed the
   widening tests (`merchant_item_id_unfiltered_on_mists_era_anniversary`,
   Ptr Rust-trio legs). `GetMerchantNumItems` restored to base
   filtered-length form; `merchant_item_id` tooltip helper restored
   to base gate (Forever filtered, others raw; comment-only diff).
2. PTR merchant cost identity: with base restored, Retail/Forever
   affordability (`merchant_affordability.rs`) and merchant-cost
   tooltip (`c_tooltip_info_merchant_cost.rs`) now resolve through
   the same filtered visible row (`visible_merchant_item`); other
   profiles keep raw-index base behavior. Regression:
   `merchant_filtered_index_agrees_for_extended_cost` (keep_models_88)
   and `merchant_filtered_extended_cost_follows_visible_row`
   (merchant_purchases, real open/filter/update route) with an
   extended cost on the second offer.
3. Group buffs: `registers_group_buff_settings` back to
   Retail/Forever only. Rust readers reverted to base array form
   (keyed fields removed from `GroupBuffSettings`); functions split
   to ≤30 lines (`stored_alert_rows`, `store_alert_rows`,
   `alert_row_table`, `read_alert_row`). PTR restored byte-identical
   to base: `unit_auras_state.rs` whole-table Lua storage and
   `src/ptr/compat_bootstrap.lua` delegates/fallback, so mixed keyed
   and array tables round-trip unchanged.
4. `inBattleMap`: always a boolean when returned (declarations mark
   it `Nilable=false`). Base semantics restored: 7-arg admin call
   defaults to `false` (INFERRED documented admin default, kept with
   label in code/spec); optional explicit 8th argument overrides.
   POI gates restored to base (`client-retail`/`client-wowforever`
   cfg in `c_api/mod.rs`, `admin.rs`, `gossip_info.rs`,
   `sim_substates/mod.rs`); `gossip_poi_defaults.rs` comment restored.
5. Tests drive real-opener routes on Retail/Forever: merchant
   open/filter/hover (`forever_visible_ui_42`, `merchant_filter`,
   `merchant_purchases`), POI map/pins
   (`api_gaps_45_consumers::world_map_gossip_pins_crop_two_sprite_indices`),
   group-buff layout manager (`retail_ui32_cooldown` fixture
   `ui32_cooldown.lua`, plus `c_unit_auras_admin` AuraUtil consumer).
   Empty-pass Mists tests removed; Mists/Wrath/Era/Anniversary keep
   positive base-publication assertions. `keep_models_88.rs` split by
   profile cfg with ≤30-line functions.
6. Specs updated to narrowed scope: `merchant-filter-globals.md`,
   `gossip-poi-lookup.md`, `group-buff-settings.md`.

Residual diffs versus base in `src/` (all Retail/Forever-gated or
compile-only): POI `inBattleMap` default/override, merchant visible-row
mapping in affordability/cost tooltip, `registers_group_buff_settings`
helper (Retail/Forever), group-buff function extractions (behavior
unchanged), tooltip-helper comment, POI comment, and the pre-existing
`aura-instance-enumeration` cfg gates in `c_unit_auras.rs` from earlier
lane commits (enumeration helpers; no registration change).

## Verification (final head, `--exact`, each log records SHA + binary sha256)

Slot 3 claimed as `keep-models-88d` (`.owner` absent +
`| ADD:` capacity, `CAPACITY_ID=keep-models-88d`); released after use.
Cvars isolated per run (`XDG_DATA_HOME` child copy of
`/home/osso/.local/share/wow-sim/cvars.json`); original sha256
`38127b9ebadb7d64a82ea17a43be197328d5a075bd9be7b3a0694bf4c4ffdc10`
unchanged before/after. `cargo fmt --check` clean.

- Retail: 20/20 selectors `1 passed; 0 failed` at `6856c8b7b7`
  (keep_models lane 8, api_gaps_45 pins, merchant_filter 2,
  merchant_purchases 2 inc. new extended-cost, tooltip_merchant_cost 3,
  cooldown group-buff 2, c_unit_auras_admin consumer, retail_ui32_cooldown),
  plus 11/11 re-run at final head `1fd7801189` incl.
  `recently_moved_startup_defaults_are_not_runtime_bootstrap_fallbacks`.
  Logs: `logs/retail/`, `logs/retail-final/`.
  Binaries: integration `740009deb3de7fb8eb37879ab87baaef53fb15f8204fbc6158bc58e0231f64b1`
  (6856c8b7), final `eb225fe41c2632ac82fcb72d75b846ec14c1f3fb0164b677ab63e29fc66a7bd8`.
- Forever: 17/17 `1 passed; 0 failed` at `6856c8b7b7` (lane 8,
  pins, merchant_filter 2, forever_visible_ui_42 hover 2, tooltip cost
  forever, cooldown 2, aura consumer). Logs: `logs/forever/`.
  Binary: `a50c0afbe0c6a2600b338dcaa27943f1fe679f74a97d467feda339c9c1d28462`.
- PTR: 6/6 integration + lib bridge `test_patch_12_1_group_buff_bridges`
  `1 passed; 0 failed`. Logs: `logs/ptr/`.
  Binaries: integration `d8c34d8bac1b1e5e933a583cf0946e0f8c19aef2b41f8137fd97bf3a749b4bf9`,
  lib `e6cf95ea7580c2d627a537f413aad9d5bd7b09a41e1568ffe30cb868bb2f8796`
  (slot receipt `stale-artifacts` on uncertified fresh dylib after
  cargo returncode 0; compiled binary run directly, noted in log).
- Mists: 3/3 `1 passed; 0 failed`. Logs: `logs/mists/`.
  Binary: `994940e642c872cbbb1d27c810d65964150e806832bcb5aa19d9ae497c4cfbaf`.
- Wrath: `cargo check --lib --tests` Success, 0 warnings.
  Log: `logs/misc/wrath-cargo-check.stderr.log`.
- Stock lua-errors (`--no-addons --no-saved-vars`, isolated cvars):
  Retail `[]`, Forever `[]`, PTR `[]`, Mists `[]` (stdout exactly `[]`).
  Logs: `logs/lua-errors/`. wow-sim binaries listed in `logs/binaries.txt`.

Counts: Retail 20 + 11 final-head, Forever 17, PTR 7, Mists 3,
Wrath check clean, lua-errors 4/4 `[]`.

## Slot and disk note

Capacity held at disk 158 GiB (<160 GiB floor). Freed 15.23 GiB inside
slot 3 only by removing `debug/build/wow-ui-sim` and
`wow-ui-sim-dylib` units modified over 6 hours ago (424 units;
receipts/text evidence preserved). Manifest: `logs/prune-manifest.txt`.
No other slot was pruned.

## Release state

Committed, not pushed. Slot released and worktree removed after this
report commit (see final message for the report SHA).

Log preservation: `*.log` is gitignored in this repo, so the raw logs
live in `logs/<profile>/` alongside per-profile `logs/<profile>.tar.gz`
archives (sha256 in `logs/archives.sha256`); the archives are the
committed evidence, the loose logs are the extracted form.
