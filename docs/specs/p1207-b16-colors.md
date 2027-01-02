# 12.0.7 colors

Proposed bounded contract for `prose-undated-010`, `global api-C_EncounterTimeline-GetEventColor-033`. Source: [retained API excerpt](../../data/third-party/warcraft-wiki/patch-api/sources/12.0.7-api-changes.txt). Later cached declarations may postdate 12.0.7; no native historical proof.

## What it must do

- [ ] Copy RGBA including alpha and reflect two distinct event IDs and live edits from secure/tainted public callers without aliasing returned/input tables.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- crates/sim-social/src/lua_api/globals/missing_surface/encounter_events.rs — Lua-rooted color state per trigger.
- crates/sim-social/src/c_api/c_encounter_timeline/visuals.rs — timeline default colors; does not read configured overrides.

## Tests asserting this spec

`tests/p1207_b16_colors.rs` — copies, live edits, taint and environment isolation of the overrides. Not run since the four-component bridge was removed.

## Known gaps (current cycle)

- [ ] Run the tests.
- [ ] The four-component `C_EncounterTimeline.GetEventColor` bridge of 12.0.7 is removed: only a build with `retail-12-0-7` and without `retail-12-1-0` registered it, and no client profile selects that. Later event instance ID is not proven identical to catalog encounterEventID. AllowedWhenUntainted authentication and NotAllowed secret rejection are unproven, not claimed.

## Out of scope

Native parity, automatic server synchronization, production datasets, vendor/cache edits and adjacent API rows.
