# Legacy reward pack catalog

INFERRED Retail 12.1.5 projections of supplied reward records. VERIFIED game publication in `data/project/secure-publication/retail-12-1-5-70688.csv:5707–5712` and consumer shape in `Blizzard_FrameXML/PVPHonorSystem.lua:117,266–285`.

## What it must do

- [x] `GetRewardPackItems` returns the selected pack's item IDs.
- [x] `GetRewardPackCurrencies` returns rows with `currencyType` and `quantity` for that pack.
- [x] `GetRewardPackMoney`, `GetRewardPackArtifactPower`, and `GetRewardPackTitle` return the corresponding supplied values.
- [x] `GetRewardPackTitleName` maps the title ID to supplied title text; `PVPHonorRewardTitleMixin:Set` displays that name.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/real/reward_packs.rs` — legacy API projections.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — supplied reward pack and title catalogs.

## Tests asserting this spec

- `tests/api_gaps_78_consumers.rs` — six `reward_pack_*` selectors.

## Known gaps

- [ ] UNKNOWN native missing-ID and absent-value conventions.
- [ ] VERIFIED `PVPHonorSystem_GetNextReward` sets `rewardPackID` to nil; its pack query branch cannot currently run. Five tests call the APIs directly, without claiming original consumer coverage.

## Out of scope

- Native reward generation, acquisition and enabling the disabled Blizzard reward branch.
