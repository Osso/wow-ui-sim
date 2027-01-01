# Voluntary guild rename

VERIFIED: Retail/Forever `GuildInfoDocumentation.lua:277/301` and `:293/326` declare `RequestGuildRename` and `RequestRenameNameCheck`. The selected `Blizzard_GuildRename.lua` sends both from the original interaction and consumes `GUILD_RENAME_NAME_CHECK` and `REQUESTED_GUILD_RENAME_RESULT`.

## What it must do

- [ ] INFERRED: Validate the exact candidate against the local guild name and basic text requirements. Reply with the candidate and documented result type so the original check spinner finishes and Rename reflects the outcome.
- [ ] INFERRED: A confirmed request settles the checked name only when the supplied quote permits it. Debit the supplied rename balance, update the local guild identity and notify the original panel. Cancel must not change the name or balance.

## How it works

- [Guild host inputs](../admin-api/guild.md)

## Implementation inventory

- `crates/sim-social/src/c_api/c_guild_info/rename.rs`: Local checks, settlement against the supplied rename quote, and result events.

## Tests asserting this spec

- `tests/visible_ui_17_guild_rename.rs`: Original delayed check, Cancel and Confirm on Retail and Forever.

## Known gaps (current cycle)

- VERIFIED (R88h169): the status request returns a Boolean; the check and purchase requests declare no success return. The voluntary result event is separate from the required-rename event. UNKNOWN: Server-wide reservation, availability, cost settlement, refund, persistence and reply order.

## Out of scope

- Refund requests, permanent server settlement, and updating the separate bank fixture from a rename-only observation.
