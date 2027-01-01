# Retail Guild Bank money transfers

VERIFIED (R88h214): `Blizzard_GuildBankUI_Mainline.toc:2–6` selects the original Guild Bank UI. `Mainline/Blizzard_GuildBankUI.lua:687–713` submits cursor money to `DepositGuildBankMoney` and clears the cursor; `Blizzard_StaticPopup_Game/GameDialogDefs.lua:578–596` submits typed money without clearing it. The generated Guild Bank documentation declares the money events, not these legacy global verbs.

## What it must do

- INFERRED: When the request matches funded player cursor copper, deposit that copper without a second wallet debit; clear its custody before the vault and wallet refresh. A typed deposit without a matching cursor debits the wallet and credits the vault once.
- VERIFIED: `Blizzard_MoneyFrame/Shared/MoneyFrame.lua:158–165` computes the vault event display from vault money minus current cursor copper. `Mainline/MoneyFrame.lua:75–78` handles the corresponding money events.
- VERIFIED (R88h214): the native current withdrawal amount is stored separately from the rank gold-limit read. The original panel displays the minimum of permitted current copper and vault funds for a finite allowance (`Mainline/Blizzard_GuildBankUI.lua:468–488`).
- INFERRED: supplying a rank allowance initializes the current withdrawal amount. On successful withdrawal, debit the vault, credit the wallet, decrease any finite current allowance, and refresh both money displays. Reject requests exceeding the vault or remaining allowance without a partial withdrawal. The configured rank limit remains unchanged.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/bank_storage_verbs.rs`: money transfer and refresh.
- `crates/sim-items/src/lua_api/globals/admin_actionbars_bags.rs`: supplied rank limit and current allowance initialization.

## Tests asserting this spec

- `tests/retail_visible_ui_43.rs`: original slot deposits and typed confirmations for 20,000 and 35,000 copper, with wallet/vault conservation and rendered totals; accepted and over-allowance repeat confirmations for 30,000 and 40,000 copper.

## Out of scope

UNKNOWN (R88h214): Native transfer acknowledgment timing, event sequence, and simultaneous typed requests with the same copper held on the cursor, daily reset, and over-allowance server response. This is a local custody model, not native server settlement proof.
