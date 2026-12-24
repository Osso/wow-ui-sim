# Spell cooldowns and power costs

`src/spell_recovery.rs` and `src/spell_power.rs` hold the cooldowns and the power costs of
the spells of each client. Anniversary uses the tables of Era.

## What it must do

- [ ] A cast starts the global cooldown only if the start recovery category of the spell is 133
  and its time is more than 0. Every spell of that category waits for the global cooldown, for the
  cooldown queries and for the refusal of a cast. VERIFIED on Wrath for the queries; INFERRED for
  the refusal and for the other clients (clean room request 147, item 1).
- [ ] Divine Shield 642 starts the global cooldown and waits for it. Shield of the Righteous
  53600 (Retail, PTR, Mists) does neither.
- [ ] A cast starts the cooldown of the spell. If the spell has a category with a time, the cast
  starts that time on every spell of the category (Earth Shock and Flame Shock on the Classic
  clients). A running cooldown that ends later stays.
- [ ] INFERRED: the cooldown of a spell with a cast time starts when the cast is complete
  (request 147, item 5).
- [ ] INFERRED: haste does not change the global cooldown (item 2). A category time without a
  category has no effect (item 3).
- [ ] The cost of a spell comes from the table of the client. A cast with too little power is
  refused.
- [ ] The tables hold more than one unit for each displayed point of some powers (VERIFIED,
  `PowerType.DisplayModifier`): 15 rage is 150. The refusal compares equal units.
- [ ] INFERRED: `GetSpellPowerCost` gives the units of the table, and a percentage is of the
  maximum power (item 4).
- [ ] A spell that no table of the simulator has waits for a global cooldown of 1.5 seconds
  (simulator default).

## Sources

- VERIFIED: `SpellCooldowns`, `SpellCategories` and `SpellPower`, difficulty 0, of the client build
  that each file in `data/spell_recovery/` and `data/spell_power/` names
  (`tools/gen_spell_recovery.py`).
- Retail, PTR and Forever have rows only for the spells of the simulator catalogue. Regenerate the
  tables when a spell enters it. The other clients have all spells.
- The Wrath values are from build 3.4.3.53788; a difference from 3.3.5a (12340) is UNVERIFIED.

## Known gaps

- [ ] Charge categories have no model (request 147, item 5), so on Retail and PTR the charge recovery
  of these supplied spells does not show: 1022, 1044, 4987, 8690, 20473, 35395, 53595, 62124, 86659,
  184575, 190784, 204019, 213644, 255937, 275779, 387174; also 24275. Four of them have a shorter
  cooldown in `SpellCooldowns`, which shows: 1022 and 1044 (1.5 s), 86659 (8 s), 190784 (0.75 s).
- [ ] Other start recovery categories than 133 have no model (Crusader Aura 32223 on Mists).
- [ ] A cooldown that starts when the aura of the spell ends (Stealth) starts with the cast.
- [ ] `ManaCostPerLevel` has no effect. No class spell of the Classic tables uses it.
- [ ] Talents, haste and auras change no cooldown and no cost.
