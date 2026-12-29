# Class talent loadouts: save and view

`C_ClassTalents.SaveConfig` stores the talents in a loadout. `C_ClassTalents.ViewLoadout` shows a loadout string in the talent window.

## What it must do

- [ ] VERIFIED (clean-room 508-B): `SaveConfig(configID)` returns false for an unknown config. INFERRED: it writes the committed talents of the active config into that loadout and returns true (Retail, PTR, Forever).
- [ ] VERIFIED (508-B): `ViewLoadout(entries [, importString])` changes the view config only and returns a boolean, not a config ID (Retail, PTR).
- [ ] INFERRED: `VIEW_TRAIT_CONFIG_ID` (-3) has its own ranks and selections. `InitializeViewLoadout` empties them; without it `ViewLoadout` returns false. The active config does not change.
- [ ] INFERRED: `C_Traits.GetConfigInfo(-3)` names the class tree of the viewed specialization, as the stock window reads it.
- [ ] A malformed entry raises the usage error of `ViewLoadout` ([argument errors](number-argument-errors.md)).

## Implementation inventory

- `src/c_api/class_talent_commit.rs` saves; `src/c_api/class_talent_configs/retail.rs` decodes the entries; `src/c_api/inspect_talents.rs` gives the read-only configs -1 and -3.

## Tests asserting this spec

- `tests/class_talents_config.rs`: `a_viewed_loadout_shows_its_own_ranks`, `save_config_stores_the_committed_talents_in_the_loadout`.

## Out of scope

- UNKNOWN: events of a save or a view. None is sent.
- Forever `ViewLoadout`.
