# Spell cast times

One lookup (`crates/sim-combat/src/spell_cast_times.rs`) gives the cast time of a spell to the
cast producer, `GetSpellInfo`, `C_Spell.GetSpellInfo` and the spell tooltip.

## What it must do

- [x] All clients: the cast time of a spell comes from the client tables. A spell
  without a cast time is instant.
- [ ] Mists: a `SpellScaling` row whose cast time grows wins over `SpellCastTimes` (VERIFIED, clean room
  answer 106, item 2). From `CastTimeMaxLevel` the time is `CastTimeMax`; below it the time is
  `CastTimeMin + (CastTimeMax - CastTimeMin) * (level - 1) / (CastTimeMaxLevel - 1)` in whole
  milliseconds. Fireball: 1500 at level 1, 1855 at 10, 2250 from 20. Test:
  `a_cast_time_grows_with_the_level_of_the_player`.
- [x] Era, Anniversary and Wrath: some times fall with the level of the caster
  (`data/blizzard/cast_times/{era,wrath}-level.tsv`, most are recipes). INFERRED: base plus the change for each level, not below the minimum. Copper Chain
  Pants on Era: 5000 at level 1, 3000 from 17. Rough Bronze Leggings on Wrath: 12250 at level 1, 5000
  from 30. Test: `a_time_falls_with_the_level_to_its_minimum`.
- [x] A cast with a time sends `UNIT_SPELLCAST_START`, fills `UnitCastingInfo` for
  that time and shows the original cast bar. At the end the Classic clients send
  `UNIT_SPELLCAST_SUCCEEDED`, then `UNIT_SPELLCAST_STOP`, with the GUID of START (clean room
  request 106, item 6; the server order is INFERRED). Retail, PTR and Forever send STOP first;
  their native order is UNKNOWN.
- [ ] Each accepted cast sends `UNIT_SPELLCAST_SENT` first, with the ID of its START and
  SUCCEEDED. The payload is unit, target name, cast GUID, spell ID (VERIFIED,
  `UnitDocumentation.lua` of six clients). INFERRED: Wrath sends unit, name, rank, target
  name, cast count. Without a target GUID the name is nil (clean room answer 117: VERIFIED on
  Mists and Retail, INFERRED elsewhere). INFERRED: an explicit cast on the player gives the
  player name. UNKNOWN: the name for a helpful spell that falls back to the player; nil here.
- [ ] Native SENT is a reply of the server (clean room answer 113, item 15): it needs no cast
  time, and its place before START and SUCCEEDED is INFERRED.
- [ ] A refused cast sends no SENT, no START and no STOP. It sends one event with the ID of the
  refused attempt (INFERRED). VERIFIED on Retail and Mists (clean room answer 119): a missing or
  wrong target gives `UNIT_SPELLCAST_FAILED`, a spell in progress `UNIT_SPELLCAST_FAILED_QUIET`.
- [ ] The client does not refuse a cast because of a running one (VERIFIED on Forever and Mists,
  clean room answer 335). INFERRED: the server refuses it, or keeps it if the running cast ends
  inside the queue window: [the send during a cast](spell-targeting-cursor.md). UNKNOWN on Wrath:
  there each cast during a cast is refused.
- [ ] The global cooldown, the cooldown of the spell, too little power and a target out of range
  refuse a cast with `UNIT_SPELLCAST_FAILED` (VERIFIED on Retail and Mists, clean room answer
  119). INFERRED: the order is range, cooldown, power, target; on Wrath target, spell in progress,
  cooldown.
- [ ] The tables of the client say which spells use the global cooldown and how long each cooldown
  is: [spell cooldowns and power costs](spell-recovery.md).
- [ ] INFERRED: a cast that the player stops, or that fails, gives the global cooldown back
  before its end events, so that a callback can cast again.
- [ ] The unit argument of `CastSpellByID`, `CastSpellByName` and `CastSpell` selects the
  recipient of the cast and the name in SENT; the current target does not count. The unit exists
  for the cast exactly when `UnitExists` is true, and SENT has its `UnitName`. INFERRED: a unit
  that does not exist gives FAILED, but a spell that needs no target unit is cast.
- [ ] `UseAction` obeys its unit argument. `C_SpellBook.CastSpellBookItem` obeys `targetSelf`
  (`SpellBookDocumentation.lua`): the player is the recipient.
- [ ] A cast during a channel ends the channel: SENT, `UNIT_SPELLCAST_CHANNEL_STOP`, START. The
  place of SENT is a best guess (UNKNOWN, clean room answer 117, item 4).
- [ ] An interrupted cast sends `UNIT_SPELLCAST_INTERRUPTED`, then STOP, both with its own GUID
  (VERIFIED, clean room answer 117).
- [ ] A spell without a cast time sends SENT, then `UNIT_SPELLCAST_SUCCEEDED`, then its channel,
  without START and STOP (INFERRED, clean room answer 117, item 3; the order of the channel is a
  best guess). `/castsequence` advances on SUCCEEDED.
- [ ] `C_Spell.GetSpellIDForSpellIdentifier` with a name gives the spell that
  `CastSpellByName` casts (INFERRED). `CastSequenceManager.lua:27` compares it with the events.
- [x] `GetSpellInfo` and `C_Spell.GetSpellInfo` give the time in milliseconds.
- [x] Spell tooltips show the time, or the [text of a spell without a time](tooltip-spell-composition.md).
- [x] Classic `CastSpellByName` finds known spells only (clean room request 105, VERIFIED on
  Mists, INFERRED on Wrath, Era and Anniversary). The whole text is a name first. Then
  `Name(Rank 2)` casts that rank, and `Name()` is the same as `Name`. An unknown name or rank
  casts nothing; there is no other rank instead. UNKNOWN: a message to the player.
- [x] A name without a rank casts the highest known rank. Mists prefers the spell without a
  subtext.
- [ ] Era, Anniversary, Wrath and Forever keep each learned rank. A name selects the highest
  known rank, `Name(Rank 2)` that rank if it is known. One rule serves `/cast`,
  `CastSpellByName`, the macro icon, tooltip and action, `IsUsableSpell`, `IsSpellInRange`,
  `GetSpellCooldown`, `C_Spell.IsSpellUsable` and `C_Spell.GetSpellCooldown` (INFERRED for
  native code). Public player reports of `/cast` without a rank:
  <https://warcraft.wiki.gg/wiki/Macro_(1.0)> (archived pre-2.0 page) and
  <https://us.forums.blizzard.com/en/wow/t/macro-help/354179> (Classic forum, 2019). That the
  queries use the rank of the cast is a simulator consistency rule (INFERRED).
- [ ] Era, Anniversary, Wrath and Forever: a query by name reads the spells of the player only,
  with the rule above, or on Forever with [its own](spell-identifier-resolver.md): `GetSpellInfo`, `C_Spell.GetSpellInfo`, `GetSpellTexture`,
  `C_Spell.GetSpellTexture`, `C_Spell.GetSpellSubtext`, `C_Spell.GetSpellLink`,
  `C_Spell.GetBaseSpell` and the other C_Spell queries that resolve a spell name. A name or rank that is not known gives nil; an ID is not
  limited. INFERRED: <https://warcraft.wiki.gg/wiki/API:GetSpellInfo> ("When passing a name
  requires the spell to be in your Spellbook") and
  <https://warcraft.wiki.gg/wiki/API_types/SpellIdentifier> ("it requires the spell to be in
  your spellbook"). `C_Spell.DoesSpellExist` has the same rule
  ([client spell table](client-spell-table.md)).
- [ ] A query by name finds each spell that the spellbook shows: the player's book, also its
  profession lines, and then the pet book. A cast reads the player's book only. Wrath reads the
  slot records of its own book for both.
- [ ] Era, Anniversary and Forever: each spell of a `Pet - ` skill line has a record by ID
  in the [client spell table](client-spell-table.md), so a query by name of a pet book
  spell gives a record. No tab of the player has these spells and no query by name finds them
  without the pet book. Test: `tests/ranked_spell_names.rs`.
- [ ] A name or a rank that the player does not know casts nothing, on every client.
- [x] INFERRED: `Name (Rank 2)`, with a space, casts nothing.
- [x] A spell ID that the client does not have and a name without a spell start no cast and send
  no event (INFERRED). The [client spell table](client-spell-table.md) has the spells of the client. Test:
  `a_spell_that_does_not_exist_casts_nothing`.
- [ ] Retail, PTR, Mists and Forever: `CastSpellByID` does nothing for a spell without an item in
  the book of the player or the pet: no event, no error, no return value (clean room answers 287,
  300, 303: VERIFIED on Retail and Mists; INFERRED on PTR and Forever). This also refuses a known
  mount and a known recipe. The current override of a book spell is cast. A spell slot in
  `UseAction` needs a known spell only. The checks are at these entry points, not in the common
  cast, so an item can cast a spell that the player does not know. The other clients were not
  checked and still cast the spell. Known gaps: the exception list of the client (INFERRED: the
  spells of the scenario step) and the slot subtypes that skip the test. Tests:
  `tests/combat_verbs.rs`, module `unknown_spells`; `tests/known_and_book_spells.rs`.
- [x] An item spell and a recipe are cast with their own time and target. A spell with an empty
  name is `Spell <ID>`. Known gap: on Retail, PTR and
  Forever such a spell has the default global cooldown and no own cooldown, except the use spell of an item (see [item use](item-use.md)). Tests:
  `the_spells_of_a_mount_an_item_and_a_recipe_are_cast`, `the_spell_of_a_toy_is_cast`.
- [x] `CastSpellByName` finds a collected mount (VERIFIED on Retail for a known mount spell, clean
  room answer 248; INFERRED elsewhere). Test: `the_name_of_a_collected_mount_is_cast`.
- [x] `CastSpellByName` finds only a known spell; on Retail, PTR, Mists and Forever no recipe.
  Retail, PTR and Forever use the lookup of the macros (VERIFIED on Retail, clean room answer 248 section 4; INFERRED elsewhere).
- [x] The table is a static slice, sorted by spell ID, with a binary search. Nothing
  is built at startup.
- [x] Classic `SpellStopCasting` on a cast sends `UNIT_SPELLCAST_FAILED_QUIET`, then
  `UNIT_SPELLCAST_STOP`, and gives true. It sends no `UNIT_SPELLCAST_INTERRUPTED` (clean room
  request 106, VERIFIED on Mists, INFERRED on Wrath, Era and Anniversary). Auto attack is
  not a cast there: false, and the attack goes on (INFERRED).
- [x] Classic: a spell with a channel time starts a channel, after its cast time if it has
  one. `UNIT_SPELLCAST_CHANNEL_START` has no cast GUID; `UnitChannelInfo` gives the channel and
  `UnitCastingInfo` nothing; the original bar shows it.
- [x] Completion, cancel and replacement of a Classic channel send
  `UNIT_SPELLCAST_CHANNEL_STOP` with nil for the cast GUID and for `interruptedBy`. A channel
  without a cast time sends no START and no STOP. The Wrath payload is unit, name, rank and
  cast count 0.
- [x] INFERRED: a Classic channel that starts during auto attack sends no cancel event, and
  the attack goes on.
- [x] After the end time, the Classic `UnitChannelInfo` gives nothing, also before the event.
- [x] Classic `SpellStopCasting` on a channel gives true and ends the channel at once.
  INFERRED: the native client waits for the server (VERIFIED on Mists); the simulator stands
  for the server.

## Sources

- VERIFIED, `SpellMisc.CastingTimeIndex` and `SpellCastTimes.Base` of the client
  build named in `data/blizzard/cast_times/provenance.json`
  (`tools/gen_cast_times.py`, difficulty 0). Each client has one binary file: 8 bytes for each
  spell, ID and milliseconds as little endian u32, sorted by ID.
- The tables have all spells of the client: Retail 12.1.5.70783, PTR 12.1.7.70493,
  Forever 1.60.1.70707, Mists, Wrath and Era.
- The Wrath values are from build 3.4.3.53788. The tool source has no table of
  3.3.5a (12340); a difference between the two builds is UNVERIFIED.
- INFERRED: `UnitCastingInfo` and `UnitChannelInfo` give no values for a spell without a
  client record.
- `isTradeSkill` of `UnitCastingInfo` and `UnitChannelInfo` is `SpellMisc.Attributes[0]`
  bit 0x20 of the spell: true for a recipe, false for gathering, Disenchant and a spell
  without a row (clean room answer 282, VERIFIED on Retail, PTR, Mists and Forever;
  INFERRED on Era, Anniversary and on Wrath 3.3.5a, whose table is from build 3.4.3.53788). The attribute is in the
  [client spell table](client-spell-table.md). Ten enchanting recipes of the Era profession data do not have the bit.
- VERIFIED (same answer): a spell ID without a `SpellName` row gives no values. Lua cannot cast
  such an ID. Known gap: a cast of `A_Admin` with such an ID gives values, except on Wrath.
- Haste, talents and forms do not change the time. The native
  `GetSpellInfo` applies the modifiers and the cast speed (clean room request 106, item 1,
  VERIFIED on Mists): known gap.

## Consumers of the end events

VERIFIED in the vendor files. They do not prove the native
events.

| Consumer | Replaced cast | Refused cast |
|---|---|---|
| Casting bar (`CastingBarFrame.lua`) | Nothing: START of the new cast sets the bar and its cast ID. An end event of the old cast after that START has no effect. | Nothing: FAILED with a different cast ID does not change the bar. |
| `/castsequence` (`CastSequenceManager.lua:54-105`) | An end event with the cast ID of SENT, else the sequence waits. | Nothing without SENT; after SENT, FAILED or FAILED_QUIET with the same cast ID. |
| `/castsequence` of Wrath (`ChatFrame.lua:722-752`) | An end event with the unit and the spell name. | The same. There is no cast ID in the comparison. |
| `/castrandom` (`CastRandomManager.lua`) | Nothing: only SUCCEEDED selects the next spell. | Nothing. |
| Action button (`ActionButton.lua:1066-1077`; not Wrath) | STOP or INTERRUPTED for the old spell ends its cast animation. | FAILED ends the ground target animation. |
| Specialization frame (`Blizzard_ClassSpecializationsFrame.lua:185`; Retail, PTR, Forever) | FAILED or INTERRUPTED with the activation spell, else the frame stays in progress. | The same. |
| Professions page (`Blizzard_ProfessionsCrafting.lua:261`; Retail, PTR, Forever) | FAILED or INTERRUPTED. | A FAILED of any spell also resets the page. |

`SecureCmdOptionParse` reads no cast event.

## Known gaps

- [ ] On Wrath a FAILED for the spell of a sequence ends its wait, because
  `ChatFrame.lua:722-752` compares only the unit and the name.
- [ ] A refusal shows no error text.
- [ ] Power: a cast takes no power, and a power type without a pool in the simulator (Holy Power) does not refuse.
- [ ] Range: only a supplied range fact refuses, on the clients that have this input (not Mists,
  Era and Anniversary).
- [ ] Some native refusals bypass the events or have no GUID (VERIFIED, clean room answer 119).
- [ ] No model for mouseover, boss and nameplate units: `UnitExists` is false, so a cast on them
  gives FAILED. The pet, a vehicle, an NPC and an arena opponent have no health here: a cast on
  them sends its events and changes no health.
- [ ] `A_Admin.SetCasting`, a specialization change, crafting and Auto Attack still replace a
  running cast.
- [ ] No `UNIT_SPELLCAST_SENT`: pet spells, crafting, specialization changes, `A_Admin` casts
  and the auto repeat of Forever. Only `/castsequence` reads SENT of the pet.
- [ ] `SpellStopCasting` does not read the attributes of spells that the player cannot stop
  (VERIFIED on Mists: `Attributes_10` 0x40000000, for a channel also `Attributes_11` 0x40).
- [ ] Retail, PTR and Forever: `CastSpellByName` of a pet spell casts it as a spell of the player.
- [ ] The server sets the place of `UNIT_SPELLCAST_SUCCEEDED` against CHANNEL_START
  (clean room request 106, item 5). The order here is INFERRED.
- [ ] A channel applies its effect once, at its start. There are no ticks, no pushback and no
  `UNIT_SPELLCAST_CHANNEL_UPDATE`.
- [ ] Auto attack uses the cast slot, so `AttackTarget` ends a channel, and on Mists, Era and
  Anniversary `UnitCastingInfo` gives the attack, also during a channel. A cast with a time
  replaces the attack, so a spell with a cast and then a channel (Mind Control) ends it.
- [ ] The cast time does not include modifiers, haste, the level rule of `SpellCastTimes` (`PerLevel`,
  `Minimum`) or a negative base (clean room request 106). No class spell has `PerLevel`.
- [ ] Mists: a `SpellScaling` row with the same cast time at each level does not yet win over a different
  time in `SpellCastTimes`.
- [ ] The Classic tooltip has one row for the cast time and the
  [full cooldown](tooltip-spell-composition.md). It has no combined cost and range row (clean room request 106).
- [ ] Spells with a time that changes with the level (`PerLevel`), and spells with
  a negative base and a minimum of 0 or more, have no row and stay instant. No class spell
  has a `PerLevel` time.
- [ ] Forever: the shared catalogue has spells that the Forever tables do not have
  (Holy Light 82326). They are instant there.
- [ ] Retail, PTR and Forever: a channeled spell with a cast time (Mind Control 605)
  makes only the cast part when Lua casts it.

## Channels on Classic: data and consumers

`crates/sim-combat/src/spell_channel_times.rs` reads `data/blizzard/channel_times/`. The events and values are VERIFIED on
Mists (clean room request 106) unless this spec says INFERRED, and INFERRED on Wrath, Era and
Anniversary. The second value of `UnitChannelInfo` is the text `CHANNELING`.

- Data: `SpellDuration.Duration` of the spells with bit 0x4 or 0x40 in
  `SpellMisc.Attributes_1`, same generator and builds as the cast times.
- INFERRED: the two bits mean "channeled". On each client the known channels have one of
  them (Drain Life, Arcane Missiles, Mind Flay, Blizzard, Hurricane, Evocation,
  Tranquility, First Aid, Fishing), and nine known other spells have none. Mend Pet has
  the bit only on Era.
- No row: a duration of 0 or -1, no duration record (Mists Fishing 7620), and Lock Jaw
  (48628, Wrath), whose duration has a range.
- Some spells have both times (Mind Control 605: 3 seconds, then the channel).
- Haste, talents and combo points do not change the value; the native rule for the duration is
  UNKNOWN.

| Client | Original consumer | What it reads |
|---|---|---|
| Wrath | `FrameXML/CastingBarFrame.lua:189-245` | START and UPDATE read `UnitChannelInfo` (text, icon, start, end); without a name, START hides the bar, and so does UPDATE. STOP (`:119`) needs only `self.channeling`, not the cast count |
| Wrath | `TargetFrame.lua:876`, `FocusFrame.lua:330` | `UnitChannelInfo` when the unit changes, then a CHANNEL_START call to the bar |
| Wrath | `RestrictedEnvironment.lua:197` | `UnitChannelInfo("player")` for the secure condition |
| Mists, Era, Anniversary | `Blizzard_UIPanels_Game/Shared/CastingBarFrame.lua:118-145,343,429` | START and UPDATE read `UnitChannelInfo`. STOP takes `(unit, castGUID, spellID, interruptedBy)`: nil means complete, a value shows the interrupted bar |
| Mists, Era, Anniversary | `Blizzard_ActionBar/Shared/ActionButton.lua:1088-1091,1695` | START and STOP of the player; start and end from `UnitChannelInfo` |
| Mists, Era, Anniversary | `Blizzard_UnitFrame/Classic/TargetFrame.lua:1055` | `UnitChannelInfo` when the target changes |
| Mists, Era, Anniversary | `Blizzard_CombatAudioAlertManager.lua:101-105,936` | START, STOP and `UnitChannelInfo` for the audio alert |
| Mists, Era, Anniversary | `Deprecated_UnitScriptOverrides.lua:13` | `UnitChannelInfo("player")` behind an old global |

## Tests asserting this spec

- `crates/sim-combat/src/spell_cast_times.rs`, `tools/test_gen_cast_times.py` (the files)
- `tests/combat_verbs.rs`, `tests/classic_cast_times.rs`, `tests/classic_channels.rs`,
  `tests/mainline_cast_times.rs`, `tests/c_spell_probes.rs`, `tests/ranked_spell_names.rs`
