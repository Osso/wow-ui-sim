# Retail community creation avatars

Contract for the original Retail panel consumer.

## What it must do

- [x] The original Add Community controls open creation forms for Character and BattleNet club types.
- [x] A host-supplied avatar catalog projects only the selected type’s IDs and maps the selected ID to its file ID.
- [ ] An unavailable list returns nil.

## Implementation inventory

- `src/c_api/c_club.rs`, `crates/sim-base/src/c_api/club_model.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

## Known gaps (current cycle)

- Native avatar ID and file catalogs are unverified. Retail `ClubDocumentation.lua:373–386,1067–1078`; unavailable catalog fallback is selected by original `CommunitiesAddDialog.lua:65–70`.
