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
- [ ] No result (`nil`) stays `nil`.

- [ ] `UnitHealthMax` is public for the player, the own pet and the own vehicle while their identity
  is public, and secret for every other unit, also for a group member. VERIFIED on Retail, INFERRED
  on PTR and Forever.
- [ ] `UnitPower`, `UnitPowerMissing`, `UnitPowerPercent` and `UnitPartialPower` are secret for every
  unit, also for the player. Public are the types that the client flags never secret (VERIFIED), and
  a type that the unit does not have (stock documentation). INFERRED: the flag is 0x10000 in the
  table `PowerType`: combo points, and on Retail and PTR also runes, soul shards, holy power, chi,
  arcane charges and essence.
- [ ] `UnitPowerMax` is public for a flagged type and follows `UnitHealthMax` for the others.
  VERIFIED on Retail, INFERRED on PTR and Forever.
- [ ] `C_Secrets.ShouldUnitHealthMaxBeSecret`, `ShouldUnitPowerBeSecret`, `ShouldUnitPowerMaxBeSecret`
  and `GetPowerTypeSecrecy` give the same decisions to every caller.
- [ ] `C_Secrets.ShouldUnitSpellCastBeSecret(unit, spell)` is false for the player and the units of
  the player. INFERRED: `GetSpellCastSecrecy` is contextual for every spell; the spells that the
  client flags are not known. The simulator has only casts of the player, which are public.

## Difference from the client

The client gives a secret to every caller. The simulator gives a secure caller the plain number,
so that its own code, `A_Admin` scripts and tests can calculate with it. Stock code may read secrets
in the client, so it sees no difference except in `issecretvalue`.

## Not done

- A color from the curve of `UnitHealthPercent` is not secret.
- The `UnitHealPredictionCalculator` keeps plain numbers, so an add-on can still read health there.
