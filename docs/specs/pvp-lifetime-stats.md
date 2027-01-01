# PvP lifetime stats

`GetPVPLifetimeStats` reads the simulator's supplied lifetime honor snapshot on Retail, WoW Forever and Wrath. Its native output shape remains **INFERRED R88g9 (native evidence pending)**.

## What it must do

- [x] Return the supplied honorable-kill count, dishonorable-kill count, and highest rank in that order on Retail and WoW Forever.
- [x] Return the honorable-kill count and the highest rank on Wrath. INFERRED from the stock 3.3.5 `HonorFrame.lua`.
- [x] Return different seeded snapshots without substituting a constant.

## How it works

- [PvP probes](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/lua_api/globals/pvp_probes.rs` — query registration of all clients and state read.
- `crates/sim-social/src/lua_api/globals/admin_pvp_guild.rs` — validated host input for lifetime snapshot fields.

## Tests asserting this spec

- `tests/pvp_lifetime_stats.rs`

## Known gaps (current cycle)

- [ ] Confirm the native return count and field order for Retail, Forever and Wrath (R88g9).

## Out of scope

- Honor event production and lifetime counter mutation; this query reads only the supplied snapshot.
