# Pinned PTR Blizzard UI source

PTR targets `wowt` **12.1.7.70493** (user decision 2026-10-23) using an immutable Blizzard CDN content index, independent of the locally installed retail/PTR product. The exact build/config/Gethe identities and generation evidence live in the [content-index contract](../ptr-cdn-content-index.md#selected-identity-and-regeneration-evidence). Gethe supplies source path discovery and revision identity, never runtime replacement bytes. Retail and Classic source acquisition remain unchanged.

## What it must do

- [x] Require exact schema/product/version/build/CDN/install/Gethe identity for `wowt` 70493 and reject every other build, even when required files exist. All identity constants and generated inputs now come from authenticated 70493 metadata and exact Gethe revision; the exact Rust identity selector and all 17 pinned tests pass with zero warnings.
- [x] Verify encoded BLTE identity and decoded content size/hash before accepting source bytes.
- [x] Require exact HTTP partial-content ranges; reject full-archive or wrong-range responses.
- [x] Retry transient HTTP failures with bounded backoff and respect `Retry-After`.
- [x] Regenerate the real 70493 index/path manifest and mapping before synchronizing its complete source set; do not relabel the historical 4,570-entry 70424 snapshot. Write completion only after all entries succeed and reuse only hash-matching files. Historical 70424 acquisition hit CDN GET failures and lost partial files between launches; exact `4cc5d9b30` process-boundary RED now confirms that the second preparation deletes a saved partial file after child exit 23. Preparation now persists exact provenance before workers write files, without a completion marker; mismatched provenance still invalidates stale source. The process-boundary resume and stale-source invalidation tests now pass on historical 70424 inputs. These are producer controls, not 70424 runtime acceptance.
- [x] Discover every advertised CDN host/HTTPS server alias across all product CDN rows; preserve path/scheme, deduplicate and prefer HTTPS. Try the next advertised endpoint on transport, range or content failure while preserving pinned BLTE/content verification, exact bounded ranges, per-endpoint transient retries and `Retry-After`. Discovery failure is explicit, never a hard-coded or Gethe content fallback. The empty-reply/valid-second-host regression was observed RED before implementation; post-fix 17-test producer GREEN passes on historical inputs with zero warnings and unchanged CVars.
- [x] VERIFIED (`9b4c64c58e`): stock startup and [six headless panel transitions](../baselines/ptr-panel-interactions.md) against the selected 70493 cache completed without Lua errors. The historical 436-record failure is not the [current stock baseline](../../data/project/baselines/ptr-lua-errors.meta.json). These checks do not prove native parity.

## How it works

- [Content-index regeneration](../ptr-cdn-content-index.md)
- [Client profiles](client-profiles.md)
- [Patch update procedure](../updating-blizzard-ui-to-a-new-patch.md)

## Implementation inventory

- `data/blizzard/blizzard-ui-builds/ptr.json`: Blizzard build/config identity, Gethe revision, and source encoding/content keys with archive locations.
- `data/blizzard/blizzard-ui-files/ptr.txt`: matching complete source path inventory.
- `crates/sim-loading/src/blizzard_ui_sync/pinned.rs`: provenance, cache validation and bounded parallel synchronization.
- `crates/sim-loading/src/blizzard_ui_sync/pinned_download.rs`: advertised-root iteration, shared metadata/range request retries and BLTE/content validation.
- `crates/sim-loading/src/blizzard_ui_sync/pinned_cdn.rs`: bounded product CDN discovery and endpoint selection.
- `Cargo.toml`: direct `cascette-formats` dependency reuses the already-pinned BLTE decoder; `httpdate` parses HTTP-date `Retry-After` values.

## Tests asserting this spec

- `crates/sim-loading/src/blizzard_ui_sync/pinned.rs`: exact versus legacy provenance.
- `crates/sim-loading/src/blizzard_ui_sync/pinned_download.rs`: decoded bytes, corrupt encoding/content, local HTTP range and transient-response behavior.

## Historical 69594 proof (not 70493 acceptance)

- [ ] Resolve native pixel-rounding behavior from the selected [live PTR probe](../addons/PixelRoundingProbe/README.md), then prove startup and representative panels. Three ClassNameplate initializers account for the remaining six records, down from 109 after the math/table/timer/string/Curio fixes.

Independent source verification matched all 4,025 cache files to pinned size/content keys and reproduced the content-index JSON semantically. This establishes source integrity, not complete PTR compatibility.

## Out of scope

- General-purpose TVFS support or repairing upstream CASC parsers: this runtime consumes a generated index for one pinned build.
- Gethe content fallback, relabeling installed `wowt` files, or silently following a newer product head.
