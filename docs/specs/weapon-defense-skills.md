# Weapon and defense skills

The skill lines of the player and the unit queries that read them.

## Unit queries

Wrath, Mists, Era and Anniversary. VERIFIED for Mists (clean-room answer 215); INFERRED for Wrath, Era and Anniversary, whose vendor frames read the first values only.

- [ ] `UnitAttackBothHands(unit)` returns six numbers: base and modifier of the main hand, the off hand and the ranged weapon. That the third pair is the ranged weapon is INFERRED, also for Mists.
- [ ] `UnitDefense(unit)` returns base and modifier.
- [ ] If base + modifier is less than 0, the modifier is -base.
- [ ] Only the player, and the pet of the player, have values. All other units, and units that do not exist, have zeros. INFERRED: the pet is the only owned unit that the simulator has.
- [ ] The unit decides, not the token: a `target` or a `focus` that is the player or the pet has the same values. The simulator's pet has a GUID only when the host supplies one; without it, only the `pet` token names the pet.
- [ ] The pet has the base 5 x pet level and the modifier 0 for each pair.
- [ ] An argument that is missing or is not a string or a number raises `Usage: UnitAttackBothHands("unit")` or `Usage: UnitDefense("unit")`.
- [ ] The player reads the skill line of the item: base = rank + temporary points, or 0 at rank 0; modifier = the modifier of the line. Without the line, 0, 0.
- [ ] An empty hand and a fist weapon read the line Unarmed. The lookup is VERIFIED; the line name is INFERRED.
- [ ] A shield, a held item and an unknown item give 0, 0. An empty ranged slot gives 0, 0 (INFERRED).
- [ ] Defense reads the line Defense. The defense rating term is 0, because the simulator has no defense rating.
- [ ] Mists has no skill lines (INFERRED), so the player has zeros.

Retail, PTR and Forever do not have `UnitAttackBothHands` (absence INFERRED). They do not have `UnitDefense` either: the name is not in the image (VERIFIED, clean-room answer 274).

### `UnitDefenseSkill(unit)`, PTR and Forever

VERIFIED (answer 274): PTR 12.1.7 and Forever have the name, Retail 12.1.5 does not.

- [ ] It returns base and modifier.
- [ ] Player on Forever: base = rank + temporary points of skill line 95, or 0 at rank 0 or without the line. Modifier = the modifier of the line + the supplied modifier, which stands for the rating bonus.
- [ ] Player on PTR: 0, 0, because the simulator has no Defense line and no defense rating there (INFERRED).
- [ ] Other units: 5 x level, 0. A unit that does not resolve: 0, 0.
- [ ] An argument that is missing or is not a string or a number raises `Usage: local base, modifier = UnitDefenseSkill(unit)`.
- [ ] A shipped Forever session has the Defense line at 5 x level (scenario data).

A disarmed hand is not modelled.

## Shipped skill list

SIMULATOR SCENARIO DATA. The ranks and the choice of lines are not native claims.

- [ ] A shipped Era or Anniversary session gives the player the group "Professions" ([rules](classic-professions.md)), the header "Weapon Skills" and the lines Defense, Unarmed and the line of each weapon in the main hand, off hand and ranged slots. The default character has Defense, Two-Handed Maces and Unarmed.
- [ ] Each line has the rank and the maximum 5 x level and the modifier 0.
- [ ] The Skills tab shows these lines without a Lua error.
- [ ] The names and descriptions come from `data/blizzard/db2/era-1.15.9.70003/SkillLine.csv`. VERIFIED: table rows of build 1.15.9.70003, see `skill-line-provenance.json`. Anniversary reads the Era table.

Forever:

- [ ] A shipped Forever session gives the player the header "Professions" with the professions, and the header "Weapon Skills" with the lines that the class has from the start and the line of each equipped weapon. VERIFIED: the names, descriptions and classes are rows of `SkillLine` and `SkillRaceClassInfo` (`Availability` 1), build 1.60.1.71619. INFERRED: the order by name.
- [ ] A Paladin has Defense, Maces, Two-Handed Maces and Unarmed.
- [ ] Each line has the rank and the maximum 5 x level. The lines follow a change of the class or the level.
- [ ] `A_Admin.SetSkillLines` replaces the lines, and they do not follow the class from then on.
- [ ] Generator: `python3 tools/gen_skill_lines.py CACHE`.

## Values in spell texts, Forever

The members of the book flyouts "Spell Resistances" and "Weapon Skills" read these values. VERIFIED (clean-room answer 727) for build 70707, if the line does not say INFERRED.

- [ ] `$RA`, `$RF`, `$RN` and `$RS` are the Arcane, Fire, Nature and Shadow resistance with the bonus, not less than 0. `$RFR` is the Fire resistance too: the client has this fault, so the text of the Frost spell shows the Fire value.
- [ ] `$sk<ID>` is the rank of the skill line, and `$skm<ID>` is its signed modifier. Outside `${...}`, a modifier that is not 0 follows the rank: `245 (+5)`, green, or red below 0. INFERRED: the exact colors. Gap: the client also adds a rank addend that the simulator does not have.
- [ ] Without the line the token fails: the text keeps it, and a `${...}` with it has no value. In the simulator `C_Spell.GetSpellDescription` then gives nil, as for each text with a token that fails. So a Paladin of the shipped session has no text for 14 of the 17 weapon skill spells.
- [ ] INFERRED: `$sgp<ID>:<offset>` is 100 minus the glancing blow penalty in percent, as a whole number, against a target with 5 x level + offset defense. Build 70707 does not have this token, although the texts of that build use it. What the client shows there is UNKNOWN.

Wrath has its own list in the same session state ([Wrath character pane](wrath-character-stats.md)). Mists has no skill list.

## Known limits

- [ ] On Era and Anniversary the ranks do not follow a later level change, as on Wrath.
- [ ] A later change of equipment adds no line.
- [ ] An environment that does not call `populate_shipped_scenario` has no lines.
- [ ] UNKNOWN: the lines and ranks of a native character. They are server data.

## Tests asserting this spec

- `tests/unit_attack_both_hands.rs`
- `crates/sim-base/src/lua_api/state/forever_skills.rs`
- `crates/sim-combat/src/spell_description_resolver/player_value_tests.rs`
