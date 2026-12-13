# Tooltip lane 317 — Forever 1.60.1.70707

## Scope

Investigation record for two rejected `C_TooltipInfo` selector changes
proposed on `lane/tooltip-317`, plus the tooltip-324 clean-room
corrections (C2-C5). This lane ends with spec, test and source
corrections cited below; the R7 publication surface is unchanged apart
from the VERIFIED-absent `GetAura` removal.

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
  VERIFIED plumbing (private-tooltipQ24-20261212/answer.md:17): arg3 is
  read into `arguments.filter` and passed to the native builder
  (`BuildAuraTooltip(builder, unitToken, auraInstanceID, filter, 2)`).
  The simulator now forwards the authenticated arg3 to
  `tooltip_for_aura_instance` as a plumbing change with no behavior
  change: mismatch effect inside the builder is UNKNOWN
  (answer.md:19; no filter-string comparison/branch in either retained
  body, answer.md:18), and the documented HELPFUL|HARMFUL inclusion
  above keeps both-polarity generic results. See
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

- `C_TooltipInfo.GetAura`: VERIFIED absent (private-tooltipQ13-20261212/
  answer.md:4 — exact GetAura-as-C_TooltipInfo-member patterns have 0 hits
  in the Retail 70688 and Forever 70707 retained trees). Registration
  removed in `tooltip_info/mod.rs` (was line 680) on all profiles: no
  profile declares it in the cached `TooltipInfoDocumentation.lua`
  (retail, ptr, wowforever, mists, era, anniversary checked; wrath has no
  such declaration file). The former probe is deleted; no test asserted
  it. API audits re-run clean.
- Retail and PTR selectors keep base behavior exactly; the corrected
  head is byte-identical to base `7a83d78d65` under `src/`.

## Tests

No new tests. The reverted tests are deleted; existing Retail security
suites (`tooltip_aura_instance_security`,
`tooltip_unit_debuff_security`, `tooltip_unit_buff_security`) and the
prior tooltip/aura selectors are re-run on Retail and Forever as
preservation evidence.
