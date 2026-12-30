# Viewed talent loadout

`C_ClassTalents.ViewLoadout` shows a loadout string in the talent window. The loadouts of the player are in [the talents panel](talents-panel.md).

## What it must do

- [ ] VERIFIED (508-B): `ViewLoadout(entries [, importString])` changes the view config only and returns a boolean, not a config ID (Retail, PTR).
- [ ] VERIFIED (514): `ViewLoadout` needs the view config, so without `InitializeViewLoadout` it returns false.
- [ ] INFERRED: `VIEW_TRAIT_CONFIG_ID` (-3) has its own ranks and selections. `InitializeViewLoadout` empties them. The active config does not change.
- [ ] A malformed entry raises the usage error of `ViewLoadout` ([argument errors](number-argument-errors.md)).

## Implementation inventory

- `src/c_api/class_talent_configs/retail.rs` decodes the entries; `src/c_api/inspect_talents.rs` gives the loadouts of the read-only configs -1 and -3.

## Tests asserting this spec

- `tests/class_talents_config.rs`: `a_viewed_loadout_shows_its_own_ranks`.

## Out of scope

- UNKNOWN: events of a view. None is sent.
- Forever `ViewLoadout`.
