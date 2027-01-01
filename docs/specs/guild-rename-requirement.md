# Required guild rename

Each client but Wrath publishes the client's required-rename flag separately from voluntary guild rename eligibility and reservation status.

## What it must do

- [ ] `GetGuildRenameRequired()` returns one Boolean and reads the supplied flag. VERIFIED (R88h151, Retail 70688 and Forever 70707): the underlying bit starts clear.
- [ ] INFERRED: `A_Admin.SetGuildRenameRequired(required)` supplies the flag (default false) and sends `GUILD_RENAME_REQUIRED(required)`. The original Communities panel and the guild window of Era and Anniversary show their forced name-change alert.
- [ ] `SubmitRequiredGuildRename(name)` of the alert button gives the guild the new name. INFERRED: only the guild master of a guild with the flag; the rename service checks the name; `REQUIRED_GUILD_RENAME_RESULT(success)` comes after the call, and a success clears the flag.

## How it works

- [Guild rename flag](../wiki/systems/guild-rename-requirement.md)

## Implementation inventory

- `crates/sim-social/src/c_api/c_guild_info/rename.rs` — supplied flag and the two globals.

## Tests asserting this spec

- `tests/social_restriction_consumers.rs` — original Communities alert transition.
- `tests/classic_guild_commands.rs` — the alert of the guild window of Era and Anniversary.

## Known gaps (current cycle)

- [ ] Native update source, event ordering and reset conditions remain UNKNOWN (R88h151).

## Out of scope

- Guild rename service completion and eligibility.
