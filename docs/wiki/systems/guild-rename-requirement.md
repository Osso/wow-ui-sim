# Required guild rename

VERIFIED (R88h151, Retail 70688 and Forever 70707): `GetGuildRenameRequired()` reads one client-held bit that starts clear. The pinned Communities frame reads it on show and after a successful required-rename result; the status event supplies its Boolean directly. The upstream update and notification policy is UNKNOWN.

## Data flow

`A_Admin.SetGuildRenameRequired(required)` supplies the flag and sends `GUILD_RENAME_REQUIRED`, independently of guild management privileges or voluntary rename status. The original frame combines it with the selected guild, then chooses the required rename report and alert. `SubmitRequiredGuildRename` answers with `REQUIRED_GUILD_RENAME_RESULT`.

## Sources

- [Contract](../../specs/guild-rename-requirement.md)
- [Producer](../../../crates/sim-social/src/c_api/c_guild_info/rename.rs)
- [Original consumer test](../../../tests/social_restriction_consumers.rs)

## See Also

- [[guild-faction-group]] — separate guild presentation query.
