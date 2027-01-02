# Patch 12.1.7 TOC metadata and regional text locale

The TOC parser in `crates/sim-toc/` selects addon metadata and ordered file entries under the profile rules in `src/toc/`. PTR's metadata-variable rejection is separate from regional file-locale expansion, which PTR shares with Forever. See [addon loading](../wiki/systems/addon-loading.md) for the loader boundary.

## What it must do

### Epoch selection

- [x] `client-ptr` selects interface `120107` while retaining the `retail-12-1-5` API epoch. Default Retail stays `120105`, Forever `16001`. The [profile contract](client-profiles.md) separates TOC capabilities from API epochs.

### Metadata

- [x] Only PTR skips an entire `## Key: value` line when it contains `[Game]`, `[Family]` or `[TextLocale]`, before stripping annotations or inserting metadata. VERIFIED (clean-room answer 416, native PTR; the 12.1.7 patch page says "these lines are entirely skipped"): this includes an `AllowLoadGameType` or `ExcludeLoadGameType` header, so a header with such a variable restricts nothing. No evidence says that `[RegionalTextLocale]` drops a line; INFERRED: PTR replaces it, as in file names and on Forever.
- [x] Skipped lines create no metadata or dependency effects and preserve previous accepted values. Supported conditional-only annotations and subsequent ordinary overrides keep their existing order and behavior.
- [ ] Older epochs and Forever retain their existing metadata parsing; this feature does not repair historical metadata expansion.

### File selection

- [x] PTR and Forever expand `[RegionalTextLocale]` without enabling a Retail epoch on Forever.
- [x] The simulator accepts an explicit text locale and region before addon discovery. The default is `enUS`/`US`. `[TextLocale]` uses the configured text locale. `[RegionalTextLocale]` maps `enUS`/`EU` to `enGB` and `ptBR`/`EU` to `ptPT`; otherwise it uses the configured text locale.
- [x] The addon-level `AllowLoadTextLocale` header and the TOC and [XML file gates](xml-file-locale-annotations.md) compare against the configured text locale, not the regional result. The [session cache contract](toc-session-cache.md) covers secure dependency reads and reload retention.
- [x] The original 70424 `Blizzard_LoadLocale.toc` and unmodified locale Lua files load through the normal ordered loader, publish the selected `UI_LOCALE` and `LOCALE_*`, leave other locale flags absent, and produce no missing-file warnings.
- [ ] Existing `[Game]`, `[Family]`, `[TextLocale]`, conditional, bootstrap and environment file annotations remain operational. Builds without the capability do not expand `[RegionalTextLocale]`.

## How it works

- [Addon loading and TOC parsing](../wiki/systems/addon-loading.md#addon-discovery-and-toc-parsing)
- [Client profiles and cumulative epochs](../wiki/systems/client-profiles.md#retail-api-epochs)

## Implementation inventory

- `crates/sim-toc/src/lib.rs` — `TocLocale`, metadata and ordered file selection.
- `src/toc/mod.rs` and `src/client_profile.rs` — profile rules and interface identity.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — `SimState::set_toc_locale` supplies the loader input. See the [session cache](toc-session-cache.md).

## Tests asserting this spec

- `tests/patch_12_1_7_toc.rs` — interface and metadata consumers; original LoadLocale default and US/EU matrix on PTR and Forever, `deDE` preservation, TOC/XML file gates, and Retail non-expansion.
- `crates/sim-toc/tests/{locale_selection,native_game_type}.rs` — locale mapping, file gates and the addon-level locale header.
- `tests/fixtures/p1217-loadlocale/PROVENANCE.json` — exact Gethe revision, source-relative paths, lengths and SHA-256 hashes; fixture files are copied unchanged.
- `src/client_profile.rs` tests — historical/current interface selection.

## Verification scope

VERIFIED (2026-12-12): The standalone target passed 10 PTR, 9 Forever and 3 Retail cases in the `79891d77a604` integration cycle. PTR and Forever re-read an edited TOC after `ReloadUI` and select `ptPT` for `ptBR`/EU. These are loader fixtures, not evidence that Forever's stock TOC uses the placeholder. VERIFIED (`9b8efa70c5`): the Retail secure dependency test reads the original `deDE` selection after the on-disk TOC changes to `enUS.lua`.

## Out of scope

- PTR CDN pin/cache refresh and exact version/build acceptance: separate source-refresh slice; changing interface does not authenticate a new runtime cache.
- GUID obfuscation and inherited 1.60.1 APIs: independent patch slices, not TOC semantics.
- Other region mappings, locale aliases, malformed/unknown variables and native case-normalization behavior: no source oracle supplied.
- New locale settings UI, locale switching in a running UI, and changes to Lua `GetLocale()` or `C_Intl`. The input controls loader selection only.

## Sources

- Warcraft Wiki `Patch 12.1.7/API changes`, build 70424, TOC 120107: variable-bearing addon directives are skipped; conditional directives continue.
- Warcraft Wiki `TOC_format`, Variables and Patch changes: regional English/Portuguese US/EU examples and Forever support; file variables remain supported.
- Gethe `wow-ui-source` revision `b87363e0770c2f15b1e2f154de8ad3b0cf3ea90a`, version `12.1.7.70424`: original `Blizzard_LoadLocale` consumer bytes, hashes in fixture provenance.
