# Edit Mode layout name validation

Retail `EditModeManagerDocumentation.lua:60` and Forever `:69` declare `C_EditMode.IsValidLayoutName(name)`. The selected `Blizzard_EditMode/Shared/EditModeManager.lua:1205–1224` uses it after checking for empty and duplicate names.

## What it must do

- [ ] INFERRED: approve non-empty single-line plain text names; reject control characters and markup delimiters.
- [ ] The original dialog uses the validation result to accept or reject a proposed name.

## Implementation inventory

- `src/c_api/c_edit_mode_cache.rs`: name validation.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: original Edit Mode validation with two distinct valid names and two invalid names.

## Out of scope

- Native profanity and policy filters, exact native validation limits.
