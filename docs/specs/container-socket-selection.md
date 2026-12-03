# Retail owned container socket selection

Contract for the original Retail panel consumer.

## What it must do

- [x] INFERRED: an owned bag item with supplied typed socket rows opens the original socketing panel; item identity, socket count and types follow the selected bag slot. Empty slots and items without supplied typed sockets do not open it.

## Implementation inventory

- `src/c_api/container_socketing.rs`, `src/lua_api/globals/missing_surface/item_socket_info.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

## Known gaps (current cycle)

- Native socket eligibility and gem transfer/acceptance are unverified. Retail `ContainerDocumentation.lua:534–547`; original `Blizzard_ItemSocketingUI_Bootstrap.lua:7–12`.
