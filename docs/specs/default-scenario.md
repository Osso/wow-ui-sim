# Shipped character scenario

A normal `wow-sim` game startup supplies a populated example world before Blizzard addons load. These are synthetic scenario observations, not claims about native initial state. Library API environments continue to use their independent minimal fixtures; an imported server snapshot remains authoritative for fields it supplies.

## What it must do

- [ ] Retail starts connected, with distinct Battle.net friends, character friends, guild roster and guild club identity.
- [ ] Retail starts with faction standings, including major faction renown progress.
- [ ] Retail starts with purchased character bank tabs containing items, named player bags, merchant stock and prices, and several inbox messages.
- [ ] Retail starts with weekly activity and Mythic+ run history data.
- [ ] WoW Forever uses the shared social and mailbox scenario only; expansion-specific Retail data is not introduced there.

## How it works

- [Runtime inputs](../runtime-inputs.md)

## Implementation inventory

- `src/lua_api/state/shipped_scenario.rs`: example state populated through existing Rust models.
- `src/bin/wow_sim/startup.rs`: game launch selects the populated scenario before addon loading; library constructors do not select it.

## Tests asserting this spec

- `src/bin/wow_sim/startup.rs`: original Retail Friends, Communities, Mail, Reputation, and Bank consumers on normal startup.

## Known gaps (current cycle)

- [ ] Merchant identity requires an NPC observation that the current `UnitName("npc")` path does not expose.
- [ ] Secondary bag portraits require equipped bag item metadata, not only the named container records.
- [ ] Friends list row text binding is a separate UI/model issue.

## Out of scope

Native behavior changes, modification of Blizzard UI and third-party addons, and inferred data for unsupported profiles.
