# Old globals of the modern clients

Retail, PTR and Forever still have many globals of the older clients. Those that have a model on the classic clients use the same model. The captures of wowless (Retail 12.1.7.71423, Forever 71427) list the names (VERIFIED); the behavior is INFERRED from the classic clients unless a line says otherwise.

## What it must do

### BattleTag invites

- [ ] `BNCheckBattleTagInviteToUnit(unit)`, `BNCheckBattleTagInviteToGuildMember(name)` keep the character. The player and a unit that is no player do nothing. `C_BattleNet.BNCheckBattleTagInviteToRecentAlly(guid)` only checks its argument. An argument of the wrong type gives the usage error; a number is read as text.
- [ ] The modern clients do not have `BATTLETAG_INVITE_SHOW` (VERIFIED: event captures). What the client shows after the check is UNKNOWN; the simulator shows nothing.
- [ ] `C_BattleNet.SendVerifiedBattleNetFriendInvite()` without a name sends the request to the kept character, once (`Deprecated_BattleNet.lua:26`).
- [ ] `BNSendFriendInviteByID(id, note)` sends a request to a friend of a friend.
- [ ] `ConfirmBNRequestInviteFriend(id, tank, healer, damage)` sends the same group request as `BNRequestInviteFriend` (`QuestSession.lua:679`).

### Loot

- [ ] `ConfirmLootSlot(slot)` takes the slot; an empty slot does nothing.
- [ ] `IsMasterLooter()` reads the loot method. The modern clients do not distribute a slot as the master looter (`GroupLootFrame.lua:158`: the feature is disabled), so `GetMasterLootCandidate` gives nil and `GiveMasterLoot` does nothing.

- [ ] `LootMoneyNotify(amount, isSolo)` sends `CHAT_MSG_MONEY` with `YOU_LOOT_MONEY` or `LOOT_MONEY_SPLIT` (VERIFIED: clean-room 541). Forever sends nothing for zero. The line of a trial character at its money limit is not modeled.
- [ ] `DoMasterLootRoll(slot)` checks its argument. No slot of the modern clients is a master loot slot, so no request follows.

### Quest sound and item target (clean-room 541)

- [ ] `PlayAutoAcceptQuestSound()` plays the sound of the accepted quest once. The host supplies it with `A_Admin.SetAutoAcceptQuestSound(soundKitID)`.
- [ ] `SpellTargetItem(item)` does nothing when no spell waits for a target, also with a wrong argument. A spell that waits for an item is not modeled.

### Guild list

- [ ] `GetGuildRosterSelection`, `SetGuildRosterSelection`, `SetGuildRosterShowOffline`, `SortGuildRoster` and `GetGuildRosterLastOnline` as in [classic guild commands](classic-guild-commands.md).

### Reads

- [ ] `GetHomePartyInfo(table)` gives the names of the other members of the group.
- [ ] `GetMacroSpell(macro)` as in [macro getters](macro-getters.md).
- [ ] `GetQuestPOILeaderBoard(index, questIndex)` reads the objective of the quest log (`QuestBlobDataProvider.lua:219`).
- [ ] `GetQuestCurrencyID(type, index)` reads the currency of the selected quest.
- [ ] `GetTrainerGreetingText()` is empty: the server sends the text. `GetTrainerServiceItemLink(index)` gives the spell link of a service, or nil.
- [ ] `HasWandEquipped()` looks at the main hand on Retail and PTR, and at the ranged slot on Forever. `HasKey()` looks at the keyring.
- [ ] `C_ReportSystem.ReportServerLag()` returns nothing: it is a report to a server, and the simulator has none.
- [ ] `IsOutlineModeSupported()` reads the same video capability as `C_VideoOptions.IsOutlineModeSupported`.
- [ ] `ClearTutorials()` marks every tutorial ([tutorials](legacy-tutorial-requests.md)). `SortBGList()` moves no row ([battlegrounds](battleground-list.md)).

### Quest rewards, spell book and mouse (clean-room 542)

- [ ] `GetNumQuestLogRewardFactions()` and `GetQuestLogRewardFactionInfo(index)` read the rows that `ProcessQuestLogRewardFactions` prepared. The index is the reward row. A row without a reward gives two zeros.
- [ ] `GetDailyQuestsCompleted()` counts the daily quest fields of the player. The host supplies them.
- [ ] `GetCurrentLevelFeatures(level)` gives the spells of `C_SpellBook.GetCurrentLevelSpells(level)` as separate values. Its usage text names `GetCurrentLevelSpells`, as in the client.
- [ ] `GetSpecsForSpell(slot, book)` and `GetSpecsForSpell(name [, subtext])` give the names of the specializations that have the spell. A number without a second argument is a name. INFERRED: the rows are those of `SpecializationSpells`. Forever has no such rows in the simulator, so it gives no value.
- [ ] `DetectWowMouse()` sends `WOW_MOUSE_NOT_FOUND`: the simulator has no gaming mouse.

### Character services

- [ ] `C_CharacterServices.CapitalizeCharName(name)` makes the first letter a capital and the others small; a realm after the hyphen does not change. The housing invite button needs it (`Blizzard_HousingBulletinBoard.lua:655`).
- [ ] `HasRequiredBoostForUnrevoke()` and `ArePaidCharacterTransfersBetweenBnetAccountsEnabled()` give false: the model has no boost token and no paid transfer.

## Tests

`tests/shared_classic_globals.rs`
