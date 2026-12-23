# Mists backpack currency

The Mists legacy backpack-currency globals share watched flags with `C_CurrencyInfo` currency-list state. VERIFIED native evidence from Mists 5.5.4.70631 covers the four-value getter, numeric enable flag and absence of a native three-slot cap. The Mists-only legacy publication lives in `src/c_api/item_spell/c_currency.rs`; [the investigation](../wiki/investigations/mists-r21-classic-apis.md) records native evidence and original TokenUI selection.

## What it must do

- [x] `SetCurrencyBackpack(currencyListIndex, enable)` uses a 1-based currency-list index and treats numeric zero as disabled and nonzero as enabled.
- [x] `GetBackpackCurrencyInfo(index)` accepts a numeric or numeric-convertible 1-based index and returns `name, count, icon, currencyID` for a watched slot (the icon is nil if the currency has none), or four nils for an empty or out-of-range slot.
- [x] The getter reflects `SetCurrencyBackpack` changes and has no native three-slot cap.
- [x] The selected Mists TokenUI continues to display only its first three watched slots while the API can return a fourth.

## How it works

- [The Mists R21 native evidence and selected-consumer proof](../wiki/investigations/mists-r21-classic-apis.md)
- [Currency display-list state](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/c_api/item_spell/c_currency.rs` — Mists watch-flag mutation, list projection and four-value legacy getter.
- `src/lua_api/state_types/collections.rs` — per-currency `is_show_in_backpack` state projected by the currency API.
- `src/lua_api/env_init/mod.rs` — registers the Mists legacy globals after profile bootstrap.

## Tests asserting this spec

- `tests/mists_r21_currency.rs` — four watched currencies, tuple/nil behavior, numeric-convertible indices and the original selected TokenUI consumer.

## Known gaps (current cycle)

None.

## Out of scope

- VERIFIED native behavior, not modeled here: `SetCurrencyBackpack` can send a flag update to the server when connected. This simulator surface models local flags only and adds no network dispatch.
- Any server-side cap. The currency catalog is in [currency-list-field-projection.md](currency-list-field-projection.md).
- Era, Anniversary and other profile behavior; this implementation is Mists-only.
