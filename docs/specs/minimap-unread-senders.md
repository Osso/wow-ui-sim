# Minimap unread-mail senders

The Retail and Forever minimap use `GetLatestThreeSenders()` to populate the original unread-mail tooltip.

## What it must do

- [ ] The original tooltip shows the names from the unread inbox records.
- [ ] VERIFIED (R88h171): the getter projects up to three existing sender slots in fixed order and does not deduplicate. INFERRED: the simulator mail producer supplies the three newest nonempty unread senders.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/mail_probes.rs` projects the cached sender slots.
- VERIFIED: Retail `Blizzard_Minimap/Mainline/Minimap.lua:515` and Forever `Blizzard_Minimap/Mainline/Minimap.lua:540` consume the result. Neither pinned generated API documentation tree declares the function.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: hover over the original minimap indicator after two distinct deliveries.

## Out of scope

- UNKNOWN: Native ordering, sender deduplication and server-side notification rules.
