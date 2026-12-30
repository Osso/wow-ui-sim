# Classic guild bank

Clients: Wrath, Mists, Era, Anniversary. Consumer: `Blizzard_GuildBankUI`. Era does not load it: there the guild control popup and the repair button of the merchant window are the callers.

All four publish the same guild bank globals as Retail, over the same state. `A_Admin.OpenGuildBank` opens the frame through `GUILDBANKFRAME_OPENED`.

- `GetGuildBankWithdrawMoney` is the remaining money allowance; -1 is no limit. `A_Admin.SetGuildBankRankPermissions` sets it. Mists starts with no limit, the others with 0.
- A deposit or withdrawal that the character, the vault or the allowance cannot cover changes nothing.
- `PickupGuildBankItem` deposits a bag item into an empty slot. `AutoStoreGuildBankItem` withdraws.
- INFERRED: Wrath `GetGuildTabardFileNames` returns the textures of `GetGuildTabardFiles`: a background and no emblem.
- Wrath defines no `MAX_BUY_GUILDBANK_TABS`; the tab purchase stops at `MAX_GUILDBANK_TABS`.
- Wrath tab icons are picked by index into the [item icons](macro-getters.md) of the popup. Test: `the_wrath_tab_popup_saves_a_selected_item_icon`.

## Tab permissions

Clients: Mists, Era, Anniversary (Wrath: [wrath-guild-bank-rank-permissions.md](wrath-guild-bank-rank-permissions.md)).

`GetGuildBankTabPermissions(tab)` returns view, deposit, edit text (booleans) and stacks per day of the selected rank; a tab outside 1..8 or no matching selected rank gives `false, false, false, 0`, a non-number raises a usage error (clean-room answer 197: VERIFIED on Mists, INFERRED on Era and Anniversary). The model holds six tabs, so tabs 7 and 8 also give the unsupplied result. INFERRED, as on Retail ([guild-bank-retail-split-and-permissions.md](guild-bank-retail-split-and-permissions.md)): `SetGuildBankTabPermissions(tab, permission, checked)` and `SetGuildBankTabItemWithdraw(tab, count)` change them. Callers: `Classic/FriendsFrame.lua:2576,2794,2798`, `Blizzard_GuildControlUI.lua:97,105,160`. Test: `tests/classic_guild_bank_permissions.rs`.

VERIFIED from the captures: Era and Anniversary have every guild bank global. Without supplied tabs their tab count is zero. Test: `classic_guild_commands::the_guild_bank_money_moves_within_the_allowance`.

## Not modeled

Picking up a stored item with the left button, money on the cursor, and per-item log entries written by these actions.
