# Tooltip lines of the item effects

The tooltip of an item shows one line for each effect of the item, on all clients. It replaces the single `Use:` line of UI-fix-84.

VERIFIED means the static evidence of clean room answers 309, 310, 312, 313 and 316 for Retail 12.1.5 and Mists 5.5.4. INFERRED: PTR and Forever do as Retail, and Wrath, Era and Anniversary as Mists. The Wrath client was not checked.

## What it must do

- [ ] One line for each effect, in slot order, with no sort by trigger. VERIFIED on Retail; the order is INFERRED on Mists. Sockets come before the effects, and stats before the sockets.
- [ ] Text: label, space, description of the spell. The label is `ITEM_SPELL_TRIGGER_ONUSE` for trigger 0, `ITEM_SPELL_TRIGGER_ONEQUIP` for 1, `ITEM_SPELL_TRIGGER_ONPROC` for 2, and nothing for other triggers. VERIFIED.
- [ ] No description, no line: no label alone, no spell name and no placeholder. VERIFIED. A description that the simulator does not know has no line, and no Retail text on another client.
- [ ] Trigger 6 (an item that teaches a spell): `ITEM_SPELL_TRIGGER_ONUSE` and the description of the item, once. A glyph has `ITEM_GLYPH_ONUSE`. VERIFIED.
- [ ] Colour: `FRIENDLY_STATUS_COLOR`, wrapped. A recipe for an item is `HIGHLIGHT_FONT_COLOR`. A requirement that the player does not meet changes nothing here. VERIFIED.
- [ ] The total cooldown is at the end of the line of a trigger 0 effect: `ITEM_COOLDOWN_TOTAL`, only above 0. The own time of the item if it is 0 or more; else 0 if the category time of the item is 0 or more; else the larger of the own and the category time of the spell. So a potion with only a category time has no text. The recharge of charges never counts (Hearthstone on Retail). The cooldown that a use starts has [another rule](item-use.md). A spell with attribute 6 bit 0 does not show it on Retail. VERIFIED.
- [ ] The line of the charges follows the line of its effect, white. VERIFIED. It also comes if the description is absent (INFERRED).
- [ ] The remaining cooldown of an owned item has its own white line, `ITEM_COOLDOWN_TIME`, after all effects. Both cooldown texts can show together. The time is that of the cooldown that ends last: of the item, its category, or its charges when all are used up. VERIFIED. A global cooldown that the use spell waits for counts too (INFERRED). A plain item link has none (INFERRED).
- [ ] Mount equipment without a total cooldown shows its description without a label on Retail. VERIFIED.
- [ ] An effect of another specialization does not show. VERIFIED.
- [ ] Line types on Retail, PTR and Forever: 44, 45 and 46 for the triggers 0, 1 and 2, 38 for trigger 6, with `spellID` on the line; all others 0. VERIFIED on Retail. The original clients have 0.
- [ ] The route of a toy that is not in the collection shows the item tooltip, without a second description. A collected toy keeps its own lines.
- [ ] `$z` in a description is the home of the player, the value of `GetBindLocation` (INFERRED).

### Time in the cooldown texts

- [ ] The two largest units that are not 0, from `DAYS_ABBR`, `HOURS_ABBR`, `MINUTES_ABBR` and `SECONDS_ABBR`, joined by `TIME_UNIT_DELIMITER`. The rest is cut off. Below one second the text is 0 seconds. VERIFIED. All these strings are in the tables of all seven clients.
- [ ] One larger unit with a part of a second left: Retail adds 0 seconds (60.4 s is `1 Min 0 Sec`), Mists does not. VERIFIED.
- [ ] The tooltip of a collected toy has the same text for its remaining cooldown. VERIFIED.

### Place on the clients

VERIFIED: Retail shows the effects before durability and requirements, Mists after them. In both, the remaining cooldown is after the requirements. The simulator has no line of durability, requirement or flavour yet, so this difference has no effect now. A lane that adds these lines must keep it.

## Amounts

VERIFIED on Retail, Mists and Forever by clean room answers 317, 319, 320 and 323; INFERRED on the other clients. The rules hold for all spell texts, also outside items.

- [ ] An amount is a whole number: its fraction is cut, but less than 0.001 below a whole number gives that number. So 69.9995 is `70` and 69.99 is `69`.
- [ ] From 1000 an amount has groups of three digits. The separator is the client string `LARGE_NUMBER_SEPERATOR`.
- [ ] From 1,000,000 the text is short: `1.2 million`. One decimal, cut, only after a whole part of one or two digits; `1 million` for 1,050,000.
- [ ] The CVar `breakUpLargeNumbers` off gives plain digits. Its default comes from [the captured CVar tables](native-cvar-profile-defaults.md):
  - VERIFIED: "0" on Era and Anniversary (field `default` of `data/products/wow_classic_era/cvars.yaml` and `data/products/wow_anniversary/cvars.yaml` in wowless `3f355e4`).
  - VERIFIED by answer 317: "1" on Retail, Mists and Forever; their tables agree. The PTR table also has "1".
  - Wrath has no such CVar: plain digits, and no short text (INFERRED: no Wrath file of the client uses it, and `BreakUpLargeNumbers` came in 6.0.2).
- [ ] Only `$s`, `$m`, `$o`, `$c`, `$p`, their capitals and `${...}` are amounts. Charges, radii, values of the player and numbers typed in the text stay as they are.
- [ ] Outside `${...}` an amount has no sign. In `${...}` the values have their sign and their fraction, and `$s` is the average, also where the text shows a range. All steps are in 32 bits.
- [ ] `${...}` below 1000 is a rounded whole number, and `${...}.N` has N decimals; from 1000 the fraction is cut. The choice comes before the rounding, so 999.7 is `1000`. A negative result has its sign and no groups: `-1500`. A `$<variable>` has the same form, with the decimals of its definition (VERIFIED, answer 442, e3).
- [ ] The limits of an amount are amount - half and amount + half, with half = variance * amount / 2. Each limit is rounded, an exact .5 to the even number. Effect type 915, aura type 2342 and an amount with a coefficient are not rounded. `$o` uses the same rounded limits (VERIFIED by answer 323, which corrects 319: 25 ticks of 2.8 are 75, spell 371546).
- [ ] `$s` and `$o` with a spread (VERIFIED, answer 360, c and d2): Retail shows the average, cut; Mists both limits in `INT_SPELL_POINTS_SPREAD_TEMPLATE`. On Forever and PTR the CVar `tooltipPointsShowMinAndMax` selects it: on, the default of Forever, gives both limits; off, the default of PTR, the average. The other clients show both limits (INFERRED).
- [ ] `$o` is duration / period * amount, without whole ticks. A row without a period has 5200 ms on Retail, PTR and Forever, and 5000 ms elsewhere. `$t` has the same period.
- [ ] A factor, `$/10;s1`, multiplies both limits after the ticks of `$o`. Equal limits are one number. A limit is then cut, but `$s` first moves a maximum that is not whole up to the next whole number. So 450 and 750 with `/10` are `45 to 75` (VERIFIED on Mists; INFERRED on the other clients). In `${...}` the number is the average after the factor, not cut. `$S` with a limit that is not whole is the average with one decimal.
- [ ] `$w` is a whole number without its sign and `$signw` a whole number with its sign, .5 away from zero; both are the same in `${...}`. `$s` in the text of an aura is calculated and cut: 6192 with 35.7 is 36 for `$w1` and 35 for `$s1` (VERIFIED on Forever and Retail, answer 362, c). `$W` has its sign and one decimal, and is not rounded in `${...}`. INFERRED: a whole `$W` also has its decimal, `-20.0`.
- [ ] `$t` is in seconds, with one decimal if the time is not whole in its largest unit: `5.2`, `120`, but `90.0` for 90 seconds.

The generated texts mark an amount of 1000 or more as `${14000}` and a spread as `${280:360}`; `src/spell_description_resolver/amount_text.rs` writes both.

### Amounts that depend on a level

VERIFIED on Retail and Forever by clean room answer 322 and on Mists by answer 323 A; INFERRED on PTR. Wrath, Era and Anniversary have no such rows: their texts show the amount of the spell row.

- [ ] One function, `amount(key, letter, levels, power) -> minimum, maximum` in `src/spell_amounts.rs`, calculates all of them, in 32 bits and in the order of the client. Spell texts, recipe texts, trait texts and item lines use it through `spell_description`.
- [ ] The level is the level of the player. On Retail, PTR and Forever an item level from 1 to 123 replaces it; a higher item level does not.
- [ ] The limits of the content tuning apply after that. A maximum of 0 is a real limit: spell 390580 is `60 Fire damage` at each level.
- [ ] An amount with a coefficient and attribute bit 0x4 uses the budget of the item level, with the rating or stamina multiplier of the item type. An empty multiplier table gives no multiplier.
- [ ] Mists: below the last cast-time level the amount, and the cost of the spell, has the factor `cast_time_factor(spell_id, level)`. Spell 133: 0.66667 at level 1, 0.82444 at 10, 1 from 20.
- [ ] Forever: an effect with the attribute that stops the scaling keeps the amount of its row.
- INFERRED: Mists does not replace the level with an item level; without an item the level of the player is the item level; the item type comes from the inventory type.
- INFERRED: where a table has more than one row for a spell or a curve, the first row by ID is used.

The mark is `$#12s`: row 12 of `<client>-amounts.tsv` with the letter of the variable; it can be in `${...}`. No text has such an amount with a factor, so there is no mark for one: the generator leaves such a text out. A text that keeps its variables (the shared extract, the texts of the starter spells, talents and auras) uses the rows with the key `<spell>.<effect>`. The tables are in the program and a binary search finds a row; nothing is read at the start.

### The part of the spell power and the attack power

Clean room answers 355, 360 and 361. VERIFIED on Retail, PTR, Forever and Mists, if no other label stands here. Wrath, Era and Anniversary do not have this part: INFERRED, because the client of Mists adds it only from the client expansion level 3 (answer 355, 1e). Their rows have the coefficients. Against it for Era: Forever has the part (VERIFIED). `$AP`, `$SP` and `$SPH` in a text have the value of the player there too.

- [ ] The effect has a part of `spell power * EffectBonusCoefficient + attack power * BonusCoefficientFromAP`. It comes after the limits are rounded and before the ticks of `$o`, equal for both limits.
- [ ] Only the effect and aura types of a list have the part (VERIFIED on Retail, PTR and Mists, answers 355 and 362; INFERRED on Forever). The list of Mists does not have the absorbs, auras 69 and 301.
- [ ] The spell power is the value of `GetSpellBonusDamage(school)`, for more than one school the best one, or of `GetSpellBonusHealing()`.
- [ ] The attack power is a value of `PlayerEffectiveAttackPower`: the melee value for the defense type 2, the ranged value for 3, the larger one for each other type. Without supplied values both are `UnitAttackPower("player")`.
- [ ] Retail and PTR: a spell for the off hand only (`offhand=1`, from the bits 0x400 and 0x1000000 of the fourth attribute word) uses the second value of `PlayerEffectiveAttackPower` as the melee value. It already contains the half, so there is no other factor; without supplied values it is half of `UnitAttackPower("player")`, rounded. No test for a weapon in the off hand.
- [ ] Forever: the part of a low rank gets smaller (VERIFIED, answer 360, e). A spell with bit 0x10 of the attribute word 16 and a last level (`SpellLevels.MaxLevel`, `rank=` in the row) has the whole part up to 12 levels above that level, a tenth from 30 levels above, and a straight line between them. Flash of Light 19750 (last level 25) with the spell power 100: 42.9 at level 25 and 37, 36.5 at 40, 4.3 at 60. PTR has the bit but no curve, so no change.
- [ ] Retail and PTR: `$m` and `$M` have a second variance after the part (`wider=`): `low * Variance / 2` below the low limit and above the high limit (VERIFIED, answer 355, 2c). `$s` and the average do not change. PTR: not with bit 0x2000 of the attribute word 15. Only for the effects that can have a part of the power, with or without a coefficient; not without the modifiers of the player (a link, the aura of another unit) if a limit is not 0 (VERIFIED, answer 362, a). So 85857 is "by 150, up to 225". Not on Mists (VERIFIED) and not on Forever, where the rows have the bit.
- [ ] A spell link has no part, except for the effects without a base amount and the spells with bit 0x4 of the attribute word 14. Mists has no exception.
- [ ] An aura tooltip has the part only for an aura of the player (VERIFIED on Forever, INFERRED on Retail and PTR); on Mists never.
- Gap: with the override "attack power from spell power" the client ignores the hand. The simulator has no such override.
- Gap: INFERRED: the variables of weapon damage use the main hand. The simulator does not resolve them.
- Gap: the spells of a pet have no part of the power of the player: 0 on all clients.

The tables of one client do not all have one build. Retail: 70448, the spell table 70783, the game tables 70575; the rows of `SpellScaling`, `CombatRatingsMultByILvl` and `StaminaMultByILvl` are equal in 70448, 70575, 70688 and 70783 (VERIFIED). `provenance.json` has the FileDataID, build, URL and SHA-256 of each game table.

## Descriptions

`tools/gen_item_effect_texts.py` writes them from the tables of each client to `data/item_effect_texts/`. `provenance.json` counts the spells with a description, and the ones without one by reason. `C_Spell.GetSpellDescription` has the same source; the shared Retail extract is its last source and is not used for item lines. A spell of that extract has the text of the client if its words, numbers, colors, marks, spaces or line breaks are others. It also has it if its amounts, periods, radii or durations are not the ones of the Retail text, because the Retail text names effects that the spell of the client does not have in that place. A spell without a text in the client has an empty row and shows nothing, for example Attack (6603) on Forever and Era. A spell of that extract also has the text of the client if its text has a variable that the resolver cannot read, for example `$<name>`, and the generator can. A `$<name>` without a definition, as in 974 of Forever, is a failure of the client. The client prints it as it is: VERIFIED on Retail, PTR, Forever and Mists (answers 366, 376 and 389), INFERRED on Wrath and Era. Such texts are 974, 1329 and 469059 of Era and 66109 of Wrath. 66109 names row 1 of `SpellDescriptionVariables`, which the table does not have. Wrath and Era get no text with the damage or the delay of the weapon itself (`$mwb`, `$mws`), because it would show a raw variable (a decision of this project).

Amounts (clean room answer 327; VERIFIED on Retail, PTR, Mists and Forever, INFERRED on Wrath, Era and Anniversary, if no other label stands here):

- [ ] The effect index of `$s`, `$S`, `$m`, `$M`, `$o` and `$O` has at most two digits, a leading 0 does not count, also in `${...}`. No index, the index 0 and an index above the effects of the spell are the first effect.
- [ ] An effect that the spell does not have (a gap in the list, or no effects) has the amount 0.
- [ ] An amount of 0 is printed: "0", and "0%" before a percent sign. One 0 stands for equal limits. "At least 1" is for amounts above 0 only.
- [ ] The item level factor is the column with a fraction (`SuperiorF_0`, `DamageReplaceStatF`, `DamageSecondaryF`) on Retail, PTR and Forever and the whole number (`Superior_0`) on Mists. INFERRED: the names of the last two float columns.
- [ ] Without a row for the item level Retail reads a default row, and without that the factor is 0. The simulator uses 0; which row is the default is UNKNOWN. The tables have no gap in their range.
- [ ] A row of `ConditionalContentTuning` replaces the content tuning only if its flag is in a list of flags of the player. The simulator has an empty list, so the tuning of `SpellMisc` stays. INFERRED: the server fills this list and the client does not calculate it for a tooltip, thus no static table says which flags a player has. On Retail 27 of 112 pairs of spell and effect have such rows. Forever has no rows, Mists has no such step.

Retail, PTR, Forever and Mists (`tools/spell_conditions.py`):

- [ ] One reader (`src/spell_description_resolver/conditions.rs`) chooses the branch when the text is shown, for the generated texts (`$#?s12&!a5[yes][no]`) and for the raw texts of the client.
- [ ] The pairs (VERIFIED on Retail, Mists and Forever, INFERRED on PTR, Era, Anniversary and Wrath; answer 373): the next `[` and the next `]` behind it, anywhere in the text. Only a `?` directly behind the `]` starts another condition; else the next pair is the last text, and all characters between the two pairs are dropped. Without all pairs only `$?` and the spaces behind it go away.
- [ ] The first true condition selects its text, else the last text. `&` and `|` are equal, and each has all the rest of its group on the right side. `!` is for the next condition or group. An unknown character changes nothing, an unknown condition is false (answer 365).
- [ ] `s<ID>`: the player knows the spell. `a<ID>`: an aura of the player, or a passive spell that the player knows (INFERRED: the server sends each passive spell as an aura). A known spell that is not passive does not count. On Retail, PTR and Mists also a passive spell of the active specialization (`SpecializationSpells`) and a hidden passive spell of the class (the class skill line in `SkillLineAbility`, learned automatically, without a level; INFERRED), at each level; `tools/gen_passive_auras.py` writes the rows. It is read when the text is shown, and no list for Lua and no `s<ID>` has it. Gap: the talents of Forever.
- [ ] `c<N>`: the active specialization has the place N in its class; it is not a class. `c0`: no specialization, or the one of a new player. All 10 rows of `ChrSpecialization` on Forever have the place 1, thus `c1` is true there; no text of Forever has a `c`.
- [ ] `l<N>`: the role of the loot specialization (0 tank, 1 healer, 2 damage). `q`: a completed quest, `v`: an earned achievement, `diff`: the difficulty, `fac`: Horde, `ml`: the maximum level. `$pl`, `$owb` and `$w<N>` can have a comparison; `$w<N>` has a value only in the text of an aura. A comparison of another value is false.
- [ ] Gap: `pc`, `e`, `j`, `p`, `ws` and `we` are false. `$owb` is more than 0 with each weapon in the off hand.
- [ ] A condition of a definition is read in that definition only (INFERRED). If a branch has a token that cannot be generated, all conditions of that text have the last branch.
- [ ] `$<name>` is replaced by its definition in `SpellDescriptionVariables`, with its conditions. A definition ends at its first `}` and the `.1` to `.9` directly behind it. What follows, as `%`, ` sec` or `--2H, DW`, and a `{` in front have no effect. `$<name>` alone has those decimals: `$chance=${$m1/100}.1%` gives `2.0`, and the text supplies the `%`. In another `${...}` it is the number that is not rounded. VERIFIED on Retail, PTR, Forever and Mists (answer 442, e and f4), ASSUMPTION on Wrath, Era and Anniversary.
- [ ] `$r` is the largest range (INFERRED from the rows). `$h`, `$n`, `$u` and `$i` are ProcChance, ProcCharges and CumulativeAura of `SpellAuraOptions` and MaxTargets of `SpellTargetRestrictions` (INFERRED), of the row for no special difficulty. A stored 0 stays 0. Without a row `$h` is 101 and the others are 0. `$h.1` has one decimal (VERIFIED, answer 394, 5). For a raw text `<client>-amounts.tsv` has each number that the text names, also the 101 and the 0 of a spell without a row: the fields `h`, `n`, `u` and `i` of effect 0. `$x` is EffectChainTargets of its effect, the field `x`. A token without its field is a gap.
- [ ] `$a` and `$A` are the second radius of the effect, or the first one if the second is 0; `$rad` is the first and `$RAD` the second. Without a radius it is 0. The text is cut to a whole number (VERIFIED, answer 366, c).
- [ ] `${...}` can have the functions `$abs`, `$floor`, `$ceil`, `$min`, `$max`, `$clamp`, `$gt` and `$lt` (1 or 0) and `$cond` (the second value if the first is not 0, else the third), in lower or upper case, and the operators `%` and `^` (VERIFIED on Mists, INFERRED on the others, answer 366, d). INFERRED: `^` binds stronger than `*`. No text needs the other functions of the client: `$gte`, `$lte`, `$eq`, `$basehp`, `$basemp`.
- [ ] Retail, PTR and Mists: a spell with bit 29 in attribute word 8 gets the coefficient of its effect × the value of `GetMastery` in `$m`, `$s` and `$o`, a number of percent (VERIFIED on Mists and Retail, INFERRED on PTR, answer 366, e). There is no test for the class (VERIFIED on Mists, answer 326, D). A link and the aura of another unit do not get it. The text is without a sign; it is rounded to 1/128 and then cut, but `${...}` keeps the fraction. Forever has no such spell with a coefficient. Mists 116858 with 10% mastery is × 1.3 from level 80.
- [ ] Mists: below `NerfMaxLevel` an amount has a second factor, from `NerfFactor` at level 1 to 1 at `NerfMaxLevel` (VERIFIED, answer 323, A3). The cost of the spell does not have it.
- [ ] A radius with an index above the effects of the spell is of the first effect (VERIFIED, answer 366, c).
- [ ] A token with a spell that the client does not have, as `$34650s1` in 34433 of Forever, is of the current spell (VERIFIED on Mists, Retail and Forever, answer 366, b). The generator reads this from the table `Spell`; for a raw text the row `34650.0` with the kind `missing` tells it.
- [ ] `$t` is of its own effect only. A period of 0 is the default period (VERIFIED, answer 366, c); an effect that the spell does not have also has the default (INFERRED).
- [ ] An effect with an area trigger (aura 395; effects 179, 183 and 349) has the size of the area trigger: the radius of its sphere or cylinder (VERIFIED on Mists that it has its own size, answer 366, c). INFERRED: the numbers of the shapes, and a radius of the effect itself comes first. Retail 204066 has 8 yards and Forever 12766 has 6.
- Raw texts: the row of an effect has the seconds as `t=` and the yards as `a=` or `A=`. Without a row the value is not known, and the token is a gap.
- [ ] `$d` is the smaller of `Duration` and `MaxDuration` of the `SpellDuration` row. Retail, PTR and Forever: a spell with a cost in combo points adds `DurationPerResource` for each point of its smallest and optional cost (at most 5), up to `MaxDuration`, also when the player has no points: Rip (1079) shows 24 sec. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 394); INFERRED on Wrath, Era and Anniversary, as on Mists. No spell with `$d` has a `DurationPerLevel` there, so the level is not read. Gap: talents and haste do not change it.
- [ ] A text that keeps its variables reads the duration from the row `<spell>.0` of `<client>-amounts.tsv` (`lasts`, or `endless`), on all clients. No row is a gap, never 0.
- [ ] `$d` of a passive spell, or of a spell with the duration -1, 0 or none, is the string `SPELL_DURATION_UNTIL_CANCELLED` of the client: "until canceled", on Mists, Wrath, Era and Anniversary "until cancelled". In `${...}` it is 0, and -0.001 for a passive spell or -1. `$o` of such a spell is 0; for the others it has the ticks of the same duration as `$d` (VERIFIED on Retail, PTR, Forever and Mists, answer 397): Rip and Rupture have 12. VERIFIED on Mists, Retail, PTR and Forever (answer 394, 6).
- [ ] The text of a duration has the largest unit that it reaches, days to seconds. If the fraction in this unit is below 0.01, it is a cut whole number (`INT_SPELL_DURATION_*`); else it has the decimals of `SPELL_DURATION_*`, a 5 goes up, zeros stay and the unit does not change: 75 s is "1.3 min", on Mists, Wrath, Era and Anniversary "1.25 min", and 3,599 s "60.0 min". VERIFIED on the four clients (answer 394, 1 and 2). `tests/data/spell_duration_texts.tsv` has the values; the generator and the resolver both read them.
- [ ] `|4hour:hrs;` stays in the text that Lua gets; the font string selects the form (VERIFIED on Mists, INFERRED on Retail, PTR and Forever, answer 394, 3).
- [ ] `$D` is `$d`. One digit from 1 to 9 behind it has no effect; `$d0` is the duration and "0". `$h`, `$u`, `$n` and `$i` have no index: a digit behind them is text (VERIFIED, answer 394, 5). In `${...}` the characters behind a name have no effect, up to a space, a comma or one of `( ) [ ] ^ * / % + - #`: `${$u1+1}`, `${$w1~}`, `${$m2$*2}` (VERIFIED on Retail, PTR, Forever and Mists, answer 397).
- [ ] `$f` is the chain amplitude of the effect with one decimal, `$F` the same as a whole number, 1 without the effect (VERIFIED, answer 366, a). LATER: the modifiers of the player.
- [ ] The line breaks (CR LF or LF), the repeated spaces and the spaces at the ends of the text stay: `C_Spell.GetSpellDescription` returns them, and the description is one row of the tooltip. VERIFIED (answer 378, c). A token that the simulator cannot read takes one of the two spaces around it with it. INFERRED: the text of an item that teaches a spell keeps its spaces too.
- [ ] A long description is cut at a number of bytes: `C_Spell.GetSpellDescription` gives the first 1,023, the description row of a spell tooltip the first 2,047. The cut can break a character or a colour code; Lua gets the exact bytes. VERIFIED on Forever, Retail, PTR and Mists (answer 382), INFERRED on Wrath, Era and Anniversary. The client cuts an included text at 2,047 bytes first; that does not change these two results.
- [ ] A frame text and a tooltip row show U+FFFD for the broken character, so `GetText` also gives it. UNKNOWN: what the client draws and gives there.
- [ ] Not cut, because the buffer size is UNKNOWN: `GetSpellDescriptionForItemLocation`, `C_SpellBook.GetSpellBookItemDescription`, item rows, toy tooltips, auras, traits, trainer services, professions and recipe ranks, and the tooltips of conduits, Azerite essences, artifact powers and the spell catalog.
- [ ] `$lone:many;` shows `one` only if the last written number is 1 (VERIFIED on Mists, Retail and Forever, answer 366, f). These write a number: `$m`, `$o`, `$s`, `$r`, `$x`, `$h`, `$n`, `$b`, `$u`, `$v`, `$i`, `$q`, also in upper case, and `${...}` and `$<name>`, rounded to a whole number. `$m`, `$s` and `$o` with a fraction write 2. A time, a radius, an amount of an aura, a value of the player and a token in `${...}` write nothing. The spell in front of `l`, as in `$104316lWild Imp:Wild Imps;`, does not count, and the spaces around the forms are removed.
- [ ] A text starts without a number, so `$l` shows `many` (a decision of this project; the client keeps the number of the text before, INFERRED). A branch that is not shown writes nothing: Retail 1215611 has "2 allies" or "1 ally".
- [ ] `$STR`, `$AGI`, `$STA`, `$INT` and `$SPI` are the attributes of the player, and the names in lower case are the base values, without the buffs of `UnitStat`. The simulator has no such buff, so both are the same number. `$MHP` and `$mhp` are the maximum health (the player as the unit: INFERRED on PTR, Forever and Mists). `$pl` and `$PL` are the level (INFERRED). Names are exact: `$Ap` does not exist. VERIFIED on Retail, PTR, Forever and Mists (answer 442, a and c), ASSUMPTION on Wrath, Era and Anniversary.
- [ ] `$SPI` and `$spi` on Forever are the spirit of `UnitStat`, 0 until the host supplies it. Gap: the other clients have no spirit of the player here, so the 8 ranks of Life Tap on Wrath have no text.
- [ ] `$gt`, `$lt`, `$gte` and `$lte` give 1 or 0. `$eq` gives 1 for a difference below 0.0001 (VERIFIED on Mists and PTR, INFERRED on the others, answer 366, d). Gap: `$basehp` and `$basemp`, which no text here uses.
- [ ] `$mw` and `$MW` are the limits of `UnitDamage` for the main hand, the minimum rounded down and the maximum rounded up, at least 1 (VERIFIED on Mists, INFERRED on Retail and Forever, answer 366, a). `$ow` is the same for the off hand, `$rw` for `UnitRangedDamage`.
- [ ] Without a weapon in the slot the damage of the item (`$mwb`, `$owb`, `$rwb`) is 0 and its delay is 2 seconds (`$mws`, `$ows`; VERIFIED on Mists, INFERRED on the others) or 0 (`$rws`, VERIFIED).
- [ ] Gap: the simulator has no damage and no delay of an item. With a weapon in the slot a text with these values stays as before: the text of the shared Retail extract, or no line on an item. Mists: 100780, 107428, 113656, 116847, 121253. Retail and PTR: 243988, 256819, 256825.
- [ ] `$@name`: the longest name of the client counts, in lower case only. An unknown name stays in the text with its `$` (VERIFIED on Mists, Retail and Forever, answer 376), and so does `$<name>` of a variable that the spell does not define; the generated texts have the mark `$#<name>` for it. The name of a definition is all the text between `$` and `=`, also a blank, and only the first 14 characters of both names count, in the same case (VERIFIED, answer 389): `$sop = ${5}` does not define `$<sop>`, and `$agonizingratio = ${5}` defines `$<agonizingratio>`. `src/spell_description_resolver/references.rs` has all names. Unless stated, a result is VERIFIED on Retail and Forever and INFERRED on PTR, Wrath, Era and Anniversary. A result is not read again for tokens.
- [ ] A `${...}` with an undefined variable shows its source text without the braces, at most 255 characters, and then all of it: `${$<x>}.2` gives `$<x>${$<x>}.2` (VERIFIED on Retail, EMULATED on PTR and Forever, answer 389). The generated texts have the mark `$#{...}` for it.
- [ ] Such a token is a failure of the text (VERIFIED, answer 383). Tooltips and Mists show the text with the raw token. On Retail, PTR and Forever `C_Spell.GetSpellDescription` and `GetSpellDescriptionForItemLocation` have no return value, and `C_SpellBook.GetSpellBookItemDescription` gives an empty text: 221595 (`$@speldesc212421`). A failure in the chosen branch of a condition counts; one in the text of another spell does not. `$?` without its brackets and a name with an empty text are no failure.
- [ ] Gap: a token that only the simulator cannot read is no failure for Lua, because an addon has a text in the client. `src/spell_description_resolver/unread_tokens.rs` tells the two apart, and its test has the number of these texts. It is not the number of all incomplete texts: a value with a fixed default for an unknown spell (`$h`, `$u`, `$n`) is not reported. On Retail, PTR, Forever and Mists no test looks for a raw `$` in the shown texts: `the_number_of_the_gaps_does_not_grow` counts only the texts with a token that the resolver reports, and `the_files_of_this_client_are_sorted_and_have_no_raw_part` forbids variables only in the texts of the items that teach a spell. On Wrath, Era and Anniversary `no_text_shows_a_raw_variable` reads each shown text.
- [ ] Each spell in the spellbook of a class, with all ranks and for all races, has the text of the client, also when the shared Retail extract does not have the spell. `tools/gen_item_effect_texts.py` takes the spells from the lists of the book itself: `data/spellbook/<client>.tsv`, on Retail and PTR `spellbook_data/retail.rs`, and the lines of the professions. `provenance.json` names each spell without a text and the reason. The host supplies the pet book, so its spells are not in the list.
- [ ] Gap: a spell without a text in the simulator gives an empty text. The client has no return value for a spell without a description (VERIFIED on Retail, answer 383), but the simulator does not know which spells have none.
- [ ] `$@spelldesc12` and `$@spellaura12` are the description and the aura text of spell 12, with the amounts of spell 12. A reference to the spell itself, a spell that the client does not have, and a text below 50 others are empty. `$@spelldesc` has no aura; `$@spellaura` has the aura of spell 12 on the player, of the same caster. `[2]` behind the ID is the rank of `$@rank` and `$@rankswitch`, else 1.
- [ ] No text that the simulator has can come back to itself (VERIFIED for the data of 2026-12-27, with all branches and all sources of a spell together): 562 texts have 645 references, a chain has at most 2 other texts, and one text reads at most 16. Retail 31,342 texts, PTR 31,557, Forever 13,009, Mists 14,748, Wrath 13,917, Era 13,432. So the limit of 50 alone is enough. The `Spell` tables of Retail and PTR have eight pairs that refer to each other, each with one way back; none is in our data.
- [ ] `$@spellname12` is the name in white, `|cffffffff...|r`; `$@spellicon12` is `|T<file>:24|t` of the spell that replaces 12, file 136243 without an icon. `$@auracaster` is the name of the caster of the shown aura.
- [ ] `$@switch<value>[a][b]`: the value is a text, read as a whole number of C. Brackets that touch belong to it, also with brackets in them. 0 and more than 16 leave the brackets in the text; a number above the last bracket gives nothing. Without `>` or `]` the rest of the text is lost.
- [ ] `$@lootspec` is the name of the loot specialization or of the active one, `$@classspec` of the active one, `$@class` of the class. `$@currency12` is the amount of the player without groups. `$@null` is empty.
- [ ] `$@versadmg` in `${...}` is a fraction, 0.035 for 3.5%; alone it is the percentage with two decimals. Retail removes the zeros at the end, `3.5`; the other clients show `3.50` (VERIFIED on Retail, PTR, Mists and Forever, answer 378, a; INFERRED on Era, Anniversary and Wrath).
- [ ] `$@spelltooltip12` adds no text. The tooltip of a spell adds the name and the rows of spell 12 behind the description. UNKNOWN: what the client leaves out there; the added tooltip adds no other one. The tooltip of an item does the same on Retail, PTR and Forever, not on Mists (VERIFIED, answer 378, b), and not on Era, Anniversary and Wrath (INFERRED): behind all lines of the effects, the charges and the running cooldown come one row with a space and then the tooltips in the order of the text, before the sell price. UNKNOWN: whether the tooltip of a toy without item data does it; it does not here.
- [ ] `$@expandkey[a][b]` is `b` (PTR and Forever only). LATER: `a` while the key is held or with the setting.
- [ ] Gap: values that the simulator does not have. `$@adataelem`, `$@cdataelem` and `$@traitentryrank` are 0, `$@languages` and `$@runecarveability` are empty, `$@versadmgred` has no value. Mists does not have the names `garrbuilding`, `runecarveability` and `languages`, so they stay. A text with `$@garrabdesc`, `$@garrbuilding` or `$@runecarveability` is not generated: Retail and PTR 225.
- The client cuts a value of `$@switch` and its text at 255 characters and a description at 2047 (VERIFIED, answer 376). No text of our data reaches one of them, so there is no cut.
- [ ] `$proccooldown` is `SpellAuraOptions.ProcCategoryRecovery` in seconds, of the spell in the token. The fraction is cut in the text (1500 ms: "1") and stays in `${...}` ("1.5" with `.1`). Without a row or with 0 it is 0, and no failure. VERIFIED on Retail, Forever and Mists, INFERRED on Era (answer 460). Gap: `$procrppm`, whose rate for the player is not known. Test: `the_proc_cooldown_is_cut_in_the_text_and_exact_in_an_expression`.
- [ ] A token of the client that the simulator has no data for is not in the text, on each client: `$procrppm`, `$<name>`, `$@versadmgred`, a `${...}` with one. Its letters mean nothing to a player, so this is a decision of this project where the client shows raw text. A token that fails in the client keeps its text as there: `$xyz`, and for a `${...}` its inner text and then the whole raw `${...}` with its `.N` (VERIFIED on Retail and Mists, answer 460, 5, and on Forever, answer 389). Test: `a_token_that_the_simulator_cannot_read_is_not_in_the_text`.
- [ ] A variable without a value makes the whole `${...}` fail; it is not 0 (answer 442, f3). Gap: this is also so behind the end of the expression, `${2*3)+$x}`, where the client does not read it (INFERRED from f1 and f2); no known text has it. What is behind a complete term and is not an operator only ends the expression: `2*3)` is 6.
- [ ] A division or a modulo by 0 in `${...}` is 0 (VERIFIED on Mists, INFERRED on the others, answer 366, d).
- [ ] `$AP`, `$OAP` and `$RAP` are the effective attack powers of `PlayerEffectiveAttackPower`: main hand, off hand and ranged. `$ap` and `$rap` are the base values, without buffs and weapons, and `$oap` is half of `$ap`. Alone they are cut; in `${...}` they are not. VERIFIED on Retail, PTR, Forever and Mists (answer 442, a and b), ASSUMPTION on Wrath, Era and Anniversary. INFERRED: the base values are the fourth and the fifth value of `PlayerEffectiveAttackPower`. Without supplied values all are `UnitAttackPower("player")`, and the off hand has the half of it, rounded for `$OAP`.
- [ ] `$pctH` is 1.0 in `${...}` (INFERRED; the client has a value of the player there, and which one is UNKNOWN). Gap: alone it is that value by 100, which no text here uses.
- [ ] `$sw1` is `$s1`, also behind a spell ID: no weapon damage. A `)` that closes nothing, or another character behind a complete term that is not an operator, ends the `${...}` with the value so far. A missing `)` is a failure. VERIFIED on Retail, PTR, Forever and Mists (answer 442, d and f), ASSUMPTION on Wrath, Era and Anniversary.
- [ ] `$SP`, `$SPH`, `$SPFR` and so on in `${...}` have the value of the player. INFERRED: `$SP` without a school is the best school.
- [ ] `$ghis:her;` has the second form for a female player (`UnitSex` 3) and else the first. INFERRED: a third form is not shown.

Wrath, Era and Anniversary: INFERRED, each rule of this file is the one of Mists, if no other rule stands here. The rows of Wrath are from the client 3.4.3.54261 and the profile is 3.3.5a; the differences are UNKNOWN.

## Implementation inventory

- `src/c_api/item_spell/shown_effects.rs`: which effects show, with description, cooldown and charges.
- `src/lua_api/globals/missing_surface/tooltip_info/item_effect_lines.rs`: text, colour and type of the lines.
- `src/lua_api/globals/missing_surface/tooltip_info/cooldown_text.rs`: the time, also for toys.
- `src/lua_api/globals/missing_surface/tooltip_info/builders.rs`: the order of all lines.
- `src/spell_amounts.rs`, `src/spell_description_resolver/level_amounts.rs`: the amounts that depend on a level, and their marks; `tools/spell_amounts.py` writes the rows.
- `src/spell_description_resolver/conditions.rs`: the conditions; `tools/spell_conditions.py` writes their marks.
- `src/spell_description_resolver/references.rs`: the names behind `$@`; `tools/gen_item_effect_texts.py` puts the texts of other spells into the text.
- `src/spell_description_resolver/client_buffer.rs`: the cut of a long description, with the size of each caller.
- `src/spell_description_resolver/unread_tokens.rs`: the tokens without a value, failure or gap.
- `src/item_effect_texts.rs`: the descriptions; `src/spell_descriptions.rs`: the order of the sources.

## Tests asserting this spec

- `tests/item_effect_lines.rs`: labels, colour, types, both cooldown texts and their times, the hidden total, charges, recipe, glyph, mount equipment, sockets.
- `tests/ui_fix_84_item_use.rs`: bag, by-ID and toy routes, and `$z`, on Retail.
- `tests/tooltip_measured_row_heights.rs`: the row heights of item 6948.
- `tests/spell_text_markers.rs`: no spell, recipe or trait description shows the mark of an amount.
- `tests/fixtures/forever_fix_44/toy.lua`, `tests/fixtures/ui_fix_67/toy.lua`: the remaining cooldown of a toy.
- `tests/forever_fix_63.rs`, `tests/forever_fix_64.rs`, `tests/forever_items_66.rs`: food and potions on Forever.
- `tools/test_spell_durations.py`, `src/spell_description_resolver/duration_text.rs`: the durations and their forms.
- `src/lua_api/globals/spellbook_data/text_tests.rs`: each spell of the books has a text or a reason.
- `tools/test_gen_item_effect_texts.py`: tokens with text behind the index, conditions, variables, the power of the player, and no raw token in a committed text.
- `src/spell_description_resolver/references/tests.rs`: the names behind `$@`, with the forms of answer 376.
- `src/spell_description_resolver/unread_tokens/tests.rs`: failures and gaps, the getters, and the number of gaps.
- `src/spell_description_resolver/conditions/tests.rs`: the conditions, and the texts of answer 373.
- `src/spell_description_resolver/client_buffer/tests.rs`: the cut, through `GetSpellDescription`, the tooltip data and the tooltip rows.
- `src/spell_amounts/tests.rs`: the amounts of the examples of answers 322 and 323.
- Unit tests in `cooldown_text.rs`, `item_effect_texts.rs` and `spell_description_resolver/amount_text.rs`.

## Known gaps

- 772 of Wrath shows the words of the Retail extract, with an instant damage that the Wrath spell does not have: the simulator has no damage and no delay of a weapon.
- No line for a description that refers to a text that is not resolved, or has an unknown value.
- Not modelled: lines of artifacts, runeforge powers, the PvP restriction and transmog; the red line above the maximum usable level; the previous rank; the glyph effect text; the created item and the reagents of a recipe; effects that item bonuses add; `SPELL_CHARGEUP_TIME` and `COOLDOWN_ON_LEAVE_COMBAT`.
- The client subtracts the category reduction of the player from the total cooldown, and applies the spell modifiers. The simulator has none of them.
- A change of the client strings in Lua does not change the amounts.
- A spell attribute that adds one tick to `$o` is not modelled.
- An effect flag can give `$t` another default period (answer 319). The column of this flag in the tables is UNKNOWN.
- The amounts in the hand-written item effects of Retail and Forever do not depend on a level.
- `$w` has only the amounts that the server sends (`AuraTooltipInput::points`); an effect without one is 0 (VERIFIED on Forever and Retail, answer 362, c). An aura without this input is one of the simulator: its calculated amount, not cut, is the one that the server sends (a decision of this project; what a real server sends is UNKNOWN).
- Without the aura, the client has the value 0 for `$w` and marks the variable as failed (VERIFIED, answer 323). What the text then shows is UNKNOWN; the simulator shows the amount of the spell.
- UNKNOWN: when Retail puts a blank line before the first effect.
