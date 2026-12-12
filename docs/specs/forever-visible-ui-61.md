# Forever spell and item tooltips (audit 61)

Forever spell descriptions, item use lines and buff tooltips must show
resolved values for higher buff ranks, Wisdom ticks, Battle
Shout/Thorns/Mark of the Wild, and the next grey consumables — never
`by for .`, `Lasts .`, `within yards`, or a fake `every 1 seconds`.
R88h276 (corrected to Forever 70707 exports) supplies the token
semantics; durations join Camelot DurationIndex to the Retail 70783
table and stay INFERRED for Forever.

## What it must do

- [x] Show Stamina/Intellect amounts and durations for higher buff
  ranks: Power Word: Fortitude R2 (1244, base 10), Arcane Intellect
  R2 (1460, base 7), Prayer of Fortitude (21562, base 56) and Arcane
  Brilliance (23028, base 31), DurationIndex 42 → 1 hour (**INFERRED**
  via 70783), following the 1243/1459 Rank-1 precedent. The same-shape
  sweep (1245/2791/10937/10938, 1461/10156) wires its evidenced rows.
- [x] Show the evidenced Wisdom tick: bases 12/18/40/36/40 for
  19742/19850/25290/25894/25918 with `EffectAuraPeriod` 5000 ms
  presenting as `every 5 seconds` (**INFERRED** millisecond→second
  presentation, R88h276). The constant `1` never renders on Forever.
- [x] Show Battle Shout (5242), Thorns (467) and Mark of the Wild
  amounts/durations from evidenced rows: 5242 base 21 with the
  separate VERIFIED per-level 0.3 field kept (rendering per player
  level **INFERRED**), DurationIndex 25 → 3 min; 467 base 3,
  DurationIndex 6 → 10 min; 9885 armor 385 / attributes 16 /
  resistances 27 (idx 0–2), DurationIndex 42 → 1 hour (all durations
  **INFERRED** via 70783). No Forever radius table is in evidence
  (Retail index 9 = 20 yards is Retail-only), so an unmodelled
  `within $a1 yards` clause omits whole instead of printing
  `within yards`. The probe-1 sweep (1126/5232/5234/6756/8907/9884/
  9885/21849/21850, 11549–11551/25289, 782, 976/10957/10958,
  1038/25895, 20217/25898, 19977–19979/25890, 24705) wires its
  evidenced rows or omits whole; `-30` threat bases render their
  magnitude through the shared amount rule. Radius omission is a
  token-expansion decision on the unresolved `$aN` only — literal
  `within N yards` template text is preserved verbatim.
- [x] Show buff-aura hover text from the selected-cache
  `AuraDescription_lang` on Forever (R88h276 corrected): 467 `$w1`
  in both texts, 1244 `$s1` cast / `$w1` aura, 1460 and Wisdom `$s1`
  in both, 5242 `$s1`/`$a1` cast / `$w1` aura. `$s` and `$w` bind the
  same effect index; the letter is authored per text field.
- [x] Show names, levels and Use lines for Tough Jerky (117, level
  5), Dwarven Mild (422, level 25), Lesser Healing Potion (858,
  level 13) and Healing Potion (929, level 22) — **VERIFIED** in the
  hash-matched Item / subset ItemSparse exports; spells 433/435/
  440/441 carry VERIFIED bases 17/115/160/320. Food totals use the
  single modeled formula `floor(duration/5s) × base` (Drink divisor
  + Food 434 precedent): 51 over INFERRED 18 sec, 460 over INFERRED
  24 sec. `EffectAuraPeriod` is 0 for 433/435 and R88h279 found no
  verified native zero-period policy, so the 5 s divisor is an
  explicit INFERRED model rule; native tick period remains UNKNOWN
  and no tick count is hardcoded.

## How it works

- [Tooltip spell composition](tooltip-spell-composition.md)

## Implementation inventory

- `src/spell_description_resolver.rs` — spell text, `$w`/`$t`
  Forever bindings, minute duration wording, aura-text source,
  radius-clause omission.
- `src/spell_description_resolver/forever_effects.rs` — audit-61
  effect/duration rows, tick periods, modeled item-spell texts.
- `src/spell_description_resolver/effect.rs` — per-level points.
- `src/forever_spell_runtime.rs` — `AuraDescription_lang` exposure.
- `src/items.rs` — Forever item records (117/422/858/929).

## Tests asserting this spec

- `tests/forever_fix_64.rs` checks ranks 1–5 through
  `GameTooltip:SetSpellByID`/`SetItemByID`,
  `C_Spell.GetSpellDescription` and `C_TooltipInfo.GetUnitBuff`
  with Rank-1 controls (1243/1459/1126, items 159/118).
- `spell_description_resolver::tests::forever_audit61_values_render`
  checks amount/tick/radius-clause resolution directly.

## Known gaps

- [ ] **INFERRED:** every duration second (70783 join), the
  5000 ms → 5 s tick presentation, per-level rendering, radius-clause
  omission for unmodelled `$aN`, and the five-second food divisor.
  **UNKNOWN:** Forever radius yardage, native food tick period,
  exact native item Use-line emission.

## Out of scope

Retail 70391 rows (467 formula/DurationIndex 18) must not be
imported into Forever; the ItemSparse/Spell exports are subsets.
