# Evoker Essence recharge

Retail's original `Blizzard_UnitFrame/Mainline/EssenceFramePlayer.lua:8–43,63–86` displays completed pips from `UnitPower`, then animates the next pip from `UnitPartialPower` and `GetPowerRegenForPowerType`.

## What it must do

- [x] Supply Essence to the secondary pool without replacing the player's primary displayed resource. The original HUD animates the next pip for more than one starting count, and moves to the next pip when a point completes.
- [x] The partial getter supplies 500 halfway through a pip, and the base regen query supplies 0.2 per second for the unsupplied Evoker rate. Retail 70783 `PowerType` row 130 supplies five default pips and about 0.2 points per second in both columns; the original HUD supplies the raw display scale of 1000.
- INFERRED (R88h154): the simulator advances progress on each tick and notifies `UNIT_POWER_FREQUENT` when a full point accrues. Exact native modifiers, rounding and event order are unknown.

## How it works

- [Retail audit-9 producer boundaries](../wiki/investigations/retail-visible-ui-audit9.md)

## Implementation inventory

- `src/lua_api/globals/real/essence.rs`: secondary pool initialization, fractional advancement and event publication.
- `src/lua_api/globals/real/combat_stats/retail_inputs.rs`: regen query and `UnitPartialPower` registration. See Retail `UnitDocumentation.lua:2528–2544` and `PlayerScriptDocumentation.lua:709–725`.

## Tests asserting this spec

- `tests/retail_visible_ui_9.rs::original_evoker_hud_starts_and_advances_two_distinct_essence_pips`

## Out of scope

Native haste, spell spending, and external unit fractional-power snapshots.
