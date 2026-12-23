# Spell cast times

One lookup (`src/spell_cast_times.rs`) gives the cast time of a spell to the
cast producer, `GetSpellInfo`, `C_Spell.GetSpellInfo` and the spell tooltip.

## What it must do

- [x] Wrath, Mists, Era and Anniversary: the cast time of a spell comes from the
  client tables. A spell without a cast time is instant.
- [x] A cast with a time sends `UNIT_SPELLCAST_START`, fills `UnitCastingInfo` for
  that time and shows the original cast bar. At the end it sends
  `UNIT_SPELLCAST_STOP` and `UNIT_SPELLCAST_SUCCEEDED`.
- [x] `GetSpellInfo` and `C_Spell.GetSpellInfo` give the time in milliseconds.
- [x] Classic spell tooltips show the time. An instant spell gets no row: the rule that
  selects `SPELL_CAST_TIME_INSTANT` or `SPELL_CAST_TIME_INSTANT_NO_MANA` is UNKNOWN.
- [x] `CastSpellByName` with a name and no rank casts the highest known rank
  (INFERRED); `Name(Rank 2)` casts that rank. Mists has no ranks.
- [x] A name that no catalogue has starts a cast of 1.5 seconds (simulator default).

## Sources

- VERIFIED, `SpellMisc.CastingTimeIndex` and `SpellCastTimes.Base` of the client
  build named in each file of `data/cast_times/`
  (`tools/gen_classic_cast_times.py`, difficulty 0).
- The Wrath values are from build 3.4.3.53788. The tool source has no table of
  3.3.5a (12340); a difference between the two builds is UNVERIFIED.
- Haste, talents and forms do not change the time. The native rule for
  `GetSpellInfo` is UNKNOWN.

## Known gaps

- [ ] Channels: the Classic clients have no channel producer, so a channeled spell
  (Drain Life, Arcane Missiles) stays instant.
- [ ] Spells with a time that changes with the level (`PerLevel`), and spells with
  a negative base (hunter shots), have no row and stay instant. No class spell
  has a `PerLevel` time.
- [ ] Retail, PTR and Forever know three spells (19750, 82326, 7328).

## Tests asserting this spec

- `tests/classic_cast_times.rs`, `tests/c_spell_probes.rs`
