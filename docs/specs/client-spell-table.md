# Client spell table

Each client reads the name, the subtext, the icon, the school, the first target and the number of effects of its spells from the `SpellName`, `Spell`, `SpellMisc`, `SpellEffect` and `SpellTargetRestrictions` rows of its own build. Era and Anniversary are the same product and build (1.15.9), so they read one table.

## Data

- `tools/gen_spell_table.py` writes `crates/sim-data-profile/data/spells_<client>.bin` from wago.tools exports. The script has the format; provenance is beside the tables. The program contains only the table of the active client.
- Builds: Retail 12.1.5.70783, PTR 12.1.7.70493, Forever 1.60.1.70707, Mists 5.5.4.70268, Wrath 3.4.3.53788, Era 1.15.9.70003.
- The table replaced a Retail name file of the same build, 12.1.5.70783 (`git show 751ed21a79^:crates/sim-data/data/spell_names_retail.provenance.json`). That file came from the local game files and had 416,213 rows; the wago.tools export has 416,286. INFERRED: the 73 more rows are encrypted ones for which wago.tools has the key.
- Other Retail data files use other builds: 12.1.5.70688, 12.1.5.70391 (for example `crates/sim-data/data/traits.rs`), 12.1.5.70575 (`item_effects_retail.rs`), 12.1.5.70448 and 12.1.5.70961. The provenance of each file names its build. A spell of one file can thus be absent from another.
- `spell_lookup::{get_spell_name, get_spell_icon, spell_exists}` are the lookups. [Item spells](item-spell-query.md), [mount links](retail-mount-journal-link.md) and [encounter events](encounter-event-records.md) also use them. On Forever a spell that the host supplies is before the table.
- `spells::get_spell` gives the record of a spell: the row of the table, with an empty text or 0 where the client has no value. No client gets the value of another client.
- `spell_lookup::has_flag` gives an attribute of the table on every client: passive, trade spell, ranged auto attack, can have a dead target. Four more bits come from the target mask: the corpse of an ally, the corpse of an enemy, a dead unit, a friendly unit. The mask is `SpellTargetRestrictions.Targets` with the targets of the effects, and only the [range check](action-range-check.md) reads it. A spell that the Forever host supplies has the same flags: VERIFIED for all 74 spells of the cache (build 1.60.1.70685, the only one that is accepted), whose whole records also agree with the table.

## Behavior

A spell exists if the table has a row for it. Clean-room answers 294 to 297 give the rules:

- **No row.** `C_Spell.GetSpellInfo`, `GetSpellName`, `GetSpellTexture`, `GetSpellLink`, `GetSpellSubtext` and `GetSpellDescription` give no value. VERIFIED on Retail for Info, Name and Link; INFERRED for the rest. `DoesSpellExist` is false. The global `GetSpellInfo` gives no value and the global `GetSpellLink` gives an empty text: VERIFIED on Mists, INFERRED on Era, Anniversary and Wrath.
- **No icon** (icon 0 or no `SpellMisc` row). There is no default icon. The table of `C_Spell.GetSpellInfo` has no `iconID` and no `originalIconID`; `C_Spell.GetSpellTexture` gives nil. The third value of the Mists global `GetSpellInfo` is nil, and its global `GetSpellTexture` gives nil two times. VERIFIED on Retail and Mists, INFERRED on the other clients. Icon 136243 in the data is a real icon.
- **Empty name** (nine Retail spells, for example 230508). `GetSpellInfo` has the name `""`, `GetSpellName` gives no value, the link has the text `[]` and the spell exists. VERIFIED on Retail.
- **Names.** A name finds only a spell that the player or the pet knows, on every client, also in `DoesSpellExist` and in a cast. No lookup by name reads this table. The code is VERIFIED on Retail and Forever; the content of the name list on Forever is INFERRED (clean-room answer 298). INFERRED on Era; UNKNOWN on Anniversary and Wrath, which use the same rule. Ranks: [spell cast times](spell-cast-times.md).
- **State queries.** Usability, cooldown, charges, cast count and the tooltip ask only whether the spell exists, not whether the player knows it. VERIFIED on Retail and Mists for the first two (clean room answer 299); INFERRED for the rest. See [spell cooldowns](spell-recovery.md).
- **Encrypted rows.** The export does not have them; the client without the key does not either.
- **Load state.** All data is in memory from the start. `IsSpellDataCached` is true for each spell that exists. `RequestLoadSpellData` sends `SPELL_DATA_LOAD_RESULT` inside the call, with `false` for a missing spell. No `SPELL_TEXT_UPDATE` follows. This is the state that we choose. A real client can give false or an empty text first and send the event later, and an addon must be ready for both.

## Tests asserting this spec

- `tests/c_spell_probes.rs`, `tests/spell_api.rs`, `tests/trait_spell_catalog.rs`, `tests/secret_spell_presentation.rs`, `tests/quest_async.rs`
- Names: `tests/ranked_spell_names.rs`, `tests/combat_verbs.rs`, `tests/classic_spellbook_sources.rs`
- Casts: `tests/combat_verbs.rs`, `tests/admin_spell_effects_api.rs`, `tests/spell_recovery.rs`; icons: `tests/zone_ability_icon.rs`
- `tests/client_spell_records.rs`: subtext, school, target and passive attribute; `tests/wrath_spellbook_contract.rs`: ranks
- `crates/sim-data-profile/src/spell_table.rs`, `tools/test_gen_spell_table.py`

## Known gaps (current cycle)

- [ ] `IsSpellDataCached` is true and the description is empty for a spell without a text in our data. The empty text is a gap of the data, not a load state.
- [ ] `SpellXSpellVisual` icons are not read. VERIFIED (data): they would change the icon of 77 spells on Retail and on PTR, most with a condition on the caster, and of 2 on Era and Forever (436516, 425187).
- [ ] `C_Spell.IsSpellHarmful` and `IsSpellHelpful` use one rule: first target 1 (the caster) is helpful, each other spell is harmful. This is a known fault: a heal on an ally gives harmful. The globals `IsHarmfulSpell` and `IsHelpfulSpell` are false without a supplied class. The rule reads only the first effect, and so does `spell_target_type`, which asks for an enemy only for the targets 6, 24 and 104. Thus these spells cast without a target: Arcane Missiles 5143 (target 1 on Era, Anniversary and Forever), Hunter's Mark 1130 (target 25 there), Kill Command 34026 (target 1 on Wrath) and Empower Rune Weapon 47568 (target 1 on Wrath and Mists). Before the client table, 5143 on Era and Anniversary and 34026 and 47568 on Wrath had the Retail target 6 and needed an enemy; the others are not new. Clean room question 324 asks for the native rule; it is not changed before the answer, and must be repaired before this work goes to master.
- [ ] Special icons of Attack, ranged and pet family spells (answer 295) are not modeled here.
