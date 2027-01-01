# Classic and Wrath barber shop

## What it must do

- [ ] The panel shows the hair style, hair color and facial hair selectors. The arrows move through a ring of styles and the banner names the previewed one.
- [ ] Accept is enabled only for a changed style or body type. Accept wears it; Reset and Cancel discard it; Cancel closes the panel.
- [ ] Wrath: a changed attribute has a price. Accept pays it and does nothing without the money.
- [ ] Mists, Era, Anniversary: `IsValidCustomizationType`, `GetCustomizationTypeInfo`, `CycleCharCustomization`, `IsViewingNativeSex` and `IsViewingVisibleSex` exist on `C_BarberShop`. VERIFIED: their `BarberShopDocumentation.lua`.
- [ ] The third value of `GetCustomizationTypeInfo` is true for a style that differs from the saved one, although the documentation names it `isCurrent`; `HasAnyChanges` is then true. VERIFIED on Mists, INFERRED on the other Classic clients.

- [ ] `LoadAddOn` ignores the case of an addon name. VERIFIED: stock `BarberShopFrame_LoadUI` asks for `Blizzard_BarberShopUI`; the shipped folder is `Blizzard_BarbershopUI`.

## Implementation inventory

- `src/c_api/c_addons.rs`
- `crates/sim-housing/src/c_api/c_barber_shop.rs`, `crates/sim-housing/src/c_api/c_barber_shop/classic_styles.rs`
- `crates/sim-housing/src/lua_api/globals/real/wrath_barber_shop.rs`
- `crates/sim-base/src/lua_api/state_types/barber_shop.rs`

## Tests asserting this spec

- `tests/classic_barber_shop_panel.rs`

## Known gaps

- [ ] UNKNOWN: real style counts, style names and prices. The model has four numbered styles per attribute and charges one gold per change.
- [ ] Race variants are not modeled: Tauren horns and skin, Worgen alternate form.
- [ ] No barber chair sends `BARBER_SHOP_OPEN`.
