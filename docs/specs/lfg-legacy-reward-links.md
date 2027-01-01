# Legacy Group Finder reward links

The Retail Group Finder ready popup and reward buttons read the supplied [reward cache](lfg-reward-writer.md).

## What it must do

- [ ] VERIFIED (Retail 70688, R88h197): `GetLFGDungeonRewardLink` selects a reward by dungeon and one-based row. `GetLFGDungeonShortageRewardLink` also selects the shortage tier and uses only an item link builder. A missing required record returns no values; a link builder with no text returns one nil.
- [ ] VERIFIED (Retail 70688, R88h197): `GetLFGDungeonShortageRewardInfo` returns seven values for an existing row: name, texture ID, quantity, Boolean, reward type, reward ID and quality. Missing required data returns no values. Name and texture can be nil for existing items.
- [ ] VERIFIED selection: Retail `Blizzard_GroupFinder_Mainline.toc:7,12–13` selects `Shared/LFGFrame.lua:932–945,1325–1332` and `Mainline/LFGFrame.xml:744–749`. The pinned generated docs do not declare these legacy names.

## How it works

- [Reward snapshots](lfg-reward-writer.md)

## Implementation inventory

- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes/reward_links.rs`: legacy link and shortage display projections.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original reward click and ready-popup cases.

## Known gaps (current cycle)

- [ ] UNKNOWN: the meaning and calculation of the shortage-info Boolean. The simulator uses false until that input is known.

## Out of scope

- Reward discovery and queue matching.
