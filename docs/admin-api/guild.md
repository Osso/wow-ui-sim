# Guild

### Forever guild information snapshots

`A_Admin.SetGuildMOTD(text?)` and `A_Admin.SetGuildInfoText(text?)` replace the supplied text; nil clears it. On Forever, the host sends `GUILD_MOTD(text)` or `GUILD_ROSTER_UPDATE(false)` synchronously after storage. These notification choices are INFERRED (R88h257); the payload types are VERIFIED in `GuildInfoDocumentation.lua:496–505,622–630`. Local editor actions are separate and unchanged.

`A_Admin.SetGuildChallenges(rows?)` replaces the supplied challenge rows (`challengeType`, `current`, `max`, `gold`, `maxGold`); nil clears them. Forever sends `GUILD_CHALLENGE_UPDATED()` after storage (INFERRED R88h257). The event has no declared payload (VERIFIED `GuildInfoDocumentation.lua:463–467`). Forever `GetNumGuildChallenges()` and `GetGuildChallengeInfo(ordinal)` scan physical slot IDs 0–5 in ascending order, include only `max > 0`, and return the selected physical ID and four values; an invalid or unmatched one-based ordinal returns no values (VERIFIED R88h257 getter evidence). Native category population, event timing and equal-write suppression are UNKNOWN.

### A_Admin.SetGuildClubId(id?)

Sets the club ID of the player's guild. `C_Club.GetGuildClubId()` returns it on every client, `C_GuildInfo.GetClubId()` on the clients that have it, and the guild club of `C_Club` moves to this ID with its members and streams. Nil or an empty string restores the ID of the scenario, `"guild-0"`. Without a guild there is no club ID. The function sends no event.

### A_Admin.SetGuildEventsEnabled(enabled)

Sets the Boolean returned by `C_GuildInfo.AreGuildEventsEnabled()` on every client except Wrath. It defaults to `false` until the host supplies availability.

This default is INFERRED R88fq (native evidence pending).

### A_Admin.SetGuildPreferredPlaySettingsFeatures(canChangeLocale, canChangeDatacenterLocality)

Sets the two Boolean returns from `C_GuildInfo.GetPreferredPlaySettingsFeatures()` on Retail and WoW Forever. Both default to `false` until the host supplies capabilities.

This default is INFERRED R88fq (native evidence pending).

### A_Admin.SetGuildReputationEnabled(enabled)

Sets the Boolean returned by `C_GuildInfo.IsGuildReputationEnabled()` on every client except Wrath. It defaults to `false` until the host supplies availability.

This default is INFERRED R88fq (native evidence pending).

### A_Admin.SetGuildRewards(json)

Retail and WoW Forever: replace the ordered array of eligible rows. Each row has `itemID`, optional `achievementID` (zero if absent), `reputationRank` (zero-based), and `price` in copper. Item name and icon come from the item catalog, not the reward row. Use `[]` to clear the list. To refresh the original panel, deliver `GUILD_REWARDS_LIST` or `GUILD_REWARDS_LIST_UPDATE` after supplying the new observations.

`A_Admin.SetGuildRequestTransportAvailable(available)` supplies the guild request transport flag. A reward refresh records an outgoing request when the player and transport exist. It does not synthesize a notification. See [Guild rewards list](../specs/guild-rewards-list.md).

### A_Admin.SetGuildRenameRequired(required)

Each client but Wrath: tells the client that the guild must take a new name, with `GUILD_RENAME_REQUIRED`. See [the contract](../specs/guild-rename-requirement.md).

### A_Admin.SetGuildRenameStatus(status)

Supplies the status record returned asynchronously by `C_GuildInfo.RequestRenameStatus()` on Retail and WoW Forever. The next request emits `GUILD_RENAME_STATUS_UPDATE` on a later timer tick. If no status is supplied, the request emits no reply.

`status` uses the `GuildRenameStatus` fields: `isNameChangeEnabled`, `isPlayerGuildMaster`, `refundEligibleEndTime`, `nextRenameTime`, `renamePrice`, `refundAmount`, `currentGuildMoney`, `result`, `oldGuildName`, `reservedName`, and `reservedNameExpirationTime`.

- **Example:**
```lua
A_Admin.SetGuildRenameStatus({
    isNameChangeEnabled = true,
    isPlayerGuildMaster = true,
    refundEligibleEndTime = 0,
    nextRenameTime = 0,
    renamePrice = 500,
    refundAmount = 0,
    currentGuildMoney = 1000,
    result = Enum.GuildErrorType.Success,
    oldGuildName = "Previous",
    reservedName = "",
    reservedNameExpirationTime = 0,
})
```

### A_Admin.SetGuildInfo(name, rank, numMembers[, creationMonth, creationDay, creationYear, numAccounts])

The optional report fields supply the creation date and account count for Retail `GuildInfo`. Omit them when those observations are unknown.

Configures the player's guild membership.

- **name** `string` -- Guild name
- **rank** `string` -- Player's rank title within the guild
- **numMembers** `number` -- Total guild member count
- **Affects:** `GetGuildInfo("player")` -- returns name, rank, realm; `GetNumGuildMembers()`
- **Example:**
```lua
A_Admin.SetGuildInfo("Knights of the Ebon Blade", "Champion", 42)
local name, rank = GetGuildInfo("player")
-- name="Knights of the Ebon Blade", rank="Champion"
```

### A_Admin.SetGuildRoster(json)

Replaces the supplied member snapshot. Each member has `name`, optional `guid`, `rankIndex`, `online`, and optional `offlineHours` (hours since the last logout, for the classic guild list).

On Forever, `GUILD_ROSTER_UPDATE(false)` follows the snapshot replacement synchronously. The original guild member list invalidates its displayed roster without requesting another snapshot. INFERRED (audit 52); native payload selection and equal-write policy are UNKNOWN.

### A_Admin.SetCanReplaceGuildMaster(allowed)

Lets the player take the leadership of an absent guild master (`CanReplaceGuildMaster`, `ReplaceGuildMaster`). Fires `GUILD_ROSTER_UPDATE(false)`.

### A_Admin.SetGuildRanks(ranks)

Replaces the supplied rank snapshot (`{name, flags}` rows); a missing/non-table argument clears it. On Forever the stored records then send `GUILD_RANKS_UPDATE` with no old/new comparison, so the original Guild Control rank editor re-reads the names. VERIFIED replacement order (R88h266); whether either additional rank/roster event fires, and the upstream route for identical input, are UNKNOWN.

### A_Admin.SetGuildTradeSkillsEnabled(enabled)

Retail and Forever: accepts a boolean and supplies `C_TradeSkillUI.IsGuildTradeSkillsEnabled`. The default is false until supplied. The original Communities guild roster menu includes its Profession option only when enabled. This observation does not supply profession roster data or emit a native service event. See [guild trade-skill availability](../specs/guild-trade-skill-availability.md).

### A_Admin.SetGuildPerks(spellID, level, ...)

Supplies the ordered guild-perk list used by the Retail and WoW Forever Communities Guild Perks panel. Pass one or more `(spellID, level)` pairs; call with no arguments to clear the list. `GetGuildPerkInfo(index)` resolves the supplied spell name and icon from the spell catalog and returns the spell ID. The perk list starts empty until the host supplies it.

This getter shape and empty default are INFERRED R88g3 (native evidence pending), based on the original `Blizzard_Communities/GuildPerks.lua` consumer.

- **Example:**
```lua
A_Admin.SetGuildInfo("Knights of the Ebon Blade", "Champion", 42)
A_Admin.SetGuildPerks(83944, 1, 83958, 2)
```

### A_Admin.SetGuildBankMoney(copper)

Sets the copper amount returned by `GetGuildBankMoney()`, then fires `GUILDBANK_UPDATE_MONEY`. The original `GuildBankMoneyFrame` (`Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.xml:534-541`, `MoneyFrame.lua:158-165`) shows the new amount.

Retail and WoW Forever default to 0 copper. Mists retains its prior 123456-copper scenario default.

The event and profile defaults are INFERRED R88g9 (native evidence pending).

### A_Admin.SetGuildBankTabCost(copper)

Supplies a nonnegative tab cost returned by `GetGuildBankTabCost()`. The default is 0.

The setter and default are INFERRED R88g9 (native evidence pending).

### A_Admin.SetGuildBankRankPermissions(rank, moneyPerDay, tabRights, tabStacksPerDay, canRepair)

Supplies one guild rank's bank permissions and selects that rank. `rank` is 1–10. `moneyPerDay` is copper; negative values represent unlimited allowance. Each of `tabRights` and `tabStacksPerDay` must contain six numbers. Rights use bit 1 for view, bit 2 for deposit and bit 4 for edit-tab-info; stack limits must be nonnegative. A zero money limit means the player cannot withdraw guild-bank money. `canRepair` supplies the result of `CanGuildBankRepair()`. The bank UI updates when this input changes.

Without supplied permissions, both withdrawal getters return 0, and `CanWithdrawGuildBankMoney()` and `CanEditGuildBankTabInfo()` return false on Retail and Forever. On Retail and Forever, this host input also seeds the player's current allowance; subsequent withdrawals do not change the selected rank's configured limit. See [Retail Guild Bank money transfers](../specs/retail-guild-bank-money.md) and [Forever guild-bank money withdrawals](../specs/forever-guild-bank-money-withdrawal.md).

### A_Admin.OpenPetitionVendor()

Wrath only. Opens the arena registrar (`PETITION_VENDOR_SHOW`). `ClosePetitionVendor` ends it with `PETITION_VENDOR_CLOSED`. See [arena teams](../specs/wrath-arena-teams.md) for the charters.

### A_Admin.SetArenaTeam(info)

Wrath only. Supplies an arena team of the player: `size` (2, 3 or 5), `name`, `rating`, `rank`, `played`, `won`, `seasonPlayed`, `seasonWon` and `members`. Each member has `name`, `level`, `classID`, `online`, `played`, `won`, `seasonPlayed`, `seasonWon` and `rating`. The first member is the captain, and one member must be the player. Fires `ARENA_TEAM_UPDATE` and `ARENA_TEAM_ROSTER_UPDATE`.

### A_Admin.OfferArenaTeamInvite(inviter, info)

Wrath only. Another team invites the player (`ARENA_TEAM_INVITE_REQUEST`). `info` is as above, without the player.

### A_Admin.SignArenaCharter(size, member)

Wrath only. Another player signs the charter of that size that the player carries. `member` has the fields of a team member.

### A_Admin.SignGuildCharter(name)

Another player signs the guild charter that the player bought. The chat shows `ERR_PETITION_SIGNED_S`, and an open petition window shows the name. Without a charter, with a full one, or for a second signature it is an error. See [named script functions](../specs/named-script-functions.md).

### A_Admin.OpenGuildBank()

Retail and WoW Forever only. Starts the `Enum.PlayerInteractionType.GuildBanker` interaction and fires `PLAYER_INTERACTION_MANAGER_FRAME_SHOW`. The original `Blizzard_GuildBankUI_Bootstrap.lua` registration loads `Blizzard_GuildBankUI` and shows `GuildBankFrame`.

### Legacy guild-bank getters with no supplied state

Retail and WoW Forever return these empty-state values:

| Global | Return with no supplied state |
|---|---|
| `GetCurrentGuildBankTab()` | `1` |
| `SetCurrentGuildBankTab(tab)` | No values; selects `tab` |
| `GetNumGuildBankTabs()` | `0` |
| `GetGuildBankTabInfo(tab)` | No values |
| `GetGuildBankTabCost()` | `0` |
| `GetGuildBankText(tab)` | `""` |
| `SetGuildBankText(tab, text)` | No values |
| `QueryGuildBankTab(tab)` | No values; selects `tab` |
| `GetGuildBankItemInfo(tab, slot)` | No values |
| `GetGuildBankItemLink(tab, slot)` | `nil` |
| `PickupGuildBankItem(tab, slot)` | No values |
| `GetGuildBankMoney()` | `0` copper |
| `GetGuildBankWithdrawMoney()` | `0` copper |
| `GetGuildBankWithdrawGoldLimit()` | `0` gold |
| `SetGuildBankWithdrawGoldLimit(limit)` | No values |
| `DepositGuildBankMoney(amount)` | No values |
| `WithdrawGuildBankMoney(amount)` | No values |
| `PickupGuildBankMoney(amount)` | No values |
| `CanWithdrawGuildBankMoney()` | `false` |
| `CanEditGuildBankTabInfo()` | `false` |
| `CanGuildBankRepair()` | `false` |
| `CanEditGuildTabInfo(tab)` | `false` |

Mists keeps its previous money default (123456 copper), unlimited withdraw-money value (-1), and true `CanWithdrawGuildBankMoney()` / `CanEditGuildBankTabInfo()` defaults. Its `GetGuildBankWithdrawGoldLimit()` remains 0. Values and behavior beyond the documented inputs are INFERRED R88g9 (native evidence pending).

- **Example:**
```lua
A_Admin.SetGuildBankMoney(1234567)
A_Admin.OpenGuildBank()
print(GuildBankMoneyFrameGoldButton:GetText()) -- "123"
```

### A_Admin.ClearGuild()

Removes the player from any guild.

- **Affects:** `GetGuildInfo("player")` returns `nil`
- **Example:**
```lua
A_Admin.ClearGuild()
print(GetGuildInfo("player"))   -- nil
```
