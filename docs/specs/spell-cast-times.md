# Spell cast times

One lookup (`src/spell_cast_times.rs`) gives the cast time of a spell to the
cast producer, `GetSpellInfo`, `C_Spell.GetSpellInfo` and the spell tooltip.

## What it must do

- [x] Wrath, Mists, Era and Anniversary: the cast time of a spell comes from the
  client tables. A spell without a cast time is instant.
- [x] A cast with a time sends `UNIT_SPELLCAST_START`, fills `UnitCastingInfo` for
  that time and shows the original cast bar. At the end the Classic clients send
  `UNIT_SPELLCAST_SUCCEEDED`, then `UNIT_SPELLCAST_STOP`, with the GUID of START (clean room
  request 106, item 6; the server order is INFERRED). Retail, PTR and Forever send STOP first;
  their native order is UNKNOWN.
- [x] `GetSpellInfo` and `C_Spell.GetSpellInfo` give the time in milliseconds.
- [x] Classic spell tooltips show the time. An instant spell gets no row (known gap).
- [x] Classic `CastSpellByName` finds known spells only (clean room request 105, VERIFIED on
  Mists, INFERRED on Wrath, Era and Anniversary). The whole text is a name first. Then
  `Name(Rank 2)` casts that rank, and `Name()` is the same as `Name`. An unknown name or rank
  casts nothing; there is no other rank instead. UNKNOWN: a message to the player.
- [x] A name without a rank casts the highest known rank. Mists prefers the spell without a
  subtext.
- [x] INFERRED: `Name (Rank 2)`, with a space, casts nothing.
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
  build named in each file of `data/cast_times/`
  (`tools/gen_classic_cast_times.py`, difficulty 0).
- The Wrath values are from build 3.4.3.53788. The tool source has no table of
  3.3.5a (12340); a difference between the two builds is UNVERIFIED.
- Haste, talents and forms do not change the time. The native
  `GetSpellInfo` applies the modifiers and the cast speed (clean room request 106, item 1,
  VERIFIED on Mists): known gap.

## Known gaps

- [ ] `SpellStopCasting` does not read the attributes of spells that the player cannot stop
  (VERIFIED on Mists: `Attributes_10` 0x40000000, for a channel also `Attributes_11` 0x40).
- [ ] Retail, PTR and Forever: a name that no catalogue has starts a cast of 1.5 seconds
  (simulator default), and the catalogue also gives spells that the player does not know.
- [ ] A channel sends no `UNIT_SPELLCAST_SUCCEEDED` of its own: the server sets its place
  (UNKNOWN), and an instant spell sends none here either.
- [ ] A channel applies its effect once, at its start. There are no ticks, no pushback and no
  `UNIT_SPELLCAST_CHANNEL_UPDATE`.
- [ ] Auto attack uses the cast slot, so `AttackTarget` ends a channel, and on Mists, Era and
  Anniversary `UnitCastingInfo` gives the attack, also during a channel.
- [ ] The instant text of the tooltip. VERIFIED on Mists (clean room request 106, item 3): a
  time of zero gives `SPELL_CAST_TIME_INSTANT` if the spell has a positive mana cost line, else
  `SPELL_CAST_TIME_INSTANT_NO_MANA`; a negative time gives `SPELL_CAST_TIME_INSTANT`. Channeled,
  next melee and next ranged spells have their own texts.
- [ ] The cast time does not include modifiers, haste, the level rule (`PerLevel`, `Minimum`,
  `SpellScaling`) or a negative base (clean room request 106). No class spell has `PerLevel`.
- [ ] The Classic tooltip has one cast time row. It has no combined cost, range and cooldown
  rows and no instant, channeled, next melee or next ranged text (clean room request 106).
- [ ] A spell that no catalogue names starts no channel. It gets the default
  cast of 1.5 seconds as before (Mists Drain Life 689).
- [ ] Spells with a time that changes with the level (`PerLevel`), and spells with
  a negative base (hunter shots), have no row and stay instant. No class spell
  has a `PerLevel` time.
- [ ] Retail, PTR and Forever know the time of three spells only: 19750 (1.5 seconds),
  82326 (2.5 seconds) and 7328 (10 seconds). All other catalogue spells there are instant,
  and `C_Spell.GetSpellInfo` gives `castTime` 0 for them, also for a spell that has a cast
  time in the real client (Frostbolt). There is no generated table for these clients.

## Channels on Classic: data and consumers

`src/spell_channel_times.rs` reads `data/channel_times/`. The events and values are VERIFIED on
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

- `tests/classic_cast_times.rs`, `tests/classic_channels.rs`, `tests/c_spell_probes.rs`
