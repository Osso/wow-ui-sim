# Coin texts

`C_CurrencyInfo.GetCoinTextureString`, `GetCoinText` and `GetCoinIcon` turn an amount of copper into a text or an icon.

VERIFIED on Retail, PTR, Forever and Mists (clean room answer 507). INFERRED on Era, Anniversary and Wrath.

## What it must do

- [x] The amount is a number from 0 to 2^53 - 1. A fraction is cut off. nil, a missing amount, a negative amount and a larger amount give a [number argument error](number-argument-errors.md). The usage text and the range text are INFERRED.
- [x] `GetCoinTextureString(amount [, fontHeight])` shows the gold, silver and copper parts that are not zero, with one space between them. Amount 0 shows one copper part with the count 0.
- [x] Each part comes from the live global `GOLD_AMOUNT_TEXTURE`, `SILVER_AMOUNT_TEXTURE` or `COPPER_AMOUNT_TEXTURE` with the count and two times the font height. The default height is 14. A fraction of the height is cut off; 0 and negative heights are permitted.
- [x] A part above 2^31 - 1 gives the text of amount 0.
- [x] `GetCoinText(amount [, separator])` uses `GOLD_AMOUNT`, `SILVER_AMOUNT` and `COPPER_AMOUNT` in the same way. The default separator is `", "`; an empty separator is permitted. Amount 0 gives an empty text.
- [x] `GetCoinIcon(amount)` gives a file ID: 133788 below 10, 133789 below 100, 133786 below 1000, 133787 below 10000, 133784 below 100000, then 133785.
- [x] Wrath has the three functions also as globals, because its stock files call them there. On Era, Anniversary and Mists the stock file `Deprecated_CurrencyScript.lua` makes the globals.

UNKNOWN: the result when one of the format globals is removed. The simulator uses an empty text for that part.

## Code

- `crates/sim-items/src/c_api/item_spell/c_currency/coins.rs`

## Tests

- `tests/coin_texts.rs`
