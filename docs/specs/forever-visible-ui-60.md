# Forever spell/item tooltip token leaks (audit 60)

Selected Blizzard consumers read these producers on Forever (Camelot
70707): `GameTooltip:SetSpellByID`/`GetSpellByID`, item tooltips,
and unit-buff tooltips. See the lane REPORT for exact source
provenance (tar members and SHA-256 hashes) and the consumer-selection
evidence in the audit-60 REPORT.

## What it must do

- [ ] **VERIFIED (70707 rows, hash-matched SpellEffect/SpellMisc):**
  Frostbolt (116), Shadow Word: Pain (589), and Power Word:
  Fortitude (1243) resolve their modeled effect amounts and
  durations; no raw `$`-token suffix (`s1`/`o2`/`228597s1`) reaches
  Lua and no duration renders as `for 0`. Rendered scaling and
  duration seconds are **INFERRED** (Fireball formula; Retail 70783
  duration-table join). Frostbolt's native template is min-to-max
  via `$<frostdamage>`; the simulator's single value is wording,
  not a native claim, and primary damage is never omitted.
- [ ] **VERIFIED-as-exported (70707 Spell subset):** Drink (430)
  evaluates its evidenced template `${($s1/5)*$d}` through the
  shared expression resolver against the modeled amount (42) and
  duration (INFERRED 18 s), formatting 151.2 as `151`. Both
  `C_Spell.GetSpellDescription(430)` and the Spring Water (159)
  Use line agree. No guessed tick count, no hardcoded total.
- [ ] **VERIFIED ($o1 semantics, exported template + rows):** Food
  (434) keeps its distinct periodic-total rendering (`$o1` over
  `$d` ⇒ 232 over INFERRED 21 s); the Drink expression path must
  not be generalized to it.
- [ ] **VERIFIED-as-exported (70707 ItemSparse subset; Item
  hash-matched):** Minor Healthstone (5512, ilvl 10) and Dalaran
  Sharp (414, ilvl 15) render catalog name and level lines instead
  of `Unknown`/blank. Item 118 (Minor Healing Potion) is distinct
  from spell 118 (Polymorph in the exported subset); spell 439
  renders `Restores 80 health.` (VERIFIED base) so its Use line
  appears.
- [ ] **INFERRED (unchanged clean omission):** On Forever only,
  unresolvable tokens, radii, durations, and expressions drop
  whole. Retail resolver behavior is unchanged.

## Tests asserting this spec

- `tests/forever_fix_63.rs`: two distinct spells per case through
  the original tooltip consumers, with Fireball/Hearthstone/
  Arcane Intellect controls; Spring Water agrees with Drink, and
  Food's `$o1` total is asserted separately.
- `spell_description_resolver::tests::forever_*` (lib): omission
  shapes and modeled-value rendering.

## Known gaps

- **INFERRED:** every duration second joins the Retail 70783
  table (index 28 = 5000 ms; R88h273 Q1 corrected from 8000).
- **UNKNOWN:** Frostbolt min-to-max pair and rounding; Drink/Eat
  native tick periods (Food keeps periodic-total semantics);
  Spell/ItemSparse completeness against the full 70707 tables.
