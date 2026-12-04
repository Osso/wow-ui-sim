# PvP talent chat links

VERIFIED: `Blizzard_PlayerSpells/PvPTalents/Blizzard_PvPTalentListTemplates.lua:73–88` requests a link from `GetPvpTalentLink` and inserts it into chat on the CHATLINK gesture, before the learning action. The pinned Retail generated API documentation does not declare the legacy getter.

## What it must do

- [ ] Shift-click inserts a link naming the original PvP talent’s associated spell into the focused chat draft without learning the talent or closing the flyout.
- [ ] The link identifies the selected row by talent ID, not spell ID or flyout position.

## Implementation inventory

- `src/lua_api/globals/real/pvp_talent_info.rs` projects the PvP talent row. VERIFIED (R88h171): the `pvptal:` link uses the talent ID, the associated spell name, and `TALENT_LINK_COLOR`; the second return is the numeric spell ID. Missing talent or spell records return no values.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: insert two different links from original flyout rows and preserve selection.

## Out of scope

- UNKNOWN: restrictions outside the original unlocked row.
