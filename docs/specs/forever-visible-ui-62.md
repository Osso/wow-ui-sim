# Forever spell and item tooltips (audits 62–63)

## Audit 62 (FF65)

Forever spell descriptions and buff-aura hover text must show resolved
values for the remaining ranks of Thorns, Battle Shout, Divine Spirit,
Blessing of Might, Blessing of Wisdom and Prayer of Fortitude — never
`causing Nature damage … Lasts .`, `by .`, `restoring mana every
seconds for .`, or `by for .`. **VERIFIED:** the 32 spell IDs below share
six exact `(Description_lang, AuraDescription_lang)` pairs with the 12
audit-62 spells in the selected `1.60.1.70685` cache (SHA-256
`baafb9369a8214a5d793fba12cadec875f7f4a0c4ff8e569d6faac21b2bcac7b`),
each with one default `SpellMisc` and one default index-zero
`SpellEffect`. Base points, per-level growth and aura periods below are
**VERIFIED** as exported in that cache (and equal to the 70707 exports in
R88h284). Rendering them — `base + level × growth` rounded to four
decimals, periods divided by 1000, durations joined to the Retail 70783
`SpellDuration` table by `DurationIndex` — is **INFERRED**; no native
rendered value is claimed. FF65 reads these fields from the selected
cache instead of duplicating them as a per-ID table.

## What it must do

- [x] Thorns (R3–R6): 1075/8914 bases 9/12, plus 9756/9910 bases 15/18;
  DurationIndex 6 → 10 min (INFERRED). R1/R2 controls 467/782 unchanged.
- [x] Battle Shout: 6673 Rank 1 base 9 and 6192 Rank 3 base 33, both with
  VERIFIED per-level growth 0.30000001192 (15/39 at player level 20, 30/54
  at level 70 in the simulator; native scaling INFERRED);
  DurationIndex 25 → 3 min (INFERRED). Controls 5242/11549–11551/25289
  unchanged. The `within $a1 yards` radius clause still omits whole
  (index 9 radius is VERIFIED in Retail 70391 only; no Forever radius
  table is in evidence).
- [x] Divine Spirit: 14752/14818 bases 17/23 and 14819/27841 bases 33/40;
  DurationIndex 42 → 1 hour (INFERRED).
- [x] Blessing of Might: 19740/19834 bases 14/25 and 19835/19836/19837/
  19838/25291 bases 40/61/83/112/133; DurationIndex 42 → 1 hour
  (INFERRED).
- [x] Blessing of Wisdom: 19852/19853/19854 bases 24/30/36 with VERIFIED
  `EffectAuraPeriod=5000`, presented as `every 5 seconds` together with
  the 1-hour duration (both INFERRED presentation). Controls
  19742/19850/25290/25894/25918 unchanged.
- [x] Prayer of Fortitude: 21564 Rank 2 base 70; DurationIndex 42 →
  1 hour (INFERRED). Control 21562 unchanged.
- [x] Aura hover (index and instance routes): the selected-cache
  `AuraDescription_lang` renders the same modeled amounts, and
  `C_TooltipInfo.GetUnitBuffByAuraInstanceID` agrees with
  `C_TooltipInfo.GetUnitBuff` for these spells (FF61 precedent).
- [x] Preserve FF64 behavior: every pre-existing hardcoded effect/duration
  row wins over the cache fallback.
- [x] Correct the FF64 test label: spell 11551 is Battle Shout Rank 6,
  not Rank 3 (VERIFIED in the selected cache `NameSubtext_lang`).

## Audit 63 (FF66)

**VERIFIED:** Audit 63 reproduced `for .`, `by for .`, and missing
buff amounts through selected Blizzard consumers on simulator commit
`b2e796e45a198ab58762cfd7c59991451de5a5a7` at player level 20
(`handoff/dots/forever-visible-ui-63/REPORT.md`). **VERIFIED:**
`handoff/dots/forever-visible-ui-63/selected-joined.json` records the
spell text, index-zero effect data, and duration indices from the
selected Forever cache `1.60.1.70685`. **VERIFIED:** the Retail
`handoff/dots/forever-fix-63/SpellDuration-70783.csv` gives 600000 ms
for index 6, 1200000 ms for index 40, 3600000 ms for index 42, and
`-1` for index 21. Using these positive durations in Forever is
**INFERRED**, not evidence of native Forever presentation.

- [x] Extend the Forever selected-cache gate by exactly 131, 5697,
  25782, 25916, 27681, 27683, and 30754 (39 IDs total). Preserve the
  precedence of the FF64 rows and the existing FF65 output. Do not
  admit 24705 or map duration indices 21 or 367.
- [x] Water Breathing (131) and Unending Breath (5697): render `Allows
  the target to breathe underwater for 10 min.` from the verified
  `$d`-only description and index 6 (INFERRED presentation). Preserve
  the literal aura text `Waterbreathing.` and `Underwater Breathing.`
  respectively.
- [x] Prayer of Spirit (27681) and Prayer of Shadow Protection (27683):
  render `Spirit by 40 for 1 hour` and `Shadow resistance by 60 for 20 min`
  in their cast descriptions (INFERRED presentation from verified
  base/index pairs 40/42 and 60/40). Render the respective amounts 40
  and 60 in the buff-aura text.
- [x] Greater Blessing of Might (25782/25916): omit only ` by $s1` in
  cast and buff-aura text. Preserve the rest of the text, including
  `for 1 hour` in the cast description (INFERRED from index 42) and the
  one-Blessing sentence. The verified bases 112/133 both have
  `EffectBonusCoefficient = 1.0`; do not render those bases as final
  amounts or guess the coefficient-scaled amounts. The nonzero
  coefficient blocks amount resolution, not duration resolution.
- [x] Cenarion Favor (30754): render `Increases Cenarion Circle reputation
  gained from killing monsters by 25%.` only in the buff-aura text
  (INFERRED from verified base 25). Keep the cast description empty as
  in the verified cache. Do not render the negative duration sentinel
  for index 21 or infer a native duration from it.

## How it works

- [Tooltip spell composition](tooltip-spell-composition.md)

## Implementation inventory

- `src/forever_spell_runtime.rs` — default index-0 `SpellEffect` fields
  (base, `EffectRealPointsPerLevel`, `EffectAuraPeriod`, and coefficients)
  and the default-misc `DurationIndex` for each selected spell. Only Forever
  decodes these inputs. Missing numeric fields are errors, not zeroes.
- `src/spell_description_resolver/forever_effects.rs` — `cache_effect`
  and `cache_duration` fallbacks after the FF64 rows. The FF66 contract
  extends the 32-ID FF65 gate by the seven audit-63 IDs above.
- `src/spell_description_resolver.rs` — `forever_audit62_values_render_at_level_20`
  unit test (distinct level 20).

## Tests asserting this spec

- `tests/forever_fix_65.rs` — cast descriptions for all six families,
  aura index/instance agreement, and the unchecked candidates beyond
  the reproduced 12 (9756/9910, 14819/27841, 19835–19838/25291).
- `spell_description_resolver::tests::forever_audit62_values_render_at_level_20`
  — cast-amount, tick and duration rendering at player level 20.
- `tests/forever_fix_66.rs` — FF66 regression assertions for
  `C_Spell.GetSpellDescription`, `GameTooltip:SetSpellByID`, and buff
  hover by index and aura instance ID. VERIFIED on `9eadc0d455`: all three Forever cases passed.

## Known gaps

- [ ] **UNKNOWN:** Forever-native rendered amounts and rounding, the
  Forever duration table and wording, radius yardage for index 9, and
  whether an empty clause is ever native (R88h284 Q6). For FF66,
  native presentation remains **UNKNOWN**, including the Greater Might
  coefficient-scaled amounts and how the client treats indices 40 and 21.

## Out of scope

- Item 761: its 70707 record is a deprecated trout (VERIFIED as
  exported); neither current availability nor native tooltip
  eligibility follows, so FF65 makes no catalog change for it.
- Retail 70391 rows must not be imported into Forever.
