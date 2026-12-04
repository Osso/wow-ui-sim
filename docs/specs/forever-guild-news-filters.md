# Forever Guild News filters

VERIFIED: Forever `GuildNews.lua:296–333` reads the ordered filters and writes each changed checkbox; `GuildInfoDocumentation.lua:189` declares the encounter capability (Retail line 165). The legacy filter globals are not in either pinned generated documentation inventory.

## What it must do

- [ ] INFERRED: the shared Retail/Forever nine-filter model initializes the pane, independently retains changes during the session, and initially shows the encounter row only when the supplied capability permits it. VERIFIED: Retail `GuildNews.lua:322–334` hides an invalid row without re-showing it; Forever `GuildNews.lua:322–339` updates visibility on every open.

## How it works

- [Retail visible UI audit 15](retail-visible-ui-15.md)

## Implementation inventory

- `src/c_api/c_guild_info.rs`: shared filter and capability model.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: original filter link, checkbox and reopen behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN: native defaults and persistence across sessions.

## Out of scope

Native guild news delivery and filtering of server data.
