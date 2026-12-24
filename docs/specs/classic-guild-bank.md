# Classic guild bank

Clients: Wrath, Mists. Consumer: `Blizzard_GuildBankUI`. Era and Anniversary do not load it.

Wrath and Mists publish the same guild bank globals as Retail, over the same state. `A_Admin.OpenGuildBank` opens the frame through `GUILDBANKFRAME_OPENED`.

- `GetGuildBankWithdrawMoney` is the remaining money allowance; -1 is no limit. `A_Admin.SetGuildBankRankPermissions` sets it. Mists starts with no limit, Wrath with 0.
- A deposit or withdrawal that the character, the vault or the allowance cannot cover changes nothing.
- `PickupGuildBankItem` deposits a bag item into an empty slot. `AutoStoreGuildBankItem` withdraws.
- INFERRED: Wrath `GetGuildTabardFileNames` returns the textures of `GetGuildTabardFiles`: a background and no emblem.
- Wrath defines no `MAX_BUY_GUILDBANK_TABS`; the tab purchase stops at `MAX_GUILDBANK_TABS`.
- Wrath tab icons are picked by index into the supplied macro item icons. The list is empty until it is supplied, and the tab then keeps its icon.

## Not modeled

Picking up a stored item with the left button, money on the cursor, and per-item log entries written by these actions.
