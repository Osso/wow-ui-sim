# Forever class talent commit

The original Camelot talent Apply button commits the staged class talent configuration.

## What it must do

- [ ] `C_ClassTalents.CommitConfig([savedConfigID])` returns whether it committed (Forever 70707 `ClassTalentsDocumentation.lua:43–54`).
- [ ] INFERRED (R88h145): Apply commits the active working ranks and entries, writes the supplied saved configuration when present, clears staged changes, and emits `TRAIT_CONFIG_UPDATED` with the active configuration ID. It does not change stored ranks when talents cannot change or when the saved configuration ID is unknown.

## How it works

- [Forever talents](../wiki/systems/forever-talents.md)
- `Blizzard_PlayerSpells.toc:23,25,27` selects the original Apply route. `ClassTalents/Blizzard_ClassTalentsFrame.lua:1165–1187` calls the API and lines 388–426 consume the update.

## Implementation inventory

- `crates/sim-combat/src/c_api/class_talent_commit.rs` applies the staged configuration and publishes the update.

## Tests asserting this spec

- `tests/forever_class_talent_commit.rs` purchases and applies changes to two distinct nodes through the original controls.

## Out of scope

- Native server timing and validation beyond supplied simulator eligibility and configurations.
