# Retail cooldown activation

Contract for the original Retail panel consumer.

## What it must do

- [x] INFERRED: a positive `SetCooldown` activates an explicitly hidden Cooldown widget in Retail. Original Toy Box cooldown updates show the supplied timing and hide inactive cooldowns.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/cooldown.rs`.

## Tests asserting this spec

- `tests/retail_visible_ui_12.rs`.

## Known gaps (current cycle)

- Native behavior for explicitly hidden widgets and other profiles is unverified. Original `Blizzard_Collections/Blizzard_CollectionTemplates.lua:8–46` and `Blizzard_FrameXMLUtil/Cooldown.lua:2–9`.
