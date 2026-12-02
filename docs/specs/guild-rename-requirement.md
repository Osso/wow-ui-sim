# Required guild rename

Retail and Forever publish the client's required-rename flag separately from voluntary guild rename eligibility and reservation status.

## What it must do

- [ ] `GetGuildRenameRequired()` returns one Boolean and reads the supplied flag. VERIFIED (R88h151, Retail 70688 and Forever 70707): the underlying bit starts clear.
- [ ] INFERRED: `A_Admin.SetGlobalObservations` accepts `guildRenameRequired` (Boolean, default false). The original Communities panel reads it on show and selects its forced name-change alert for a guild master.
- [ ] INFERRED: supplying the flag does not synthesize a rename result or notification; the host delivers the documented event separately when applicable.

## How it works

- [Guild rename flag](../wiki/systems/guild-rename-requirement.md)

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — supplied flag and legacy global.

## Tests asserting this spec

- `tests/social_restriction_consumers.rs` — original Communities alert transition.

## Known gaps (current cycle)

- [ ] Native update source, event ordering and reset conditions remain UNKNOWN (R88h151).

## Out of scope

- Guild rename service completion and eligibility.
