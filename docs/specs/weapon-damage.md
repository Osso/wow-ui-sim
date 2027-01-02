# Weapon damage of the player

`UnitDamage`, `UnitRangedDamage` and the values `$mw`, `$ow` and `$rw` of spell texts read one model:
`crates/sim-base/src/weapon_damage.rs`.

- [ ] Each hand has the damage of its own weapon at the level of the owned item, from the
  [item values](item-values.md).
- [ ] The attack power adds `power / N * delay of the weapon`. `N` is `ATTACK_POWER_MAGIC_NUMBER` of the paper
  doll of the client: 3.5 on Retail and PTR, 14 on the others. Forever loads
  `Camelot/PaperDollFrameStats.lua` last, which sets 14. INFERRED: the server uses the number that the
  tooltip of the attack power shows.
- [ ] The off hand has half of its weapon damage and the attack power of the off hand, which is already half
  (INFERRED: the known rule of the game; talents that change it are not modelled).
- [ ] The off hand without a weapon, for example with a shield, has 0 (INFERRED).
- [ ] The main hand and the ranged slot without a weapon have 1 to 2 with a delay of 2 seconds, plus the attack
  power (INFERRED). An item that the client does not know counts the same.
- [ ] The first result of `UnitRangedDamage` is the delay of the ranged weapon. On the modern clients a bow or a
  gun is in the slot of the main hand.
- [ ] A bow, a gun, a wand or a thrown weapon in the slot of the main hand gives `UnitDamage` and `$mw` the damage
  without a weapon; `UnitRangedDamage` has its damage. VERIFIED (answer 553, C): `UnitDamage` reads only the
  finished fields of the two hands, never the ranged ones. INFERRED: the value of these fields with such a weapon.
- [ ] A spell text rounds the minimum down and the maximum up, with at least 1 (VERIFIED, answer 366, a).
- [ ] The pet has the damage of the player without an off hand. The damage of the other units is invented from
  their level.

- [ ] `UnitAttackSpeed` has the delay of the weapon of each hand, divided by 1 + haste (INFERRED).

Not modelled: haste in the other values, versatility and damage bonuses.
