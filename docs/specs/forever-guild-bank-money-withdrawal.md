# Forever guild-bank money withdrawals

VERIFIED (R88h209): The configured rank gold limit and the player's current withdrawal amount have separate native read sources. The original Guild Bank displays the lesser of a finite permitted amount and bank funds (`Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:470–491`). The confirmation submits the exact entered amount (`Blizzard_StaticPopup_Game/GameDialogDefs.lua:575–592`).

## What it must do

- [ ] INFERRED (R88h209): A successful withdrawal moves the requested amount from the guild bank to the player and decreases the finite allowance by the same amount. The rank limit does not change. The Guild Bank refreshes its balance and allowance.
- [ ] INFERRED (R88h209): Requests above the available allowance or bank funds leave balances and allowance unchanged. Negative allowance remains unlimited; zero means no withdrawal.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/bank_storage_verbs.rs`: current allowance read and withdrawal settlement.
- `crates/sim-items/src/lua_api/globals/admin_actionbars_bags.rs`: [host permission input](../admin-api/guild.md#a_adminsetguildbankrankpermissionsrank-moneyperday-tabrights-tabstacksperday-canrepair) seeds both the rank limit and current allowance.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: original 3g and 4g confirmations against a 5g allowance, plus unlimited and no-permission controls.

## Out of scope

Native over-limit settlement, daily reset inputs, and notification order remain UNKNOWN. This simulator rule does not change deposits.
