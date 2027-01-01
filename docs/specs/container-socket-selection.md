# Retail owned container socket selection

Contract for the original Retail panel consumer.

## What it must do

- [x] INFERRED: an owned bag item with supplied typed socket rows, or else with sockets in its own record, opens the original socketing panel; item identity, socket count and types follow the selected bag slot. Empty slots, items without sockets, relic sockets and a supplied socket without a type do not open it.
- [ ] The gems of a bag item without supplied rows come from its link.

- [x] INFERRED (R88h247): The original panel description shows the selected copy’s effective item level. The panel still renders its socket buttons separately; the socket lines of the description follow [tooltip-item-sockets](tooltip-item-sockets.md).

- [ ] INFERRED: a gem proposed with `ClickSocketButton` sends `SOCKET_INFO_UPDATE`; `Blizzard_ItemSocketingUI` enables its apply button only from that event. Not on Wrath, which has [its own contract](wrath-item-socketing.md).

## Implementation inventory

- `crates/sim-items/src/c_api/container_socketing.rs`, `crates/sim-items/src/lua_api/globals/missing_surface/item_socket_info.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.
- `tests/item_socket_info.rs`: the event of a proposed gem.
- `tests/ui_fix_70.rs`: two upgraded copies opened from original backpack buttons.

## Known gaps (current cycle)

- Native socket eligibility and gem transfer/acceptance are unverified. Retail `ContainerDocumentation.lua:534–547`; original `Blizzard_ItemSocketingUI_Bootstrap.lua:7–12`.
