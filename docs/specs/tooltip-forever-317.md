# Tooltip lane 317 — Forever 1.60.1.70707

## Scope

Two producer defects on the Forever profile, both in `C_TooltipInfo`
selectors reached through `TooltipDataHandler` accessor mappings. No
getter is added or removed; the R7 publication surface is unchanged.

Evidence labels below are per-sentence. Native questions Q1–Q4 were sent
to the decompilation session; no reply was received before this lane
closed, so every native-semantics claim here is INFERRED.

## Defect 1 — fractional numeric selector arguments error instead of truncating

- INFERRED (tooltip-317): fractional values passed to the legacy tooltip
  selectors (`GetBagItem`, `GetAction`, `GetSpellBookItem`,
  `GetInventoryItem`, `GetShapeshift`, `GetTalent`, `GetSpellByID`,
  `GetItemByID`, `GetUnitBuff`, `GetUnitAura`) truncate toward zero,
  matching the established one-based readers in
  `src/c_api/tooltip_getter_args.rs`, instead of raising the strict
  `FromStack` "expected integer, got non-integer number" error.
- VERIFIED (tooltip-317 RED): at `2ed0f827cdb353c2fa8617dbbf76031e66c2a723`
  the fractional test fails with `expected integer, got non-integer number
  at argument 1` (see handoff `red/` logs).
- Fix: `truncating_signed` / `truncating_unsigned` in
  `src/c_api/tooltip_getter_args.rs`, used by the legacy probes in
  `tooltip_info/probes.rs`. Integral, non-numeric, non-finite, and
  out-of-range values keep the strict readers' messages.
- Original consumers (TOC-selected, unconditioned accessor mappings in
  `Blizzard_SharedXMLGame` `TooltipDataHandler.lua`): `SetBagItem`,
  `SetSpellByID`, `SetAction`, `SetSpellBookItem`, `SetInventoryItem`,
  `SetTalent`, `SetShapeshift` (e.g. `Blizzard_ActionBar` `StanceBar.lua`),
  `SetUnitBuff`. Consumers never pass fractions; this pins the producer
  contract those accessors expose.

## Defect 2 — aura-instance getters ignore the filter/polarity restriction

- INFERRED (tooltip-317): `GetUnitAuraByAuraInstanceID(unit, id, filter)`
  restricts the selected instance to `filter`'s polarity through the
  shared filter vocabulary (`filter_from_str`); MAW and EXTERNAL_DEFENSIVE
  match no modelled aura. `GetUnitBuffByAuraInstanceID` /
  `GetUnitDebuffByAuraInstanceID` keep their fixed polarity.
- VERIFIED (tooltip-317 RED): at the same RED commit the aura-instance
  test fails with `helpful instance + HARMFUL must publish nothing` —
  a helpful instance was published for a HARMFUL filter.
- Fix: `push_tooltip` in `src/c_api/c_tooltip_info_aura_instance.rs`
  derives the expected filter (fixed polarity for buff/debuff getters,
  argument 3 for the aura getter, rejecting a present non-string filter)
  and passes `Option<AuraFilter>` to `tooltip_for_aura_instance`.
- Original consumer: `Blizzard_BuffFrame` `AuraButtonMixin` hover passes
  `self:GetFilter()` to `SetUnitDebuffByAuraInstanceID` /
  `SetUnitAuraByAuraInstanceID` (TOC-selected, unconditioned).

## Tests

- `tests/tooltip_forever317_numeric_args.rs` —
  `tooltip_forever317_numeric_args::forever317_fractional_numeric_args_truncate_toward_zero`
- `tests/tooltip_forever317_aura_instance_filter.rs` —
  `tooltip_forever317_aura_instance_filter::forever317_aura_instance_tooltips_honor_polarity_filter`

Both use distinct supplied inputs per getter so a constant producer
cannot pass. RED/GREEN logs live under
`~/.local/state/wow-ui-sim/handoff/tooltip-317/` (`red/`, `wowforever/`,
`retail/`).

## Out of scope / unchanged

- `C_TooltipInfo.GetAura` publication is unchanged (UNKNOWN native
  existence on Forever; no original consumer found in the Forever cache).
- Retail-profile selectors are unaffected except that the shared
  `tooltip_for_aura_instance` signature changed; Retail tooltip tests
  are re-run in the same slot.
