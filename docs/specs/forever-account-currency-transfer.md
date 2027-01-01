# Forever account-currency transfer

The original Camelot currency transfer menu submits a transfer to the current character through `C_CurrencyInfo.RequestCurrencyFromAccountCharacter(sourceCharacterGUID, currencyID, quantity)` (Forever 70707 `CurrencyInfoDocumentation.lua:520–530`).

## What it must do

- [ ] INFERRED (R88h145): Deduct the displayed gross cost from the selected supplied source, credit the requested amount to the local character, and preserve both balances on rejection. Use the same cost calculation as the preview.
- [ ] INFERRED (R88h145): Notify the original menu of initiation and success; publish the credited balance through `CURRENCY_DISPLAY_UPDATE`. On rejection publish `CURRENCY_TRANSFER_FAILED` with the applicable transfer result.

- [ ] INFERRED: The original currency history frame shows a loading spinner until supplied history is ready, then renders the supplied transaction names and quantities or the empty-history message. Readiness and records remain independent from the local transfer command.

VERIFIED: Forever `CurrencyInfoDocumentation.lua:79–85,467–473,713–727` declares both history queries and the transaction structure. The selected `Blizzard_TokenUI/Camelot/Blizzard_TokenUI.xml:224–228` instantiates `CurrencyTransferLog`; shared `Blizzard_CurrencyTransfer.lua:663–678,707–723,743–754` refreshes it.

## How it works

- Forever `Blizzard_TokenUI.toc:2–3,6–7` selects `Blizzard_CurrencyTransfer.lua:106–136,399–404`.
- [Currency transfer eligibility](currency-transfer-eligibility.md)

## Implementation inventory

- `crates/sim-items/src/c_api/item_spell/c_currency/transfer.rs` validates, applies, and publishes local transfers.
- `crates/sim-items/src/c_api/item_spell/c_currency/history.rs`: supplied transaction history shared with Retail.

## Tests asserting this spec

- `tests/forever_currency_transfer.rs` confirms two amounts from the original currency panel and checks the original history frame with loading, empty and populated inputs.

## Out of scope

- Server transport timing and automatic insertion of settled transfers into supplied history.
