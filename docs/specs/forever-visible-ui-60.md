# Forever spell and item tooltips (audit 60)

Forever spell descriptions, item use lines and buff tooltips must show
resolved values, not raw tokens. R88h273 distinguishes the 70707 effect
and duration-index records from the partial Spell and ItemSparse exports.

## What it must do

- [x] Show damage for Frostbolt (116) and Shadow Word: Pain (589), and
  Stamina for Power Word: Fortitude (1243). Do not display unresolved
  `s1`, `o2`, `228597s1` or `for 0`. **VERIFIED in the exported template:**
  Frostbolt has minimum and maximum operands. The simulator shows one
  modeled amount, not that range.
- [x] Keep Drink (430) and Spring Water (159) consistent. **VERIFIED in
  the export:** Drink uses `${($s1/5)*$d}`. **VERIFIED in the simulator:**
  with base 42 and an **INFERRED** 18 seconds, both show 151 mana.
- [x] Preserve Food (434) as a periodic total, not the Drink expression.
  **VERIFIED in the export:** the template uses `$o1` over `$d`; effect
  row 686231 has base 58 and `EffectAuraPeriod=0`. **VERIFIED in the
  simulator:** it displays 232 health using an assumed five-second period
  and an **INFERRED** duration of 21 seconds. The row does not establish
  that period or total.
- [x] Show names and levels for Minor Healthstone (5512, level 10) and
  Dalaran Sharp (414, level 15), **VERIFIED in the ItemSparse export**.
  Item 118 is Minor Healing Potion, not spell 118 (Polymorph). **VERIFIED
  in the simulator:** its Use line shows 80 health from spell 439.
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
  It checks Fortitude and Arcane Intellect via `C_TooltipInfo.GetUnitBuff`.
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
