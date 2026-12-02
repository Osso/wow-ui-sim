# Guild rewards list

The original Communities Guild Benefits tab reads the client's eligible guild reward list. This list is separate from guild perks and item metadata.

## What it must do

- [x] VERIFIED (R88h155, Retail 70688 and Forever 70707): the count reads the local list, and `GetGuildRewardInfo(index)` selects a one-based eligible ordinal. A successful row returns achievement ID, item ID, item name, item icon, reputation rank plus one, and price in copper.
- [ ] VERIFIED (R88h155, native only): no player, an invalid ordinal, or a failed initial item lookup gives zero results. A successful result can contain nil for name or icon without changing its arity.
- [x] INFERRED: the host supplies eligible rows in order. The simulator looks up item name and icon separately from the reward fields. No stock eligibility or price is inferred from the item catalog.
- [x] INFERRED (R88h155): `RequestGuildRewards()` submits a refresh when a player and transport are available. It does not synthesize a list notification. The original frame updates after a separately delivered `GUILD_REWARDS_LIST` or `GUILD_REWARDS_LIST_UPDATE`.

## How it works

- [Guild rewards model](../wiki/systems/guild-rewards-list.md)
- [Guild host inputs](../admin-api/guild.md)

## Implementation inventory

- `src/lua_api/globals/real/guild_rewards.rs` — list snapshot, row lookup, and request publication.

## Tests asserting this spec

- `tests/social_restriction_consumers.rs::original_guild_benefits_updates_supplied_reward_rows` — opens the original tab, sends both notifications with different data, and checks the displayed item and price visibility.

## Known gaps (current cycle)

- [ ] UNKNOWN: the live list filter and ordering policy, request-to-event causality, and cache invalidation.

## Out of scope

- Purchases, guild perks, and server acknowledgment scheduling.
