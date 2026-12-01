# Retail visible UI audit 7

The audit ran on Retail build 70783. The lane replayed the four shared-producer cases on `127ecfa311` before changing code.

## Content

- VERIFIED (base replay): ready checks expired, and the keybinding row updated in place. The loot countdown advanced, but `LOOT_ROLLS_COMPLETE` did not close the original frame. The frame listens for `CANCEL_LOOT_ROLL` with its roll ID. Warrior and Druid still read the Paladin form list; Camelot had already switched to class-specific rows.
- VERIFIED (70783 runtime trace): browse selection writes the browse minimum to both fields. The original list's `OnShow` then sends a quantity callback that writes zero before the deferred refresh; the loaded rows replace it at the next timer boundary. The confirmation dialog consumes two money amounts, not an item ID. Native sibling `OnShow` order is UNKNOWN; the simulator replies to the original list refresh without changing visibility dispatch.
- VERIFIED (selected source): the rune frame re-queries its six cooldowns on `RUNE_POWER_UPDATE`. The totem frame rescans slots on `PLAYER_TOTEM_UPDATE`. R88h142 establishes three parallel rune recharge slots and haste scaling direction, not exact native times or event ordering.
- VERIFIED (base replay): the compact raid row's token matched the player's identity, but the public aura producer did not resolve that alias. VERIFIED (70783 follow-up): the selected `Blizzard_PrivateAurasUI.lua:469–485` enumerates the roster token, and the unmodified native container paints the supplied Shadow Word: Pain icon once the public alias resolves. The original crafting page computed counts 1 and 7, but its bulk area required the independently published `canCreateMultiple` Boolean.
- VERIFIED (70783 follow-up): the general spell catalog did not resolve the three Druid form IDs. The Retail spellbook catalog supplies Cat and Bear metadata and records Travel Form's display data under its learned entry, `159456`; the form still uses cast ID `783`.

## Sources

- [Commodity quotes](../../specs/auction-commodity-quote.md) and [rune cooldowns](../../specs/rune-cooldowns.md) — inputs, scenario timing, and event shapes.
- [Loot deadline](../../specs/group-loot-roll-deadline.md), [Retail class stances](../../specs/retail-class-stances.md) and [totem expiry](../../specs/totem-expiry.md) — shared model lifecycle boundaries.
- [Aura query](../../specs/unit-aura-filter-query.md) and [bulk crafting](../../specs/recipe-list-craftable-count.md) — query and recipe projections.

## See Also

- [[forever-visible-ui-audit6]] — preservation of the Camelot producers.
