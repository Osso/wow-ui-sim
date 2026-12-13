# Player currency categories

`C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(categoryID, includeAccountWide)` is available on Retail and Forever.

- VERIFIED (r88h316:24–27,144–148, Forever 70707 and Retail 70688): the first argument is a required integer. The second is optional and defaults to true. The result is one table with a string or nil `categoryName` and two integer arrays, `currencyTypes` and `childCategories`. Retail 70688 registration is VERIFIED by retained header (r88h316 answer:19-23); guard-miss arity is VERIFIED (answer:100-105): a guard miss still returns one table with the three fields.
- INFERRED: use direct category and parent relationships from `CurrencyTypes` and `CurrencyCategory`, in ascending ID order. Include discovered character currencies. Include account-wide records only when the flag is true, regardless of discovery. Ignore missing currency records. Child IDs do not depend on discovery.
- INFERRED: an unknown category (query miss) returns one table with no name and two empty arrays. Native query-miss result stays UNKNOWN (r88h316 answer:107-115); parser-failure mode UNKNOWN. Guard-miss arity-one is VERIFIED (answer:100-105).

Direct API proof only. The PTR WoWHack currency summary is not selected by the standard game profile.
