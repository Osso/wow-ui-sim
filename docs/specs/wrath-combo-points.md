# Wrath target-bound combo points

Wrath publishes the existing target-bound simulator combo pool in `src/lua_api/globals/real/combo_points.rs`. Main authorized this projection and the zero-when-unsupplied policy on 2026-10-17. This is a simulator contract, not native parity.

## What it must do

- [x] Original `ComboFrame.lua:20` reads `GetComboPoints(PlayerFrame.unit, "target")`; absent/unsupplied targets return zero and hide the frame and its first highlight/shine.
- [x] `A_Admin.SetPlayerPower(count, max, 4)` binds the existing secondary pool to the selected target GUID, as on [Forever](forever-combo-points.md). Original ComboFrame shows supplied points; swapping targets hides stale points without changing UnitPower.
- [x] Resolved nonplayer owners without supplied combo state return zero on Wrath, not an ownership error. Retail's player-owned and Forever's existing query/error policies stay unchanged.
- [ ] Without a supplied pool, `UnitPowerMax(unit, 4)` is 5 on Wrath, Mists, Era and Anniversary: `MAX_COMBO_POINTS` in their `TargetFrame.lua`, and five points in `ComboFrame.xml`.

### Events (Wrath, Mists, Era, Anniversary)

- [ ] Every `A_Admin.SetPlayerPower(count, max, 4)` updates the vendor ComboFrame without a new target or a world entry.
- [ ] Wrath sends `UNIT_COMBO_POINTS("player")`. VERIFIED: `FrameXML/ComboFrame.xml:117` registers it and `FrameXML/ComboFrame.lua:11-15` compares the first argument with `PlayerFrame.unit`.
- [ ] Mists, Era and Anniversary send `UNIT_MAXPOWER("player", "COMBO_POINTS")` if the maximum changed, then `UNIT_POWER_FREQUENT("player", "COMBO_POINTS")`. VERIFIED: `Blizzard_UnitFrame/Classic/ComboFrame.lua:11-12` registers both and `UnitDocumentation.lua` declares the arguments `unitTarget, powerType`. INFERRED: the token and the order.
- [ ] Mists, Era and Anniversary then send `UNIT_POWER_UPDATE("player", "COMBO_POINTS")`, and the vendor combat text shows the points. VERIFIED: `Blizzard_CombatText/Shared/CombatText.lua:77-91` and `CombatTextUtil.lua:51-68` read the unit, the token and `GetComboPoints`. INFERRED: the order after `UNIT_POWER_FREQUENT`.
- UNKNOWN: whether the native clients send an event for an equal count. The simulator sends it, because the input can move an equal count to another target.

## How it works

- [Target-bound ownership](../wiki/investigations/forever-combo-points.md)
- [Admin health/power inputs](../admin-api/health-power.md)

## Implementation inventory

- `src/lua_api/globals/real/combo_points.rs`: shared profile selection, assignment, query and events.
- `src/lua_api/globals/admin.rs`: forwards combo inputs to that model; player-pool profiles remain unbound.
- `src/lua_api/state_types/character_world.rs`: passive optional target GUID; unused outside target-bound profiles.
- `src/lua_api/globals/register.rs`: Wrath publication.

## Tests asserting this spec

`tests/wrath_unmasked_residuals.rs`: full unchanged ComboFrame.lua plus ordinary frame fixtures, no replacement count or fade functions; supplied tests load the unchanged UIParent.lua fade implementation.

`tests/click_targeting/forever_regressions.rs::combo_frame_follows_the_points_without_a_new_target`: the full UI and the events, on the four Classic clients.

`tests/click_targeting/forever_regressions.rs::combat_text_shows_the_combo_points`: the vendor `Blizzard_CombatText` on Mists, Era and Anniversary.

## Known gaps (current cycle)

- [x] Original absent-global RED at ComboFrame.lua:20 on empty and supplied paths; both GREEN in the d11a25154 sealed Wrath43 gate. The resolved nonplayer zero control also passes separately after its fixture assertion was added. Startup no longer fails at ComboFrame:20; it next exposes UnitIsTalking at PlayerFrame.lua:150.
- [x] Both existing Retail combo tests pass; the identical experiment against exact d4 and current Retail libraries returns byte-identical 535-byte admin/query traces (SHA-256 `27356d533851e86f9773b22db33b73efd8e66ff41e5be53791fba2aa17bff983`). Five unchanged Forever model cases and its corrected original-consumer case pass; Retail/Forever startups both return `[]`. This is bounded observable preservation, not binary/native identity.
- [x] Final Wrath/default checks pass on the rebased production inputs; the [final bounded gate](wrath-startup-capability-defaults.md#final-bounded-proof--2026-10-17) records Wrath48 and startup15/21. Whole Wrath startup still exits1; no clean-profile/native claim.

## Out of scope

Native parity, multi-target accumulation, combat-generated gains, new ownership models and vendor edits. Existing [Retail](retail-combo-points.md) and [Forever](forever-combo-points.md) policies are not redefined.

## Mists, Era and Anniversary

- [ ] `GetComboPoints(unit, target)` uses the same target-bound pool and returns zero for other owners. INFERRED: the player-owned pool came with patch 6.0.2, after these clients.
