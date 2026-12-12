# Forever spell and item tooltips (audit 61)

Forever spell descriptions, item use lines and buff tooltips must show
resolved values for higher buff ranks, Wisdom ticks, Battle
Shout/Thorns/Mark of the Wild, and the next grey consumables — never
`by for .`, `Lasts .`, `within yards`, or a fake `every 1 seconds`.
**VERIFIED:** the FF64 coordinator comparison matches all 66 new
modeled effect entries to the hash-matched Forever 70707 SpellEffect
export. The Item and SpellMisc exports also match the recorded 70707
hashes. Spell and ItemSparse rows are **VERIFIED as exported** only;
those exports are subsets. Duration values and wording are **INFERRED**
for Forever from its SpellMisc indices and the Retail 70783 duration
export. R88h276 documents the stored spell and aura tokens and separates
those observations from native rendering inferences.

## What it must do

- [x] Show Stamina/Intellect amounts and durations for higher buff
  ranks: Power Word: Fortitude R2 (1244, base 10), Arcane Intellect
  R2 (1460, base 7), Prayer of Fortitude (21562, base 56) and Arcane
  Brilliance (23028, base 31), DurationIndex 42 → 1 hour (**INFERRED**
  via 70783), following the 1243/1459 Rank-1 precedent. The same-shape
  sweep (1245/2791/10937/10938, 1461/10156) wires its evidenced rows.
- [x] Show the evidenced Wisdom tick: bases 12/18/40/36/40 for
  19742/19850/25290/25894/25918. **VERIFIED:** all five rows store
  `EffectAuraPeriod=5000` (coordinator comparison; R88h276 documents
  19742 and 25894). The simulator presents this as `every 5 seconds`
  (**INFERRED** unit conversion). An unresolved Forever `$t` does not
  use the non-Forever constant `1`.
- [x] Show Battle Shout (5242), Thorns (467) and Mark of the Wild
  amounts/durations from evidenced rows: 5242 base 21 with the
  separate **VERIFIED** per-level 0.3 field kept (42 at player level 70
  in the simulator; native scaling **INFERRED**), DurationIndex 25 →
  3 min; 467 base 3, DurationIndex 6 → 10 min; 9885 armor 385 / attributes 16 /
  resistances 27 (idx 0–2), DurationIndex 42 → 1 hour (all durations
  **INFERRED** via 70783). No Forever radius table is in evidence
  (**VERIFIED** in Retail 70391 only: index 9 is 20 yards). The
  simulator omits the entire unmodeled `within $a1 yards` clause
  instead of printing `within yards`; this is not native evidence.
  Literal `within N yards` text stays unchanged. The modeled sweep
  covers 1126/5232/5234/6756/8907/9884/9885/21849/21850,
  11549–11551/25289, 782, 976/10957/10958, 1038/25895, 20217/25898,
  19977–19979/25890, and 24705. The shared amount rule shows the
  magnitude of `-30` threat bases.
- [x] Show buff-aura hover text from the selected-cache
  `AuraDescription_lang` on Forever. **VERIFIED as exported** in
  R88h276: 467 uses `$w1` in both texts; 1244 uses `$s1` in cast text
  and `$w1` in aura text; 1460, 19742, and 25894 use `$s1` in both;
  5242 uses `$s1`/`$a1` in cast text and `$w1` in aura text.
  The simulator binds `$s` and `$w` to the same effect index; this is
  **INFERRED** for native expansion. Do not append cast duration to
  aura text that has no duration clause.
- [x] Show the names and item levels **VERIFIED as exported** in the
  ItemSparse subset: Tough Jerky (117, item level 5), Dwarven Mild
  (422, 25), Lesser Healing Potion (858, 13), and Healing Potion
  (929, 22). The simulator emits Use lines through the committed item
  mappings to 433/435/440/441, whose bases 17/115/160/320 are
  **VERIFIED** in the 70707 SpellEffect export. The simulator shows
  160 and 320 health for the potions.
- [x] Use `floor(duration/5s) × base` for modeled food totals, as for
  [Food 434](forever-visible-ui-60.md): 51 over 18 sec and 460 over
  24 sec, with **INFERRED** durations. **VERIFIED as exported:**
  433/435 have `EffectAuraPeriod=0`, `$o1` in the cast templates,
  and `$/5;s1` in the aura templates. R88h279 found no readable native
  `$o1` arithmetic for zero period. The five-second divisor is a
  simulator rule, not proof of a native tick period or rounding rule.

### Audit 63: Forever item catalog and Use lines

- [x] Show the catalog names, item levels, and icons for Goretusk
  Liver Pie (724, level 15, icon 133952) and Holy Spring Water (737,
  level 1, icon 134712).

**VERIFIED:** `forever-fix-66/item-join.json` gives the same `Item.csv`
SHA-256 as the hash-matched Forever 70707 export in
`forever-fix-63/REPORT.md`; the icon IDs come from those Item rows.
The names and item levels are **VERIFIED as exported** only in the
`ItemSparse.csv` subset, whose hash also agrees between the two records.

- [x] For Holy Spring Water (737), `C_Spell.GetSpellDescription(3591)`
  returns `Blessing from the Holy Spring of Stranglethorn Vale.` The
  item tooltip shows that same text once, prefixed with `Use: `.
- [x] For Goretusk Liver Pie (724), `C_Spell.GetSpellDescription(1248384)`
  returns `Restores 232 health over 21 sec. Must remain seated while eating. If you spend at least 10 sec eating, you will become well fed and gain 3 Strength for 15 min.`
  The item tooltip shows that same text once, prefixed with `Use: `.
  This is the unconditional portion only.

**VERIFIED:** `forever-fix-67/before.json` records empty spell
descriptions and no `Use:` line for 724 and 737; the same run shows
both descriptions and `Use:` lines for controls 414 and 159.

**VERIFIED as exported:** `forever-fix-66/use-spells.json` contains
the literal 3591 text and the 1248384 template. For the food clause,
use spell 434's modeled 232 health over 21 sec, as observed on control
414. Resolve `$s2` from 1248384's own effect 2 (row 1251279, base 3),
not from triggered spell 1248422's effect (row 1251341, base 1).
The `15 min` duration is **INFERRED** from 1248422's DurationIndex 347
and the Retail 70783 value of 900,000 ms.

**UNKNOWN (R88h290):** the native result of player condition 142418
for spell 1243969. Omit its optional experience clause from the
simulator text; the omission does not establish that the native
condition is false.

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

- **VERIFIED** in the FF64 final receipts for `abb5639c27`: all five
  tests in `tests/forever_fix_64.rs` passed. They exercise selected
  spell descriptions, spell and item tooltips, and buff hovers. They
  do not check every row in the sweep: for example, Wisdom 25290 has
  export comparison evidence but no direct tooltip assertion here.
- `spell_description_resolver::tests::forever_audit61_values_render`
  checks amount, tick text, and radius-clause omission.
  `forever_literal_yardage_preserved_radius_token_omits` checks literal
  yardage and unresolved radius separately. Both passed in the same
  Forever receipt.

- VERIFIED on `9e22d57b73`: the two catalog cases then in
  `tests/forever_items_66.rs` passed. The item queries returned the
  catalog metadata and distinct spell names. The original tooltip
  displayed the item name and level for both IDs.
- `tests/forever_items_66.rs::forever_items_66_use_lines_match_spell_description_exactly_once`
  asserts both exact spell descriptions and exactly one matching
  `Use:` line per item in `GameTooltip`. VERIFIED on `458b39dbae`:
  all three Forever item cases passed.

## Known gaps

- [ ] **UNKNOWN:** Forever-native duration table values and exact
  display formatting, radius yardage, native food tick period and
  rounding, and exact native item Use-line emission.

## Out of scope

Retail 70391 rows (467 formula/DurationIndex 18) must not be
imported into Forever; the ItemSparse/Spell exports are subsets.
Audit 63 excludes 823 (**VERIFIED as exported:** named `Deprecated
Horse Summoning (Mount)`) and 833 (**VERIFIED:** no row in the joined
ItemSparse subset; this does not establish absence from the client).
An `ItemEffect` row alone does not establish catalog eligibility.
