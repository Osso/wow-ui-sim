# Forever spell data

The Forever profile uses a selected spell-data file derived from the pinned Forever client.

## What it must do

- [x] Verify the CDN BLTE encoding key and each chunk checksum before decoding DB2 data.
- [x] Zero-fill only chunks whose encryption key is unknown and retain their decoded byte ranges.
- [x] Reject selected data that overlaps a zero-filled range.
- [ ] `wow-cli casc sync-forever-spells` writes the selected data to the Forever profile cache, using the installed Forever build when present or pinned CDN build 1.60.1.70685 otherwise.
- [ ] The file contains only selected IDs, full table columns, layout hashes and unreadable-record counts.
- [x] Forever runtime initialization fails with the generation command if the data file is missing. Bundled data or the profile cache supplies the file.
- [ ] Selected spell names, ranks, icons, schools, targets and descriptions come from the Forever data. Power costs come from [another table](spell-recovery.md); the required `Spell`, `SpellName`, `SpellMisc`, and `SpellEffect` rows remain complete. Retail behavior is unchanged.
- [ ] Forever release packages and optional Forever Docker images generate and bundle spell data from build `1.60.1.70685` beside the simulator. This spell-data build is separate from the Docker UI build.
- [ ] Optional Forever Docker builds use the Blizzard UI pin in [`data/blizzard-ui-builds/wowforever.json`](../../data/blizzard-ui-builds/wowforever.json), currently `1.60.1.70707`. The UI path set must match [`data/blizzard-ui-files/wowforever.txt`](../../data/blizzard-ui-files/wowforever.txt) exactly, with no missing or extra paths.
- [ ] The default tag-triggered Docker workflow builds and publishes only Retail images.
- [ ] When chunks are zero-filled, do not claim whole-file content-key verification; the strict Blizzard UI downloader remains unchanged.

## Source equivalence

Before the 24705/30754 additions, build `1.60.1.70685` local CASC and CDN generation each produced 189,706 bytes with SHA-256 `13122873d813481e85815946ddf964068b04132d4d2b2b44ba5ce61491595ad0`; both outputs contained 72 selected spell IDs. On 2026-10-30, CDN generation through an HTTPS-only egress proxy, with discovery over HTTPS, reproduced that output. The selected rows were also compared with the matching DB2 CSV exports; all fields matched at float32 precision.

## How it works

- The pinned CDN transport is described in [PTR CDN content index](../ptr-cdn-content-index.md).

## Implementation inventory

- `crates/sim-loading/src/blizzard_ui_sync/pinned_cdn.rs`: CDN discovery; HTTPS `us.version.battle.net` first, `us.patch.battle.net:1119` fallback.
- `crates/sim-loading/src/blizzard_ui_sync/pinned_download.rs`: pinned CDN transport and DB2 decoding.
- `src/forever_spell_data.rs`: selected-record cache generation and source-range validation.
- `crates/sim-system/src/forever_db2.rs`: pinned WDC5 spell layouts.
- `src/blizzard_ui_sync/forever_spells.rs`: pinned DB2 sources and cache population.
- `src/forever_spell_runtime.rs`: cache validation and runtime catalog.
- `crates/sim-base/src/spells.rs`, `crates/sim-combat/src/spell_descriptions.rs`: profile-aware lookups.
- `.github/workflows/release.yml`, `Dockerfile`: generate and bundle the data.

## Tests asserting this spec

- `crates/sim-loading/src/blizzard_ui_sync/pinned_cdn.rs`: discovery order and fallback after a failed source.
- `crates/sim-loading/src/blizzard_ui_sync/pinned_download.rs`: encrypted chunk decoding and corruption rejection.
- `src/forever_spell_data.rs`: selection, deterministic output and zero-filled-range rejection.
- `crates/sim-system/src/forever_db2.rs`: WDC5 name record and zero-fill rejection.
- `tests/issue13_spell_range.rs`: missing-file failure and reporter lookup.
- `tests/c_spell_probes.rs`: Forever spell metadata and cost-free spell queries.

## Known gaps (current cycle)

- [ ] Verify release and Docker packaging in their build environments. Static evidence shows that all 4,493 UI paths in build `1.60.1.70707` match the manifest; it does not verify an image build.

## Out of scope

- A complete Forever spell catalog.
