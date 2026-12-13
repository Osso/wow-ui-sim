# Tooltip lane 317 — Forever 1.60.1.70707

## Scope

Investigation record for two rejected `C_TooltipInfo` selector changes
proposed on `lane/tooltip-317`. No getter is added or removed; the R7
publication surface is unchanged. No source behavior differs from base
`7a83d78d65`; this lane ends with spec and test corrections only.

## Defect 1 — generic aura getter must search both polarities (VERIFIED)

- VERIFIED (Retail 12.1.5.70783 and Forever 1.60.1.70707
  `Blizzard_APIDocumentationGenerated/TooltipInfoDocumentation.lua:1224`):
  `GetUnitAuraByAuraInstanceID` documentation states the filters "will
  always at least include the typically mutually exclusive HELPFUL|HARMFUL
  regardless of what the argument value is set to". Argument 3 therefore
  never restricts the generic getter to one polarity.
- VERIFIED (base `tooltip_for_aura_instance`, `helpful: Option<bool>`):
  `Some(true)`/`Some(false)` select Helpful/Harmful for the buff/debuff
  getters; `None` (the generic getter) searches Helpful then Harmful.
  Argument 3 is authenticated by `authenticate_arguments` and otherwise
  ignored in `push_tooltip`, matching
  [tooltip-aura-instance-security](tooltip-aura-instance-security.md).
- VERIFIED (Retail tests): `public_payload_classification_misses_and_ignored_filter`
  asserts HELPFUL/HARMFUL/other filters equal the unfiltered baseline for
  every class; `secure_authentic_optional_string_and_nil_remain_ignored`
  pins the same for secret strings. The rejected head filtered the generic
  getter by argument 3 via `filter_from_str`, breaking both.
- VERIFIED (original consumer): Forever `Blizzard_BuffFrame/BuffFrame.lua:1215,1290,1408`
  passes `self:GetFilter()` only to `SetUnitDebuffByAuraInstanceID`
  (the debuff accessor); `SetUnitAuraByAuraInstanceID` calls at lines
  915, 1217, 1292, 1410 pass no filter. No original consumer relies on
  generic-getter polarity filtering.
- Disposition: the head's `Option<AuraFilter>` change is reverted. The
  buff/debuff specialized polarity that existed on base is kept; the
  generic getter keeps its both-polarity lookup. The rejected test
  `tests/tooltip_forever317_aura_instance_filter.rs` asserted the opposite
  of the documented behavior and is deleted, not corrected, because no
  genuine defect remains.

## Defect 2 — fractional numeric selector arguments (UNKNOWN)

- UNKNOWN: native fractional-argument behavior for the legacy tooltip
  selectors (`GetBagItem`, `GetAction`, `GetSpellBookItem`,
  `GetInventoryItem`, `GetShapeshift`, `GetTalent`, `GetSpellByID`,
  `GetItemByID`, `GetUnitBuff`, `GetUnitAura`) and for the indexed
  `GetUnitBuff`/`GetUnitDebuff` `parse_index` has no getter-specific
  native evidence. No original Forever consumer passes a fraction
  (file:line proof would be required to change this; none was found).
- VERIFIED (existing Retail contracts): fraction rejection is pinned by
  `tests/tooltip_unit_debuff_security.rs`
  (`fractional_nonfinite_and_out_of_i32_indexes_are_inferred_errors`,
  spec [tooltip-unit-debuff-security](tooltip-unit-debuff-security.md))
  and the strict `FromStack` errors of the legacy probes. The rejected
  head's truncating readers changed `GetAction(-1)` error text, contradicting
  the base contract recorded in earlier tooltip specs, and unwrapped
  secret numbers that `FromStack` rejected.
- Disposition: `truncating_signed`/`truncating_unsigned` and the
  `parse_index` truncation are reverted; base readers and error behavior
  are restored on all profiles. The rejected test
  `tests/tooltip_forever317_numeric_args.rs` is deleted. Fractional
  behavior stays UNKNOWN and unimplemented pending native evidence.

## Out of scope / unchanged

- `C_TooltipInfo.GetAura` publication is unchanged (UNKNOWN native
  existence on Forever; no original consumer found in the Forever cache).
- Retail and PTR selectors keep base behavior exactly; the corrected
  head is byte-identical to base `7a83d78d65` under `src/`.

## Tests

No new tests. The reverted tests are deleted; existing Retail security
suites (`tooltip_aura_instance_security`,
`tooltip_unit_debuff_security`, `tooltip_unit_buff_security`) and the
prior tooltip/aura selectors are re-run on Retail and Forever as
preservation evidence.
