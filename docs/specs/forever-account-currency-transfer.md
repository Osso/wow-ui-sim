# Forever account-currency transfer

The original Camelot currency transfer menu submits a transfer to the current character through `C_CurrencyInfo.RequestCurrencyFromAccountCharacter(sourceCharacterGUID, currencyID, quantity)` (Forever 70707 `CurrencyInfoDocumentation.lua:520–530`).

## What it must do

- [ ] INFERRED (R88h145): Deduct the displayed gross cost from the selected supplied source, credit the requested amount to the local character, and preserve both balances on rejection. Use the same cost calculation as the preview.
- [ ] INFERRED (R88h145): Notify the original menu of initiation and success; publish the credited balance through `CURRENCY_DISPLAY_UPDATE`. On rejection publish `CURRENCY_TRANSFER_FAILED` with the applicable transfer result.

## How it works

- Forever `Blizzard_TokenUI.toc:2–3,6–7` selects `Blizzard_CurrencyTransfer.lua:106–136,399–404`.
- [Currency transfer eligibility](currency-transfer-eligibility.md)

## Implementation inventory

- `src/c_api/item_spell/c_currency/transfer.rs` validates, applies, and publishes local transfers.

## Tests asserting this spec

- `tests/forever_currency_transfer.rs` confirms two amounts from the original currency panel.

## Out of scope

- Server transport timing and transfer transaction history.
