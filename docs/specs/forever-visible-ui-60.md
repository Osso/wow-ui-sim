# Forever spell and item tooltips (audit 60)

Forever spell descriptions, item use lines and buff tooltips must show
resolved values, not raw tokens. R88h273 distinguishes the 70707 effect
and duration-index records from the partial Spell and ItemSparse exports.

## What it must do

- [x] Show damage for Frostbolt (116) and Shadow Word: Pain (589), and
  Stamina for Power Word: Fortitude (1243). Do not display unresolved
  `s1`, `o2`, `228597s1` or `for 0`. **VERIFIED in the exported template:**
  Frostbolt has minimum and maximum operands (R88h273, Spell subset).
  **VERIFIED in the simulator:** it shows one modeled amount, not that
  range.
- [x] Keep Drink (430) and Spring Water (159) consistent. **VERIFIED in
  the export:** Drink uses `${($s1/5)*$d}`. **VERIFIED in the simulator:**
  with base 42 and an **INFERRED** 18 seconds, both show 151 mana.
- [x] Preserve Food (434) as a periodic total, not the Drink expression.
  **VERIFIED in the export:** the template uses `$o1` over `$d`; effect
  row 686231 has base 58 and `EffectAuraPeriod=0`. **VERIFIED in the
  simulator:** it displays 232 health over 21 seconds using the modeled
  formula documented in [audit 61](forever-visible-ui-61.md). The
  duration is **INFERRED** from Forever index 86 and the Retail 70783
  row. R88h279 does not establish native tick timing or total rounding.
- [x] Show names and item levels for Minor Healthstone (5512, item level
  10) and Dalaran Sharp (414, 15), **VERIFIED as exported** in the
  ItemSparse subset. Item 118 is Minor Healing Potion, not spell 118
  (Polymorph in the Spell subset). **VERIFIED in the simulator:** the
  potion's Use line shows 80 health from spell 439.
- [ ] Omit unresolved tokens, radii, durations and expressions on Forever
  without changing Retail output.

## How it works

- [Tooltip spell composition](tooltip-spell-composition.md)

## Implementation inventory

- `src/spell_description_resolver.rs` — spell text and expression evaluation.
- `src/spell_description_resolver/forever_effects.rs` — Forever effects and duration estimates.
- `src/items.rs` — Forever item records.

## Tests asserting this spec

- `tests/forever_fix_63.rs` checks Frostbolt with `GameTooltip:SetSpellByID`
  and reads Frostbolt, Pain, Fortitude and Fireball via `C_Spell.GetSpellDescription`.
  It checks Fortitude (1243) and Arcane Intellect (1459) via
  `C_TooltipInfo.GetUnitBuff`. **VERIFIED** in the FF64 final receipt
  for `abb5639c27`: the updated aura controls passed with aura wording
  and reject the appended cast phrase `for 1 hour`.
  The Spring Water test compares the item tooltip with Drink and checks
  Food's spell description separately. Other item cases use `SetItemByID`.
- `spell_description_resolver::tests::forever_*` checks omission and modeled values.

## Known gaps (current cycle)

- [ ] **INFERRED:** duration seconds use Retail 70783 data with Forever
  duration indices, including index 28 (5 seconds) for Frostbolt.
- [ ] **UNKNOWN:** native Frostbolt range and rounding, Food tick period,
  and exact native item Use-line emission.

## Out of scope

The Spell and ItemSparse subsets cannot establish full catalog coverage.
