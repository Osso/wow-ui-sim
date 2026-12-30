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
  durations, `GetRecipeCooldown`, the display counts and, on Mists, Era and Anniversary, the global `GetSpellCharges` read
  the same charges as the cooldown query and the refusal. A state in `SimState.spell_charges` that
  the host supplies is the start of the model: casts spend it and time gives it back.
- [ ] The cooldown queries ask only whether the client has the spell, not whether the player knows it.
  VERIFIED on Retail and Mists (clean room answer 299), INFERRED on the other clients.
  - Without a cooldown, `C_Spell.GetSpellCooldown` gives 0, 0, enabled, rate 1 and `isActive` false, and
    `C_Spell.GetSpellCooldownDuration` gives an empty object.
  - Both give no value for a spell that the client does not have, and `C_Spell.GetSpellChargeDuration`
    gives none for a spell without charges. A cooldown that the host supplies counts as the spell.
  - A spell without a row in the tables does not wait for the global cooldown. There is no default time.
- [ ] The charge queries and the cooldown events follow clean room answer 156: VERIFIED on Retail and
  Mists, INFERRED on the other clients.
  - A spell without a charge category gives no value (`select("#", ...)` is 0) from
    `C_Spell.GetSpellCharges` and from the global. `C_SpellBook.GetSpellBookItemCharges` also gives
    no value (VERIFIED on Retail, INFERRED on PTR and Forever; clean room answer 158).
  - `C_ActionBar.GetActionCharges` gives one table for such a spell: all numbers are 0, `chargeModRate`
    is 1 and `isActive` is false. VERIFIED on Mists, Retail and Forever (answer 158), INFERRED on PTR,
    Era and Anniversary.
  - Each action slot of the bars always gives one table, also an empty slot and a macro without a spell.
    A slot outside the bars gives no value, see [action slot argument](action-count-outputs.md#action-slot-argument). An item uses its use spell; the item of a macro has priority
    over its spell. VERIFIED on Retail (clean room answer 159), INFERRED on the other clients.
    On all clients the action of a macro is its
    [resolved result](macro-action-showtooltip.md#resolved-result-and-tooltip).
  - Book slot 0 and a slot after the end of the book give no value. VERIFIED on Retail (answer 159).
  - INFERRED: `C_ActionBar.GetActionChargeDuration` finds the spell of an action in the same way.
  - No native global `GetActionCharges` was found. The vendor wrapper `Deprecated_ActionBar.lua` defines
    it with five numbers; the simulator does not.
  - A spell with a maximum of 1 gives charge information. `isActive` needs a maximum of more than 1,
    a spent charge, a start and a duration. The global gives five numbers and no Boolean.
  - With all charges, the start is 0, the duration is that of one recovery, the rate is 1 and
    `isActive` is false. Only the Mists global gives another start:
    `((0 - recovery in ms) mod 2^32) * 0.001`.
  - `GetActionDisplayCount` and `C_Spell.GetSpellDisplayCount` give a charge number only for a
    maximum of more than 1. Items and use counts have their own path.
  - The events have this order: `ACTIONBAR_UPDATE_COOLDOWN`, `SPELL_UPDATE_CHARGES` (only if a charge
    changed), `SPELL_UPDATE_COOLDOWN`. The last one names the spell, no base spell, the category and
    the start recovery category (0 without one). When a charge comes back, all its values are nil.
  - `ACTIONBAR_UPDATE_COOLDOWN` is sent once for all changes of a drain: the global cooldown, the
    cooldown and the charge of a cast. INFERRED: the start of a cast and one `tick_casting` are one
    drain each. A cast that starts no cooldown sends none of these events.
  - Charges come back by the local clock, at the first update after the deadline. One update gives
    all charges whose time is over.
- [ ] A cast whose cooldown ends inside `SpellQueueWindow` waits for the end; an earlier cast is
  refused. VERIFIED: the cast checks of Retail and Mists consider the window (item 1). INFERRED: only
  the last cast waits, and the other clients do the same. On Wrath it sends all its events when it
  starts; on the others it is already sent. The same place holds a cast that waits for the end of a running one
  ([the send during a cast](spell-targeting-cursor.md)).
- [ ] `SpellCancelQueuedSpell()` drops the cast that waits (not on Wrath).
- [ ] `GetSpellBaseCooldown(spellID)` gives the greater of the own time and the category time, also
  without a category (VERIFIED, item 3), and the global cooldown, both in milliseconds and without
  haste. A spell that the client does not have gives nothing (VERIFIED, answer 299). Wrath does not have the function.
- [ ] The cost of a spell comes from the table of the client. A cast with too little power is
  refused.
- [ ] `GetSpellPowerCost` and the refusal use displayed points. The tables hold more than one unit
  for a point of some powers (`PowerType.DisplayModifier`): 15 rage is 150. VERIFIED on Retail, Mists
  and Forever (item 4): each part of the cost is a whole number before the sum. `PowerCostMaxPct`
  is of the maximum power, and its part is rounded to the nearest whole number (VERIFIED on Retail,
  Forever and Mists, clean room answer 326). It counts only if `PowerCostPct` is 0 (VERIFIED on Retail
  and Forever, INFERRED on the other clients; no spell of the tables has both).
- [ ] The maximum of that part: health and mana of the player; Mists has the maximum of the player for
  all powers. For most other powers Retail and Forever use `PowerType.MaxBasePower` of the table
  (VERIFIED, answer 326; INFERRED on PTR and that no other power is an exception).
- [ ] `PowerCostPct` is of the base mana, and its part is rounded to the nearest whole number (VERIFIED
  on Retail, Mists and Forever, clean room answer 323). INFERRED: an exact .5 goes to the even number,
  the percentage of each second has the same rule, and a power that is not mana uses its maximum.
- [ ] The base mana comes from the table of the client by class and level. A class or level without a
  value has 0. `A_Admin.SetBaseMana(amount)` replaces it; without an argument the table applies again.
  INFERRED: the server of the client sends the values of these tables.
- [ ] Era, Anniversary and Wrath up to level 60 use the table of Forever, Wrath from 61 to 80 the values
  of AzerothCore (INFERRED; evidence in `data/base_mana/provenance.json`). Above level 80 Wrath has no
  value, and the maximum mana replaces the base mana.
- [ ] On Retail and Forever `GetSpellPowerCost` leaves out a cost with a type below 0 or from 30 on, thus
  the health costs (VERIFIED, clean room answer 326; INFERRED on PTR). It has no class test: a Forever
  Warrior gets the combo points. INFERRED: a spell with only such costs (1454) gives nil. The other
  clients list them; whether Mists does is UNKNOWN.
- [ ] `GetSpellPowerCost` gives all other costs of the table, also those of 0 (VERIFIED on Retail and Mists,
  clean room answer 321). `hasRequiredAura` is true only if the cost needs an aura and the player has
  it. Without that aura `minCost` and `cost` are 0: this is not a free cast. `cost` includes the
  optional part, on Retail not above the maximum power (VERIFIED): Kidney Shot has `minCost` 1 and
  `cost` 5. A power that the spell gives has a cost of 0. INFERRED: `costPerSec` is also 0 without
  the aura.
- [ ] The tables have all spells of the client. A spell without a row has no cooldown and does not
  wait for the global cooldown.

## Sources

- VERIFIED: `SpellCooldowns`, `SpellCategories` and `SpellPower`, difficulty 0, of the client build
  that each file in `data/spell_recovery/` and `data/spell_power/` names
  (`tools/gen_spell_recovery.py`).
- The base mana: the tables that `data/base_mana/provenance.json` names
  (`tools/gen_base_mana.py`), read by `src/base_mana.rs`.
- The generator compares the recovery table with the CSV files and stops if a spell with a cooldown,
  a category, charges or the global cooldown is absent. The table is binary; its layout is in the
  generator, and `src/spell_recovery/table.rs` reads it.
- `SpellPowerDifficulty` (Wrath, Mists, Retail, PTR) names the costs of other difficulties. INFERRED:
  they are not the cost of the player, so the tables leave them out.
- The Wrath values are from build 3.4.3.53788; a difference from 3.3.5a (12340) is UNVERIFIED.

## Known gaps

- [ ] UNKNOWN: Mists can cut the `PowerCostPct` part instead of rounding it. The client has both cases, and
  a version value selects one (answer 326, B). The simulator rounds.
- [ ] The charge functions raise no error for a negative or wrong-type argument. The native client does.
- [ ] Mists multiplies the cost of a spell with a `SpellScaling` row by a factor of the cast time at a
  low level (VERIFIED, answer 323, A3). The simulator has no such factor.
- [ ] The base mana of a Wrath Warlock at level 70 is 2615 in the source and 2871 in the wiki.
- [ ] UNKNOWN: if `SPELL_UPDATE_USABLE` follows a change of the charges. The simulator does not send
  it; native it comes after `SPELL_UPDATE_COOLDOWN` in one drain.
- [ ] `SPELL_UPDATE_COOLDOWN` never names a base spell. The direction of that value is UNKNOWN.
- [ ] `tick_casting` finds the charges that came back. `A_Admin.AdvanceTime` alone sends no event.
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
