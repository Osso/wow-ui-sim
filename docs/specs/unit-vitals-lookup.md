# Shared unit-vitals lookup

`UnitHealth`, `UnitHealthMax`, `UnitPower`, `UnitPowerMax` and their derived percentage queries read modeled unit vitals. This contract covers the shared query surface in `src/lua_api/globals/utility_system_spell/spell_api.rs`; see [Lua API architecture](../lua-api.md).

## What it must do

- [x] Preserve player health, power, and supported player secondary resources.
- [x] Read distinct modeled target, focus, party, and raid-alias values rather than player values.
- [x] Return numeric zero for absent target, inactive party/raid, and unknown tokens in health/max, power/max, percentage, and explicit secondary-power queries. This absent-unit zero is simulator policy inferred from the numeric API declarations and `UnitExists` state, not native-verified behavior.
- [ ] Preserve existing power-type metadata defaults for absent units (`0`, `MANA`); do not infer native metadata semantics from the numeric vitals contract.
- [x] Exclude targeting-only synthetic units such as `enemy1` from numeric queries when the unit-existence model says they do not exist.
- [ ] Mists: Burning Embers (14), Demonic Fury (15), Balance (26) and Shadow Orbs (28) are resources next to mana, as in `Enum.PowerType` of 5.5.4. INFERRED maxima until a supplied value: 40 (ten parts for each of four embers), 1000, 100 and 3; the current value is 0.
- [ ] Mists: `GetEclipseDirection()` returns `none`, `sun` or `moon`. `A_Admin.SetEclipseDirection(direction)` changes it and fires `ECLIPSE_DIRECTION_CHANGE(direction)`. The bar of a balance druid reads both.
- [x] Return exactly one value from `UnitPowerMax`: the maximum resource amount. Both cached current `UnitDocumentation.lua` and Wrath Classic 3.4.3 source documentation declare only `maxPower`.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/utility_system_spell/spell_api.rs`: shared lookup and power queries.
- `crates/sim-combat/src/lua_api/globals/real/mists_eclipse.rs`: the eclipse direction.
- `src/lua_api/globals/targeting_verbs.rs`: modeled snapshot resolver.
- `src/lua_api/globals/group_queries.rs`: existing party/raid active-unit policy.
- `src/lua_api/globals/unit_stats.rs`: unrelated combat-stat queries. Before `19757e081`, its late registration of duplicate `UnitHealthMax` and `UnitPowerMax` handlers overwrote the shared handlers; those duplicate handlers are deleted.

## Tests asserting this spec

- `tests/admin_health_power_api.rs`: modeled target/focus, active-group, absent-token, and targeting-only seed regressions; the new seed case was RED before the registration fix.
- `tests/mists_windows.rs`: the eclipse bar and the warlock and priest resources.
- `tests/unit_stats.rs`: maximum-health behavior, explicitly selected secondary pool, and a `select('#', UnitPowerMax("player")) == 1` regression; the single-result case was RED before the registration fix.

## Known gaps (current cycle)

Independent grouped integration passes on `gui,client-wrath` (74 cases) and `gui,client-retail` (87 cases), including focus and stat controls. Exact commands and source scope: `/tmp/cross-version-batch-proof.md`. Native behavior and untested profiles remain outside this proof.
- [ ] Preserve the return-metadata boundary: local current and read-only Wrath 3.4.3 `UnitDocumentation.lua` declarations establish one `maxPower` result, but do not establish absent-unit values, coercion, `unmodified` behavior, or secret/restriction semantics.

## Out of scope

Unit-identity expansion, new unit/resource models, native absent-unit or power-type metadata claims, profile-gated behavior changes, security changes.
