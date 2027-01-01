# Item values: damage, armor, block, resistances, stats

The tooltip shows the damage, speed, damage per second, armor, block and row resistances of an item. `$mwb`, `$owb`, `$rwb` and `$mws`, `$ows`, `$rws` in spell texts read the same values. The function is `item_values(id, item, level)` in `crates/sim-base/src/item_values.rs`; the level is that of the owned item.

VERIFIED and INFERRED name the clean room answers 366, 369 and 379 to 381. Where no client is named, the fact is for Retail, Mists and Forever. PTR follows Retail (INFERRED).

## Data

- `tools/gen_item_values.py` writes `crates/sim-data-profile/data/item_values_<client>.bin` from wago.tools exports; provenance is beside the files. The program contains only the file of its client, and nothing is decoded at start. Era and Anniversary read one file.
- Retail uses 12.1.5.70783, the build of its item table. VERIFIED: all columns that the generator reads give the same values in 70448; only `Flags_1` of 251903 differs, in a bit that is not used.
- Wrath uses 3.4.3.54261, and its item table 53788. VERIFIED: all columns that the generator reads are equal.

## Source

- Era, Anniversary and Wrath: the finished numbers of the item row (INFERRED from the older branch of the Mists code).
- Mists: the tables by item level (VERIFIED code; that its servers select them is INFERRED). Example: 647 shows 112 - 168; its row has 36 to 55. The resistances are those of the row.
- Retail, PTR and Forever: the tables. They have no row numbers.

## Row

- All calculation is in single precision. `QualityModifier` is added to the damage per second of the first damage, which is then at least 1. The way back is a division by k = 1000 / delay (VERIFIED, answer 379), not the product of the tables. The product would show other numbers for Era 18842, 21407 and 216884 and Wrath 18842 and 25836. The result is not rounded.
- Shown minimum: cut. Shown maximum: 0.99995 is added, then cut. Damage per second: the average of the shown numbers of all damages x 999.99994 / delay, with one decimal; a delay of 0 gives 0.
- Each damage has the school of its place in `Item.DamageType_N`. Damages after the first shown one use the `PLUS_` strings.
- Wowhead rounds to the nearest number, so a difference of 1 is possible. Example: 17103 is 63 - 140 and 42.3 here, 64 - 140 and 42.5 there.
- Known difference: players reported (classic-era-bugs, issue 41) that live Era shows the school only for two Nature weapons. The state in 1.15.9 is UNKNOWN. We follow the table and the Mists code.
- Armor (VERIFIED for the row code of Mists, INFERRED for the three clients; answer 381): each item class shows it if it is above 0, also the weapons with armor (52 on Era). Class 4 adds its `QualityModifier`, without decimals, before that test, and a positive modifier makes the line green (`FRIENDLY_STATUS_COLOR`). Examples: 1717 has 218 + 60; 11669 has 0 + 50; 6725 has 776 - 1 and stays white.

## Tables

- Average = damage per second x delay / 1000; the limits are `average x (1 - variance / 2)`, cut, and `average x (1 + variance / 2) + 0.5`, cut, each at least 1. Then the modifier: k = 1000 / delay; v = k x limit + modifier, at least 1; result = v x (1 / k), at least 1 (VERIFIED, answer 381).
- The slot, the subclass and the caster flag (`Flags_1` 0x200) select the table (answer 369, A4). A weapon without a table has a damage of 1; VERIFIED for thrown weapons of Mists and Retail.
- Quality 7 reads the column of quality 3. A level above the table reads the last row.
- Forever: `Flags_4` 0x100 takes a third of the one-hand value away. Ammunition has its own table, without the delay.
- Shown maximum: the rule of the row (VERIFIED, answer 381). It is not a true ceil: Forever 19019 has 115.00001 and shows 115.
- Damage per second: Mists as in the row. Retail and Forever divide the numbers before the display rounding and group from 1,000.
- Armor: shields have their own table. Other armor is level x quality x slot, rounded once. It needs class 4, material 1 to 4 and an armor slot.
- Block: Retail 2.5 x armor, cut. Forever: a curve by quality and level. Mists has no line. Era, Anniversary and Wrath have no known source, so there is no line.

## Lines

- [ ] The slot line has the slot on the left (the global string `INVTYPE_...`) and the armor or weapon type on the right, for example "Two-Hand" and "Mace". The right side is empty when bit 0x1 of `ItemSubClass.DisplayFlags` hides the subclass in the table of the client (Miscellaneous, Cosmetic; warglaives except on Retail and PTR) and for a cloak (clean room answer 544). An item without a slot, such as a mount, shows its type alone on the left. The slot of an off-hand weapon is red without Dual Wield, unless bit 0x80000 of `ItemSparse.Flags_2` is set (answer 553). INFERRED: ammunition has its item class "Projectile" on the left. Known gap: the type is not red for a missing proficiency, because no model of proficiencies exists.
- [ ] Retail: a mount has the line `MOUNT_ABILITY_TYPE_FORMAT` in the place of the slot line, for example "Flying Mount", with type 0 and `TOY_LINK_COLOR`. Bits 0x3 of its `MountType` give the category: 1 and 3 flying, 2 aquatic, 0 or a missing row ground (VERIFIED, answer 553, B). INFERRED: PTR is the same. The other clients show only the type.
- Damage and speed, further damages, damage per second, armor and block follow the slot line. Resistances follow the stats. All have type 0 and the highlight color, except the green armor of a row. Numbers are grouped, except the damage per second of Mists.
- A damage of 0 to 0 has no line. Speed and damage per second are only for class 2. Class 6 uses the `AMMO_` strings with the average of the shown limits, with one decimal if it is not whole (VERIFIED, answer 381).
- Resistances: Arcane, Fire, Nature, Frost, Shadow; only above 0. The client also skips one that is a stat of the item; VERIFIED: no item of Mists, Era or Wrath has both.

## Stats

`item_stats(id, item, level)` in `crates/sim-items/src/item_values/stats.rs`. The same numbers are in the tooltip, in `GetItemStats` and in the comparison of items.

- Era, Anniversary and Wrath: the amounts of the row. Mists: the amounts of the row at the item level of the row, else calculated. Retail, PTR and Forever: calculated; stat types 22 and 23 give the allocation itself (VERIFIED, answer 369, 5).
- Calculation (INFERRED, from SimulationCraft; VERIFIED on Retail and Forever, answer 661, 13: the factor comes before the last rounding): `floor((allocation x budget / 10000 - cost) x factor + 0.5)`. The budget is the `RandPropPoints` column of the quality and the slot group. The cost is the socket share x the socket cost of the level, rounded to the even number. Ratings and stamina have a factor on Retail, PTR and Forever. VERIFIED with data: 49,520 of 49,713 row amounts of Mists from item level 400. VERIFIED against Wowhead on 2026-12-31: Retail 206448 at level 77 has 17 Strength, 26 Stamina, 22 Haste and 13 Critical Strike.
- The bonus lists of a Retail or PTR link add allocations (type 2) and sockets (type 6, INFERRED: a count and a socket type).
- Order of the lines on Retail and Forever (VERIFIED, answer 661, 11; INFERRED on PTR): the walk in `crates/sim-items/src/item_values/stats/order.rs`. Retail starts with Strength, Agility, Intellect, Stamina and has Spirit as a green line near the end; Forever starts with Strength, Agility, Stamina, Intellect, Spirit. Resistances stand inside the walk. On the other clients (INFERRED): the white stats by type, then the green ones in the order of the row, then resistances.
- Lines (INFERRED): five equal resistances are one line. On Retail and PTR a primary stat that the specialization does not use is grey, and a stat of two or three attributes has the name of the used one. Era, Anniversary and Wrath show the stats from type 12 as green "Equip:" lines before the item effects.
- Stats that a host supplies replace those of the client.
- [x] Retail and PTR: profession tools and accessories (inventory types 29 and 30) have the budget of `ProfessionPropPoints`, and no factor (VERIFIED on Retail, answer 661, 14; INFERRED on PTR). VERIFIED against Wowhead on 2027-01-01: the accessories 237948 and 244630.
- [x] Retail and PTR: the other primary stats of the item follow at the end in grey, with filters by class and binding (VERIFIED, answer 661, 11). INFERRED: a bound item keeps those that a specialization of the class uses, or all if the class uses none.
- Retail: types 22 and 23 have the colors `DISABLED_FONT_COLOR` and `NORMAL_FONT_COLOR` (VERIFIED, answer 661, 11). Not modeled: no item of Retail, PTR or Forever has them.
- [x] Forever: the stats after the attributes are green "Equip:" sentences of the `TOOLTIP_ITEM_STAT_` strings, behind the resistances. Seven ratings are in percent, with the numbers of `CombatRatings`. Healing and spell damage have one sentence (VERIFIED, answer 661, 11). INFERRED: the choice of the sentence. VERIFIED against Wowhead on 2027-01-01: 20 items. "Armor" and "to All Resistances" are white lines.
- [x] Forever: these seven ratings have a percent row in the comparison of items (VERIFIED for some ratings, answer 661, 15; INFERRED: which ones, and one decimal).
- A stat can be negative, for example "-3 Stamina" on 2944 of Forever.
- [ ] Retail and PTR: items of older expansions have the lower item level that the client shows, for example 72 and not 382 on 193540 (Wowhead, 2027-01-01). Their stats follow that level.
- Mists: heirlooms (`ScalingStatDistribution`, `ScalingStatValues`, answer 661) are not modeled.
- [x] `GetItemStats(itemLink[, statTable])` on the older clients fills the supplied table, does not clear it, and returns it (VERIFIED on Mists, INFERRED on the others). Another type gives the usage error. Retail and Forever return no value for an unknown item (VERIFIED), the others nil (INFERRED).

## Not covered

- Green armor of Mists, heirlooms by `ScalingStatValues` on Mists, the runtime flag of Forever that lowers the damage (bit 18), and the block of the classic row clients.
