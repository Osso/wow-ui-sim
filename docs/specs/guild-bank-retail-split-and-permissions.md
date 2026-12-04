# Retail guild-bank split and permissions

VERIFIED: Retail `Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:676–699` invokes `SplitGuildBankItem` from the original stack splitter. `GuildBankDocumentation.lua:11` declares `C_GuildBank.IsGuildBankEnabled`; `Blizzard_GuildControlUI/Blizzard_GuildControlUI.lua:61–68,204–217` gates the menu and reads selected-rank rights.

## What it must do

- [ ] An authorized split keeps the remainder in the original bank slot and places the requested count on the cursor without combining or replacing other stacks.
- [ ] The original Guild Control menu offers Bank Tab Permissions for the leader while the bank is open. VERIFIED (R88h171): the Retail wrapper stages true without reading current interaction or rank. The original permission panel displays data for the selected rank and bank tabs.
- [ ] INFERRED: A split consumes one finite withdrawal; unlimited allowances remain unchanged.

## Implementation inventory

- `src/lua_api/globals/real/guild_bank_withdrawal.rs` reuses the bank withdrawal permission and counter model.
- `src/c_api/guild_bank_capability.rs` publishes the native staged capability.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: two original stack splits and two different tab permission rows.

## Out of scope

- UNKNOWN: native realm policy, cursor cancellation and allowance reconciliation, and server acknowledgement. Rank permission editing is not part of the menu visibility or read result in this change.
