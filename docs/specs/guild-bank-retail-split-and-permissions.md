# Retail guild-bank split and permissions

VERIFIED: Retail `Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:676–699` invokes `SplitGuildBankItem` from the original stack splitter. `GuildBankDocumentation.lua:11` declares `C_GuildBank.IsGuildBankEnabled`; `Blizzard_GuildControlUI/Blizzard_GuildControlUI.lua:61–68,204–217` gates the menu and reads selected-rank rights.

## What it must do

- [ ] An authorized split keeps the remainder in the original bank slot and places the requested count on the cursor without combining or replacing other stacks.
- [ ] The original Guild Control menu offers Bank Tab Permissions for the leader while the bank is open. VERIFIED (R88h171): the Retail wrapper stages true without reading current interaction or rank. The original permission panel displays data for the selected rank and bank tabs.
- [ ] INFERRED: A split consumes one finite withdrawal; unlimited allowances remain unchanged.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/real/guild_bank_withdrawal.rs` reuses the bank withdrawal permission and counter model.
- `crates/sim-items/src/c_api/guild_bank_capability.rs` publishes the native staged capability.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: two original stack splits and two different tab permission rows.

## Out of scope

- UNKNOWN: native realm policy, cursor cancellation and allowance reconciliation, and server acknowledgement. Rank permission editing is not part of the menu visibility or read result in this change.

### Rank bank permission edits (INFERRED)

- [x] Retail `SetGuildBankTabPermissions(tab, permission, checked)` changes the specified permission on the selected rank's supplied tab row. `GuildControlUI.lua:141–143` passes a checkbox ID; `Blizzard_GuildControlUI.xml:176–200` uses 1 for view and 2 for deposit. The existing read model represents view/deposit/edit with masks 1/2/4.
- [x] Retail `SetGuildBankTabItemWithdraw(tab, count)` accepts the numeric edit-box text and updates that selected rank's tab withdrawal allowance (GuildControlUI.lua:146–151).

`tests/retail_visible_ui_18.rs::original_guild_bank_permission_edits` checks two tab edits and refresh. Legacy globals have no corresponding declaration in the pinned generated documentation; server authorization and edge cases remain UNKNOWN.
