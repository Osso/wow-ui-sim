# Dungeon finder: cooldowns and the weekly cap of a reward

## What it must do

- [ ] `GetLFGRandomCooldownExpiration()` gives the `GetTime` deadline of the random dungeon cooldown of the player, or nil. `A_Admin.SetLFGRandomCooldownExpiration(deadline)` sets it. INFERRED: the same contract as [the deserter deadline](lfg-legacy-retire-workarounds-102.md).
- [ ] `UnitHasLFGDeserter(unit)` and `UnitHasLFGRandomCooldown(unit)` follow those deadlines for the player under each of its unit tokens. `A_Admin.SetUnitLFGCooldown(unit, kind, active)` sets the state of a group member; `kind` is `"deserter"` or `"random"`. The default is no cooldown.
- [ ] Each change sends `LFG_COOLDOWNS_UPDATED`, and the stock dungeon finder names the members that cannot queue.
- [ ] `GetLFGDungeonRewardCapInfo(dungeonID)` gives the first currency of [the reward](lfg-reward-writer.md), its amount, and the earned amounts and limits; the last value tells a weekly cap. Nothing when that currency has no weekly maximum. INFERRED: no client table has a cap for one source only, so each limit is the weekly maximum of the currency.

## Implementation inventory

- `src/lua_api/globals/real/lfd_deserter.rs`
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs`

## Tests asserting this spec

- `tests/blizzard_group_finder_loads.rs`: `original_lfd_cooldown_*`
- `tests/lfd_globals.rs`: `the_stock_frame_counts_the_runs_to_the_weekly_cap`
