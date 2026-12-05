# Forever visible UI audit 19 consumer contracts

## Guild information and custom channel ownership

- VERIFIED: Forever 70707 `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1098–1100` calls `GuildInfo` and lines 973–991 call `DisplayChannelOwner`. Neither legacy global is declared in the generated API files.
- VERIFIED (Retail 70688, R88h175 §5): the guild report emits the guild name and then the creation date and player/account counts; it emits neither line without a resolved guild.
- INFERRED (Forever): share the Retail report model; when supplied, use the creation date and counts without inventing missing observations. Report the selected custom channel's existing owner with the localized owner notice. Native Forever formatting and delivery are UNKNOWN.

## Session logging commands

- VERIFIED: Forever 70707 `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:845–865` uses `LoggingChat` and `LoggingCombat` to toggle independent states and print the associated localized messages. Neither legacy global is declared in the generated API files.
- INFERRED: reads without arguments return current state; writes return the resulting state. Both toggles start off, and changing one does not change the other. Native filesystem behavior is UNKNOWN; no files are written by this model.

## Guild bank split

- VERIFIED: Forever 70707 `Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:680–700` opens the existing Stack Split dialog and calls `SplitGuildBankItem` on confirmation. The generated API files do not declare this legacy global.
- INFERRED: share the Retail partial-stack settlement for an open bank, a viewable tab with remaining withdrawal rights, an empty cursor and a smaller positive quantity. Publish the remainder and picked-up quantity via the bank and cursor models. Native accounting and settlement timing are UNKNOWN.

## Guild bank deposit

- VERIFIED: Forever 70707 `Blizzard_StaticPopup_Game/GameDialogDefs.lua:594–611` calls `DepositGuildBankMoney`. `Blizzard_MoneyFrame/Mainline/MoneyFrame.lua:75–76` refreshes the bank footer on `GUILDBANK_UPDATE_MONEY`.
- INFERRED: after a positive deposit updates the already-modeled balances, publish the existing bank and wallet refresh events so the confirmation updates the visible balance without reopening the bank. Native event order and server acceptance are UNKNOWN.

## Raid assignment commands

- VERIFIED: Forever 70707 `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:601–649` passes `MAINTANK` or `MAINASSIST` and a resolved unit to the legacy set/clear globals. `Blizzard_RestrictedAddOnEnvironment/SecureGroupHeaders.lua:306–308` reads those assignment tokens independently of assigned group roles. No generated declaration was found for the set/clear globals.
- INFERRED: in the simulator an acting raid leader can set or clear either assignment against a current roster identity; `partyN` and `raidN` aliases refer to that same member. A changed assignment refreshes the roster. Native permissions, cardinality, name-form arguments, and event order are UNKNOWN.

## Equipment Manager list presentation

- VERIFIED: the selected Camelot `PaperDollFrame.lua:2804–2836,3216–3227` inserts saved equipment sets into the original clipped ScrollBox. The selected `ScrollBox.lua:198–206` deliberately sets ScrollTarget extent to one; it is not a scroll viewport.
- VERIFIED: isolating the manager subtree or hiding the overlapping right-pane background during a diagnostic capture reveals both saved rows. Therefore the reported blank pane is occlusion, not a missing equipment-set record or zero target extent.
- INFERRED: the clipped list participates in the enclosing draw order at its frame level as a group, rather than splitting the ordinary region ordering into unrelated segments. Keep its viewport clipping and internal order intact. Native clipped-group comparator details are UNKNOWN.
