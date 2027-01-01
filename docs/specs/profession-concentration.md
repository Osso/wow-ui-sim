# Concentration of a profession

## What it must do

- [ ] `C_TradeSkillUI.GetConcentrationCurrencyID(skillLineID)` gives the currency of an expansion line of `ProfessionExpansion` (Retail, PTR). A base line, an older line and an unknown line give 0 (VERIFIED on Retail, clean room answer 656, Q3). INFERRED: 0 on each other client, whose tables have no row.
- [ ] The concentration is full, 1000, at the start and gains 1 point in 345.6 s (`CurrencyTypes`). `A_Admin.SetCurrencyQuantity(currencyID, amount)` changes it. The simulator does not add points over time.

## Implementation inventory

- `src/lua_api/globals/missing_surface/professions/concentration.rs`
- `src/lua_api/globals/currency_data.rs`

## Tests asserting this spec

- `tests/professions_api.rs`: `the_stock_display_shows_the_concentration_of_the_expansion`, `trade_skill_concentration_currency_is_disabled_when_unsupported`
