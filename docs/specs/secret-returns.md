# Health and power for add-ons

Retail, PTR and Forever (from 12.0.5) mark some functions with `SecretReturns` in
`Blizzard_APIDocumentationGenerated`. Their results are secret at any time, also outside a
restriction and also for `player`. See [unit-token-identity-secrecy.md](unit-token-identity-secrecy.md)
for results that depend on a restriction.

## What it must do

- [ ] `UnitHealth`, `UnitHealthMissing`, `UnitHealthPercent`, `UnitPercentHealthFromGUID`,
  `UnitGetIncomingHeals`, `UnitGetTotalAbsorbs` and `UnitGetTotalHealAbsorbs` give a secret number
  to a caller that may not read secrets (an add-on). VERIFIED for `UnitHealth` in the three clients
  (clean-room answer 644); the others by the documentation of the three clients.
- [ ] An add-on cannot calculate with the number or compare it. It can give the number to a widget:
  see [secret-display-inputs.md](secret-display-inputs.md).
- [ ] The same is true for `UnitInRange` (both results), `GetRaidTargetIndex`, `GetArenaOpponentSpec`,
  `ClosestUnitPosition`, `ClosestGameObjectPosition`, `C_CombatText.GetCurrentEventInfo` and
  `C_SpellDiminish.ShouldTrackSpellDiminishCategory`, by the documentation of the three clients.
- [ ] After `UnitGetDetailedHealPrediction`, a `UnitHealPredictionCalculator` gives secret numbers to
  add-ons, except for its modes and `HasSecretValues()`, which is then true for every caller. INFERRED
  from the documentation: only `SetToDefaults` clears the mark. Values that an add-on sets itself stay
  public.
- [ ] The object of `UnitCastingDuration` has secret timing for an add-on, see
  [duration-core.md](duration-core.md). The channel functions have no such rule in the documentation.
- [ ] A color from the curve of `UnitHealthPercent` or `UnitPowerPercent` has secret channels. INFERRED.
- [ ] `GetComboPoints`, `GetUnitChargedPowerPoints` and `UNIT_POWER_POINT_CHARGE` give plain values: combo
  points have the flag `NEVER_SECRET`. INFERRED for the charged points: that they use this power type.
- [ ] No result (`nil`) stays `nil`.
- [ ] `UnitHealthMax` is public for the player, the own pet and the own vehicle while their identity
  is public, and secret for every other unit, also for a group member. VERIFIED on Retail, INFERRED
  on PTR and Forever.
- [ ] `UnitPower`, `UnitPowerMissing`, `UnitPowerPercent` and `UnitPartialPower` are secret for every
  unit, also for the player. Public are the types that the client flags never secret (VERIFIED), and
  a type that the unit does not have (stock documentation). The flag is 0x10000 in the
  table `PowerType` (VERIFIED: `NEVER_SECRET` in `PowerTypeFlags.dbdf` of WoWDBDefs): combo points, and on Retail and PTR also runes, soul shards, holy power, chi,
  arcane charges and essence.
- [ ] `UnitPowerMax` is public for a flagged type and follows `UnitHealthMax` for the others.
  VERIFIED on Retail, INFERRED on PTR and Forever.
- [ ] `C_Secrets.ShouldUnitHealthMaxBeSecret`, `ShouldUnitPowerBeSecret`, `ShouldUnitPowerMaxBeSecret`
  and `GetPowerTypeSecrecy` give the same decisions to every caller.
- [ ] `C_Secrets.ShouldUnitSpellCastBeSecret(unit, spell)` is false for the player and the units of
  the player. A spell that the client flags takes priority, see [secret casts and auras](spell-secrecy.md).
  The simulator has only casts of the player.

## Difference from the client

The client gives a secret to every caller. The simulator gives a secure caller the plain number,
so that its own code, `A_Admin` scripts and tests can calculate with it. Stock code may read secrets
in the client, so it sees no difference except in `issecretvalue`.

## Not done

