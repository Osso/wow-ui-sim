# Retail Guild Bank money transfers

VERIFIED (R88h214): `Blizzard_GuildBankUI_Mainline.toc:2–6` selects the original Guild Bank UI. `Mainline/Blizzard_GuildBankUI.lua:687–713` submits cursor money to `DepositGuildBankMoney` and clears the cursor; `Blizzard_StaticPopup_Game/GameDialogDefs.lua:578–596` submits typed money without clearing it. The generated Guild Bank documentation declares the money events, not these legacy global verbs.

## What it must do

- INFERRED: When the request matches funded player cursor copper, deposit that copper without a second wallet debit; clear its custody before the vault and wallet refresh. A typed deposit without a matching cursor debits the wallet and credits the vault once.
- VERIFIED: `Blizzard_MoneyFrame/Shared/MoneyFrame.lua:158–165` computes the vault event display from vault money minus current cursor copper. `Mainline/MoneyFrame.lua:75–78` handles the corresponding money events.

## Implementation inventory

- `src/lua_api/globals/bank_storage_verbs.rs`: money transfer and refresh.

## Tests asserting this spec

- `tests/retail_visible_ui_43.rs`: original slot deposits and typed confirmations for 20,000 and 35,000 copper, with wallet/vault conservation and rendered totals.

## Out of scope

UNKNOWN (R88h214): Native transfer acknowledgment timing, event sequence, and simultaneous typed requests with the same copper held on the cursor. This is a local custody model, not native server settlement proof.
