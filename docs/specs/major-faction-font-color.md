# Major faction font color

`C_MajorFactions.GetMajorFactionData` exposes an optional `factionFontColor` DBColorExport to the selected toast and Journeys consumers.

## What it must do

- [x] VERIFIED 70688/70707: missing GlobalColor row means no export; a present zero packed word is still a color with `baseTag` and `color`.
- [x] VERIFIED 70688/70707: decode ARGB to RGBA. Retail multiplies by the rounded single-precision reciprocal of 255; Forever divides by single-precision 255.
- [ ] VERIFIED stock toast calls: when faction data exists and its export is absent, use `HIGHLIGHT_FONT_COLOR`. The Journeys progress bar uses the export directly and has no fallback.
- [ ] INFERRED: Retail default faction fixtures use their 70783 base-data join `Covenant.FactionID -> UiCovenantDisplayInfo.FactionFontColor -> GlobalColor.ID`. No live row or hotfix parity claim.

## How it works

- [Major-faction renown](major-faction-renown.md)

## Implementation inventory

- `src/c_api/c_major_factions/data.rs`: optional packed color input.
- `crates/sim-quests/src/c_api/c_major_factions.rs`: export projection.
- `src/c_api/c_ui_color.rs`: profile-specific ARGB conversion.
- `data/blizzard/db2/retail-12.1.5.70783/MajorFactionFontColors.tsv`: projection of committed Covenant, UiCovenantDisplayInfo and GlobalColor CSV tables; absent joins omitted.

## Tests asserting this spec

- `tests/c_major_factions_globals.rs`: original toast paths, packed zero and nonzero export, original Retail bar absence.

## Known gaps

- UNKNOWN: Forever display-to-color relation and live color for individual factions. No Retail row is substituted. Whether a real faction has absent color in a loaded Journeys bar is UNKNOWN.
