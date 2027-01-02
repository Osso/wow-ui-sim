# Heal prediction and absorbs

Incoming heals, damage absorbs and heal absorbs of a unit, as the stock unit frames show them on their health bars. Evidence: the stock API documentation, unless a line says INFERRED.

- [ ] `UnitGetIncomingHeals(unit)` is the sum of all heals on their way to the unit; with a healer, only the heals of that healer.
- [ ] VERIFIED on Retail and Forever (answer 714, C): it is nil for a unit that does not exist, and 0 without a heal or for a healer that does not exist. The absorb getters give 0 in both cases.
- [ ] INFERRED: a heal that the player casts counts from `UNIT_SPELLCAST_START` to the end of the cast. Its amount is the heal that the simulator applies at the end. A spell without a modelled heal gives nothing.
- [ ] `UnitGetTotalAbsorbs` and `UnitGetTotalHealAbsorbs` give the supplied absorbs, 0 without one.
- [ ] `UNIT_HEAL_PREDICTION`, `UNIT_ABSORB_AMOUNT_CHANGED` and `UNIT_HEAL_ABSORB_AMOUNT_CHANGED` come for each token of the unit. INFERRED: the first comes after the start and the stop event of an own heal; the native order is UNKNOWN (answer 714, D).
- [ ] `UnitGetDetailedHealPrediction` puts the same values into a calculator. Without a healer, the part of the healer is 0.
- [ ] The calculator limits heals, damage absorbs and heal absorbs by its clamp modes. `clamped` is true when the value was above the limit.
- [ ] Heal absorb mode 0 reduces heals and heal absorbs by each other, not below 0; mode 1 keeps both.
- [ ] `A_Admin.SetIncomingHeal(unit, healer, amount)` and `A_Admin.SetUnitAbsorbs(unit, damageAbsorb, healAbsorb)` supply what the server sends. The amount 0 removes the value.

Not modelled: an absorb does not reduce damage or healing, and an aura such as Power Word: Shield supplies no absorb by itself.
