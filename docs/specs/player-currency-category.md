# Player currency categories

`C_CurrencyInfo.GetPlayerCurrencyCategoryInfo(categoryID, includeAccountWide)` is available on Retail and Forever.

- VERIFIED (R88h316, Forever 70707): the first argument is a required integer. The second is optional and defaults to true. The result is one table with a string or nil `categoryName` and two integer arrays, `currencyTypes` and `childCategories`. Retail 70688 registration is VERIFIED; the same behavior is INFERRED.
- INFERRED: use direct category and parent relationships from `CurrencyTypes` and `CurrencyCategory`, in ascending ID order. Include discovered character currencies. Include account-wide records only when the flag is true, regardless of discovery. Ignore missing currency records. Child IDs do not depend on discovery.
- INFERRED: an unknown category returns one table with no name and two empty arrays. Native query misses and parser failures are UNKNOWN.

Direct API proof only. The PTR WoWHack currency summary is not selected by the standard game profile.
