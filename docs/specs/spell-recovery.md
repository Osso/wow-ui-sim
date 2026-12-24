# Spell cooldowns and power costs

`src/spell_recovery.rs` and `src/spell_power.rs` hold the cooldowns and the power costs of
the spells of each client. Anniversary uses the tables of Era.

## What it must do

Item numbers are those of clean room answer 147.

- [ ] A cast starts the global cooldown only if the start recovery category of the spell is 133
  and its time is more than 0. Every spell of that category waits for the global cooldown, also with
  a time of 0. VERIFIED for the queries on Wrath, Retail, Mists and Forever (item 1); INFERRED for
  Era and for the refusal of a cast.
- [ ] Divine Shield 642 starts the global cooldown and waits for it. Shield of the Righteous
  53600 (Retail, PTR, Mists) does neither.
- [ ] Spell haste divides the global cooldown. VERIFIED (item 2): on Retail only above 750 ms, with a
  result of 750 to 2000 ms; on Mists and Forever only above 1000 ms, with a result of 1000 to
  1500 ms. Melee and ranged spells, abilities and tradeskills are excluded; the generator marks the
  others.
- [ ] A cast starts the cooldown of the spell. If the spell has a category with a time, the cast
  starts that time on every spell of the category (Earth Shock and Flame Shock on the Classic
  clients). A running cooldown that ends later stays. INFERRED: a category time without a category
  has no effect (item 3).
- [ ] INFERRED: the cooldown of a spell with a cast time starts when the cast is complete
  (item 6).
- [ ] A cast spends a charge of its charge category, and the charges come back one after the other.
  VERIFIED on Retail (item 5): when all charges are spent, the cooldown query gives the recovery of
  the next charge, also if the maximum is 1.
- [ ] `C_Spell.GetSpellCharges`, `C_ActionBar.GetActionCharges`, `GetSpellBookItemCharges`, the charge
  durations, `GetRecipeCooldown`, the display counts and, on Mists, the global `GetSpellCharges` read
  the same charges as the cooldown query and the refusal. A state in `SimState.spell_charges` that
  the host supplies is the start of the model: casts spend it and time gives it back.
- [ ] INFERRED: a spell of a charge category always gives charge information, also with a maximum of
  1. With all charges, the start is 0 and the duration is that of one recovery. A spell without a
  charge category gives nothing.
- [ ] INFERRED: the action button shows no number for a maximum of 1. VERIFIED on Retail for
  `C_Spell.GetSpellDisplayCount`.
- [ ] INFERRED: `SPELL_UPDATE_CHARGES`, then `ACTIONBAR_UPDATE_COOLDOWN`, are sent after the
  `SPELL_UPDATE_COOLDOWN` of a cast that spends a charge, and when a charge comes back.
- [ ] A cast whose cooldown ends inside `SpellQueueWindow` waits for the end; an earlier cast is
  refused. VERIFIED: the cast checks of Retail and Mists consider the window (item 1). INFERRED: only
  the last cast waits, it sends its events when it starts, and the other clients do the same.
- [ ] `SpellCancelQueuedSpell()` drops the cast that waits (not on Wrath).
- [ ] `GetSpellBaseCooldown(spellID)` gives the greater of the own time and the category time, also
  without a category (VERIFIED, item 3), and the global cooldown, both in milliseconds and without
  haste. INFERRED: an unknown spell gives nothing. Wrath does not have the function.
- [ ] The cost of a spell comes from the table of the client. A cast with too little power is
  refused.
- [ ] `GetSpellPowerCost` and the refusal use displayed points. The tables hold more than one unit
  for a point of some powers (`PowerType.DisplayModifier`): 15 rage is 150. VERIFIED on Retail, Mists
  and Forever (item 4): each part of the cost is cut to an integer before the sum. `PowerCostMaxPct`
  is of the maximum power. INFERRED: `PowerCostPct` is of the base mana.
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

- [ ] The simulator has no base mana. `PowerCostPct` uses the maximum mana.
- [ ] A cast that spends no charge does not send `ACTIONBAR_UPDATE_COOLDOWN`, so the action button
  does not show its cooldown until another update.
- [ ] `tick_casting` finds the charges that came back. `A_Admin.AdvanceTime` alone sends no event.
- [ ] Era and Anniversary do not have the global `GetSpellCharges`.
- [ ] A cast during another cast does not wait; it gives `UNIT_SPELLCAST_FAILED_QUIET`.
- [ ] Haste does not change the global cooldown on Wrath, Era and Anniversary; those clients are
  UNKNOWN.
- [ ] The scaling path for effect 417 and the multiplier down to 500 ms on Retail and Forever
  (item 2) have no model. Their gameplay sources are UNKNOWN.
- [ ] The category flag `0x02`, which admits a category cooldown in another way (item 3), has no
  model.
- [ ] `GetSpellBaseCooldown` gives a global cooldown of 0 for a spell of another start recovery
  category.
- [ ] Other start recovery categories than 133 have no model (Crusader Aura 32223 on Mists).
- [ ] A cooldown that starts when the aura of the spell ends (Stealth) starts with the cast.
- [ ] `ManaCostPerLevel` has no effect. No class spell of the Classic tables uses it.
- [ ] Talents and auras change no cooldown, no charge and no cost. Haste changes no cooldown but the
  global one.
