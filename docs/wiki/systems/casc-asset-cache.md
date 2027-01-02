# CASC asset cache

Updated bounded source136 model proof: [owning contract](../../specs/casc-loading.md), [central receipt](../../baselines/README.md#verified-scoped-receipts--2026-10-15). This does not cover the pending import/event changes or native/cross-profile/full-parent acceptance.

The simulator reads textures and fonts from a live WoW install via three stacked caches. Each layer has a distinct purpose, lifetime, and on-disk location; this page explains what they cache, how they're wired together, and the measured cost of hits and misses.

## Cache layers

| Layer | Stores | Location | Built / refreshed by | Lifetime |
|---|---|---|---|---|
| FDID resolution | `fdid → (content_key, encoding_key)` | `~/.cache/asset-resolver/casc/<product>/<build-key>/resolution.sqlite` (~85 MB, ~1.87 M rows) | `asset-resolver` on first miss or stale cache; `casc_refresh` can prewarm it | Persistent across processes; rebuilt when WoW patches |
| BLP byte cache | Extracted BLP files keyed by resolved content key and listfile path | `~/.cache/wow-ui-sim/casc-extract/by-content/<ckey>/<Interface/...>.blp` | CASC extraction or matching legacy bytes | Persistent across builds with identical content |
| Crop cache | Persistent decoded atlas subregions | `~/.cache/wow-ui-sim/crop-cache/by-content/<ckey>/` when known, original root otherwise | TextureManager on first crop | Persistent across builds with identical content |
| Blizzard UI source cache | Extracted Blizzard Lua/XML/TOC source files | `~/.cache/wow-ui-sim/blizzard-ui/<profile>/AddOns/<Blizzard_...>` | `wow-cli casc sync-blizzard-ui` or GUI startup when the cache is missing | Persistent across processes; guarded by `.wow-ui-sim-blizzard-ui-complete` |
| In-memory texture cache | `TextureData` (decoded RGBA) keyed by normalised wow path | `TextureManager::cache` | `TextureManager::load` on first hit | [Per manager; shared by environment-associated setters/renderers](texture-source-resolution-cache.md) |

The resolution sqlite is generated cache data, not repo data. wow-ui-sim constructs `asset-resolver` with an explicit cache root: `$ASSET_RESOLVER_CACHE_DIR` when set, otherwise `$XDG_CACHE_HOME/asset-resolver` or `~/.cache/asset-resolver`. The path is product/build-key scoped so retail, classic, and future patch builds do not overwrite each other. Runtime loading no longer depends on `GAME_ENGINE_SHARED_ROOT` or a sibling game-engine checkout.

For non-pinned products, `692e36936`/`4eb32befa` select the requested product from installation `.product.db` through cascette's shared parser: exact product code, version field 7, active build key field 14, and optional install key field 16. It does not consult `.build.info` as an authority, fall back to another product, or write installation metadata. This is simulator selection policy, not native launcher behavior or a complete-content guarantee.

Without the resolution sqlite, first CASC use reads the selected local build config, extracts fresh `root.bin` and `encoding.bin` from the WoW install into the cache directory, and builds the sqlite. Warm starts become a single `Connection::open` plus per-FDID sqlite SELECTs.

**VERIFIED (Retail 70961):** FDID 6375814 had a 512×1024 BLP in the old unscoped extract cache while a cold resolution-cache rebuild and fresh archive extraction produced a 1024×1024 BLP. The same path alone did not identify the content. Root-resolved content keys now select immutable extracts and crops, and legacy bytes are validated before reuse under a known key.

**VERIFIED (Forever 70959):** root CKey `bbc553b64b4f6651ca3a60c21d31f631` maps to EKey `f62d4bbd5ad37e073fd8b6415d66f11d`, which is in the configured CDN file index but absent from installed local .idx files. A build-only namespace discarded the unverified legacy extracts and lost most UI chrome. When no current key is available, preserve existing bytes and issue one root diagnostic per process. Retire this rule when the root is reliably resident locally; do not download it automatically.

**VERIFIED (Forever 70707):** a separate atlas metadata mismatch made the Camelot character stats pane report a visible extent of zero. The pane anchors to `UI-Character-Info-Stat-StoneBG3`, which was absent from the former 69913 atlas export. The pinned 70707 atlas metadata provides the required 233×60 dimensions (element 37737). See [the Forever atlas contract](../../specs/forever-atlas-data.md).

## Install path settings

Before the resolver caches an install path, enabled CASC startup resolves the path for the active product and writes it back to `WOW_INSTALL_PATH`. The order is `WOW_INSTALL_PATH`, `WOW_DATA_PATH`, a stored entry, then the resolver's own detection (Windows Agent `product.db` and built-in candidates). Every candidate must contain `Data/data`.

Stored entries live in `<platform config dir>/wow-ui-sim/install-paths.json` and are keyed by CASC product (`wow`, `wowxptr`, `wowf`, `wow_classic`, `wow_classic_era`). Each entry has an optional `install_path` (install root) and `data_path` (`Data`). A valid CLI or environment path and a detected path are stored on that launch, so the environment variable is only needed when the install moves. An invalid stored entry is reported and skipped, and an unreadable or missing settings file never stops startup. `WOW_SIM_CASC=0` leaves both settings and resolver state untouched. See [install path settings](../../specs/wow-install-path-settings.md).

## GUI preparation

Before `run_iced_ui`, enabled CASC startup opens or builds the resolution cache, then forces the community lookup catalog to initialize with an empty-path query. The dependency has no catalog-preparation API; this query does not extract an asset and should be replaced if one becomes available. `WOW_SIM_CASC=0` and a missing install skip both steps.

Historical cold evidence from `/tmp/wow-character-bug/cold-gui/` on September 24, 2026 recorded a 19.6-second resolution-cache build after post-load workarounds at 17.5 seconds and before font initialization at 47.0 seconds. A separate first-draw trace attributed 7.3 seconds of texture work (8.7 seconds total) to the first community-catalog lookup; commit `79382f3b6` moves that lookup before GUI drawing. This remains historical, different-revision cold-GUI timing.

At `4eb32befa`, `gui_resolution_cache_preparation` passed 1/1 in 12.80 seconds: an isolated process builds a cold cache, reuses it warm without changing `resolution.sqlite`, skips preparation when disabled, and reports an enabled-CASC preparation failure. Current default-install-selected GUI evidence has no `WOW_INSTALL_PATH`, `WOW_DATA_PATH`, or `WOW_PRODUCT`, but intentionally uses isolated XDG plus a fresh `ASSET_RESOLVER_CACHE_DIR` resolver/catalog SQLite. It links the actual community CSV and 1,460 other extracted UI assets, so it does not measure fully cold all-assets startup. CASC built 1,441,761 entries in 7.8s before font initialization at 17.447s. First draw stalled 850.4ms (14.4ms quads, 11.0ms textures, 825.0ms other); no later observed draw exceeded 500ms, including after excluded local FDID `2447783` extracted after GUI. This is one bounded trace, not a universal stall-free claim.

## Lookup flow

```
TextureManager::load(wow_path)
  ├─ in-memory hit?         → return TextureData     [≈ 2 µs]
  ├─ reusable CPU negative? → return miss          [source-cache system below]
  ├─ resolve_path(normalised)
  │    ├─ addon dir?        → file path
  │    ├─ try_casc_resolve
  │    │    ├─ asset_resolver::lookup_path           (listfile, multiple ext candidates)
  │    │    ├─ out_path.exists()?                    [BLP cache hit → return path]
  │    │    └─ asset_resolver::ensure_cached(fdid)
  │    │         ├─ first call per process: init CASC
  │    │         │    ├─ Installation::open + initialize  (load 45 .idx + open .data archives)
  │    │         │    └─ open/rebuild resolution sqlite   (cache hit, or root/encoding refresh)
  │    │         ├─ resolve_fdid(fdid)               (sqlite SELECT → encoding key)
  │    │         ├─ read_file_by_encoding_key        (archive read + BLTE decompress)
  │    │         └─ write to out_path                (BLP cache populated)
  │    └─ extracted-Interface fallback under <wow>/_retail_/BlizzardInterfaceArt
  └─ load_texture_file(path) + insert in-memory cache
```

The [source-cache system](texture-source-resolution-cache.md#lookup-and-identity) owns CPU-negative metadata validation and invalidation.

`Installation::initialize` does **not** parse `root.bin` or `encoding.bin` on warm starts — that work is delegated to the resolution sqlite. If the sqlite is missing or stale, `asset-resolver` rebuilds it once from the current local CASC build.

### Without an install

`TextureManager` then reads the BLP byte cache only and never writes to it. The [texture contract](../../specs/casc-loading.md#texture-resolution) owns the version order. Two caches stay out of this path: unscoped persistent crops, because they can come from another version than the cached file, and the external listfile catalog, because opening it writes its own index. A file that only the external catalog can map from a FileDataID therefore stays missing. Fonts have a separate cache (`~/.cache/wow-ui-sim/fonts`), which is also read without an install and then never written.

## Measured costs

Numbers below are from `examples/casc_bench.rs`, run on the dev workstation against `/syncthing/World of Warcraft` with `target/release` and the resolution sqlite warm:

```
probe                                              CASC extract  disk cache  mem cache
---------------------------------------------------------------------------------------
UI-Panel-Button-Up      (128×32, includes init)      302.17 ms      1.16 ms    1.7 µs
UI-DialogBox-Background (64×64)                        1.84 ms    701.8 µs    2.4 µs
INV_Misc_QuestionMark   (64×64)                       11.15 ms      1.14 ms    1.9 µs
UI-Panel-MinimizeButton (32×32)                        1.62 ms    904.2 µs    1.9 µs
WorldMap/GEAR_64GREY    (64×64)                       13.40 ms      1.15 ms    2.3 µs
UI-Tooltip-Background   (64×64)                       13.23 ms      1.25 ms    2.4 µs
UI-Backpack-EmptySlot   (64×64)                       18.81 ms      1.01 ms    1.1 µs
UI-StatusBar            (64×8)                         8.77 ms      1.03 ms    1.8 µs
---------------------------------------------------------------------------------------
average (incl. init)                                   46.37 ms      1.04 ms    1.9 µs
average (excl. first)                                   9.83 ms      1.06 ms    2.0 µs
```

Breakdown by layer:

- **CASC init** (one-time per process, first extract only): ~300 ms. Loads 45 `.idx` files, opens 190 GB of `.data` archives via mmap, opens the resolution sqlite. Independent of the asset being requested.
- **CASC per-file extract** (steady state): ~10 ms typical. Sqlite SELECT (sub-µs) + index lookup + archive read + BLTE decompress + disk write.
- **BLP cache hit** (file present, fresh `TextureManager`): ~1 ms. Listfile lookup + `out_path.exists()` + read + image-blp decode.
- **In-memory hit**: ~2 µs. HashMap lookup.

The BLP byte cache is roughly **10× faster** than re-extracting steady-state, and ~300× faster than the very first asset of the process. Once populated (`~/.cache/wow-ui-sim/casc-extract/`, currently 672 MB / 1747 files), the simulator can avoid CASC init entirely for any startup that touches only assets already on disk.

## Blizzard UI source cache

`data/blizzard/blizzard-ui-files/<profile>.txt` manifests list the Blizzard UI source files for each supported profile. The retail manifest mirrors the complete Gethe `live` AddOns tree, including `Classic/` and `Mainline/` family variants; this preserves source inventory even though retail runtime `[Family]` substitution selects `Mainline`. For CASC-backed profiles, `wow-cli casc sync-blizzard-ui` resolves each active-profile manifest entry as `Interface/AddOns/<entry>`, extracts it from the active CASC product into `~/.cache/wow-ui-sim/blizzard-ui/<profile>/AddOns`, and preserves Blizzard's original addon/file casing on disk. The bundled limited listfile is generated from the union of those profile manifests plus tracked `data/project/listfile-overrides.csv` rows for paths missing from the upstream community listfile or requiring canonical display casing.

Retail/Classic sync, excluding Wrath UI source and the Forever non-resident case below, tries local install archives first through `asset-resolver`. Local index readers select the highest numeric generation per affected bucket; 69977 evidence identifies `ac` as the newest base entry for the affected buckets, not as a universal directory-name rule. They must not let enumeration choose `aa`, merge/rescue older generations, or fabricate a fallback. If active root/encoding metadata resolves an FDID but the local streaming install lacks that archive chunk, sync downloads the authoritative CASC blob by encoding key through `Osso/casc-extract`. See [[casc-local-index-generations]] for the confirmed 69977 failure boundary.

PTR 12.1.5 is intentionally separate: no matching local `wowxptr` install exists. Its committed `data/blizzard/blizzard-ui-builds/ptr.json` maps the exact `wowxptr` build/config and Gethe `ptr2` revision to CDN archive ranges. Sync validates each range's BLTE encoding key and decoded content key before writing it. This is a build-specific source-acquisition route, not generic TVFS support; it neither labels local `wowt` content as PTR nor falls back to Gethe file bytes.

Wrath uses the separate pinned source route described in [client profiles](client-profiles.md#runtime-cache), not CASC UI-source extraction. Asset CASC selection is unchanged.

The GUI startup path selects a cache only when its completion marker and required files pass validation. **VERIFIED (source and synthetic temp-cache tests):** Retail and PTR also require byte-exact provenance for the active pin. Stale or missing provenance rejects the cache; normal runtime startup follows its existing sync path, while unit-test startup stays fail-fast and names `wow-cli casc sync-blizzard-ui` as the recovery command. Other profiles keep their existing provenance policy. The old `Interface/BlizzardUI` symlink and `vendor/wow-ui-source` checkout are not part of runtime discovery.

### Forever mapped, non-resident sources

The [bounded contract](../../specs/casc-loading.md#forever-mapped-non-resident-ui-sources) permits Gethe only after the active enUS root and encoding map a manifest FDID to a CKey/EKey and `Installation::has_encoding_key` finds no current local index entry. This addresses streamed UI files such as FDID 8379893 in build 1.60.1.70532. It does not repair missing mappings, decode failures, or other profiles.

`src/blizzard_ui_sync/gethe_missing.rs` reads immutable blobs with `git show <revision>:<path>` from the existing `wow-ui-sim/wow-ui-source-git/forever` cache. This is the Git cache used by the manifest generator, not its mutable `wow-ui-source/forever` export. `data/blizzard/blizzard-ui-builds/wowforever.json` pins revision `ca8368f2f2380cbe696854f7f2646387c278a61b`, following the existing PTR/Wrath committed pin convention. The pin and that revision's `version.txt` must equal the installed build version. No downloader or source-tree mutation is added.

Raw bytes must have MD5 equal to the CASC CKey before the output file is written; line-ending differences are failures. Each substituted file adds a `gethe_file=` JSON line to the existing cache provenance, with path, FDID, CKey, revision and source `gethe`. Identity comparison allows those records only after the exact profile/build/manifest/pin header. Each sync reconstructs the records and rechecks substituted bytes; resident entries use the existing CASC cache path without reading Gethe. The completion marker is written after successful sync, not after source selection.

Retirement: remove this route and pin when the supported local acquisition path supplies the full current Forever manifest reliably, then recapture the stock startup baseline. Static fixtures cover verified substitution, exact hash/version failures, resident isolation, immutable revision reads and provenance identity. Runtime RED/GREEN and offline stock startup remain pending; static staging is not residency or startup acceptance.

### Bundled limited listfile

`tools/gen_limited_listfile.py` stores ordinary community rows with normalized lowercase paths. `data/project/listfile-overrides.csv` is authoritative: an override replaces the source display path for both normalized path and FDID resolution while preserving slash-normalized canonical casing. Generated rows sort by normalized path, keeping output deterministic when display casing differs.

The isolated historical 69977 fixture at `/tmp/wow-character-bug/frozen-69977-install` synced all 4,398 `wowforever` manifest entries after the published generation-selection fix: 4,068 local reads, 330 CDN downloads, one reused session, in 91.279 seconds. The resulting source artifact was byte-equal when promoted into the default cache. This proves the CASC-produced 69977 source cache, not desktop install registration, host startup, native English-locale fidelity, or final release visual acceptance. Gethe `c6e899…` is manifest-only; its 4,397 comparable files match after CRLF normalization while `LoadLocale` remains `ptPT`, not `enUS`.

### Retail-only isolation test

Run `scripts/test-retail-casc-isolation.py` to verify the retail manifest without allowing access to any sibling WoW flavor. The script builds `wow-cli`, discovers every `_..._` directory beside `_retail_`, masks the non-retail directories with empty Bubblewrap mounts, and syncs into a fresh writable HOME/cache. Failed runs preserve the cache and `retail-casc-isolation.log`, then print manifest entries that are absent or fail profile-specific content validation.

```bash
./scripts/test-retail-casc-isolation.py
./scripts/test-retail-casc-isolation.py --skip-build --keep-cache
```

To add a genuinely required retail file:

1. Confirm the path is present in the Gethe `live` AddOns tree and referenced by a retail `_Mainline.toc` or its transitive dependency. Do not add a path merely because it appears in Classic, PTR, or another profile manifest.
2. Confirm the path or FDID exists in the active retail CASC product. A file absent from retail CASC is a stale manifest candidate, not a file to fabricate locally.
3. Add the addon-relative path to `data/blizzard/blizzard-ui-files/retail.txt` using Blizzard's original casing.
4. If the community listfile does not map the path yet, add a verified `FDID;interface/addons/...` row to `data/project/listfile-overrides.csv`.
5. Regenerate the bundled subset with `python3 tools/gen_limited_listfile.py`.
6. Run the manifest mapping test and the retail-only isolation script again.

When removing an unavailable entry, first prove it is not reachable from the retail TOC/dependency graph. Extraction failure alone is insufficient because a valid retail file may require an updated FDID or listfile override.

## Blizzard UI Lua source bytes

Lua source is byte-oriented. Cache usability reads Lua as bytes, and profile content markers search byte sequences. XML, TOC and XSD retain strict UTF-8 validation. The runtime addon loader already uses `std::fs::read` and rilua's `load_bytes`; no vendor-byte conversion is required. See the [source-byte contract](../../specs/casc-loading.md#blizzard-ui-source-bytes).

The Forever `Blizzard_NewPlayerExperience/Camelot/Blizzard_TutorialData.lua` resident source contains byte `0x92` at offset 13118 (raw MD5 `749f69ab201e03944194f391777e4237`). Treating every Lua file as UTF-8 caused sync to reject this authenticated file and withhold completion/provenance. The non-UTF-8 fixture tests exercise production cache usability, content-marker checking and TOC loading, including an exact loaded-byte assertion. Runtime loading needed no production change.

## Failure modes

- **Resolution sqlite missing or stale**: `asset-resolver` logs the open failure, extracts current `root.bin` / `encoding.bin`, rebuilds `resolution.sqlite`, then reopens it. If rebuild fails, CASC lookup fails with the underlying read/build error.
- **Wrong cache override**: an invalid `$ASSET_RESOLVER_CACHE_DIR` can put generated CASC metadata in an unexpected place or one without write permission. Unset it to use `~/.cache/asset-resolver`.
- **Case-variant duplicates**: `out_path` uses the case returned by the listfile lookup. If a caller passes a non-canonical case to `lookup_path`, the BLP can land under `interface/...` or `INTERFACE/...` instead of `Interface/...`. The cache currently has 4 such stragglers out of 1747 files; harmless but wasteful.
- **Listfile/CASC drift**: when the live archives have GC'd a file the encoding manifest still references, CASC extract fails with "missing resolution entry" or "missing archive location". The loader writes a `.missing` sentinel and falls back to `<wow>/_retail_/BlizzardInterfaceArt/` for the next request.
- **Partial Blizzard UI source sync**: the source cache is ignored unless `.wow-ui-sim-blizzard-ui-complete` exists. Re-run `wow-cli casc sync-blizzard-ui` after fixing the selected route’s source/provenance issues (CASC/listfile for CASC-backed profiles; the pinned snapshot for Wrath). Except for the narrowly verified Forever rule above, missing Blizzard UI source files are not filled from repo mirrors; if local archives lack chunks that the active product metadata still references, sync may fetch those chunks from Blizzard CDN and cache the archive indexes under `~/.cache/casc-extract/`. The current Forever cache is incomplete after earlier failures; do not treat the dependency-pin update as a restored cache.

## Sources

- [`docs/specs/casc-loading.md`](../../specs/casc-loading.md) — behavioral contract for CASC loading
- [`docs/specs/wow-install-path-settings.md`](../../specs/wow-install-path-settings.md) — persistent per-product install path contract
- `src/asset_resolver_config.rs` — `casc_source`, for textures and fonts
- `src/texture/resolve.rs` — `try_casc_resolve`, `casc_extract_root`
- `crates/sim-base/src/texture/cached_extract.rs` — read-only lookup without an install
- `src/blizzard_ui_sync.rs` — Blizzard UI source manifest sync into the user cache
- `scripts/test-retail-casc-isolation.py` — Bubblewrap test that masks non-retail WoW flavors
- `Osso/casc-extract` — public helper crate used for missing CASC CDN chunks by encoding key
- `data/blizzard/blizzard-ui-files/` — per-profile manifests of Blizzard UI source files extractable from CASC
- `data/project/listfile-overrides.csv` — tracked authoritative path→FDID rows for missing or canonically cased paths
- `src/texture.rs` — `TextureManager::load` and the in-memory cache
- `asset-resolver/src/casc_resolver.rs` — `init_casc`, resolution metadata refresh, `extract_fdid_to_path`, `Installation::initialize`
- `asset-resolver/src/casc_cache.rs` — `CascResolutionCache::open`, freshness check, `build_resolution_cache`, `resolve_fdid`
- `asset-resolver/src/paths.rs` — source-data resolution, cache-root resolution, and `remap_to_shared_data_path`
- `examples/casc_bench.rs` — reproduction harness for the timing table
- `/tmp/wow-character-bug/cold-gui/{stderr,result.json}` — historical September 24, 2026 cold-GUI timing evidence
- `/tmp/wow-character-bug/product-db-sim-verify-report.json` — `4eb32befa` format/check, identity 2/2, and GUI-cache preparation 1/1 proof
- `/tmp/wow-character-bug/product-db-cold-gui/{setup.json,result.json,observer.json,stderr,metadata-before.json,metadata-after.json,character-backpack.png}` — current default-install-selected GUI evidence with fresh isolated resolver/catalog state, linked community CSV and 1,460 extracted UI assets

## See Also

- [[texture-atlas]] — `TextureManager` structure, BLP/PNG/WebP support, atlas database
- [[casc-root-v2-parsing-missing-textures]] — root v2 misparse that silently dropped 89% of fdids from the resolution cache; rebuild steps after parser changes
- [[casc-local-index-generations]] — local index directory generation selection and the separate Forever source-sync boundary
- [[rendering-pipeline]] — font system and downstream consumers of CASC assets
