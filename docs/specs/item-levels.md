# Item levels of Retail and PTR

An item without bonus lists shows the level that the client calculates, not the level of its `ItemSparse` row. Every reader (tooltips, `C_Item.GetItemInfo`, comparison, stats) has the same level.

Code: `crates/sim-base/src/c_api/item_descriptor/{plain,scaling,bonus,detailed}.rs`, `crates/sim-base/src/items.rs`. Data: `data/item-descriptor/70391`, written by `tools/gen_item_descriptor_data.py`.

## Rules

- [x] A level of an older era goes through the curve of each later row of `ItemSquishEra`. An item with era 0 is of the first era. VERIFIED: the calculation and the tables. INFERRED from public levels: the switch of the client is on. Its writer is UNKNOWN (clean-room answer 672).
- [x] An item without bonus lists takes no list of its bonus tree: not for a plain link, not for an item ID, and not for a link that has only a creation context. VERIFIED on Retail (clean-room answer 679b). Test: `an_item_without_bonus_lists_has_the_level_of_the_era_curve` in `plain.rs`.
- [ ] The level of an item that follows the player is that for the player in tooltips of a link, and that for level 90 in the other readers.
- A link with bonus lists takes the lists of the link only, then the curve.
- [x] The tables have each curve that a bonus list of type 11 or 13 names. Test: `a_bonus_list_gives_the_public_level_of_its_version` in `plain.rs`.
- Not modeled: the client walks the bonus tree when the first bonus list of a link is the marker 3524, and for `GetItemByID` with a creation context that is not zero (clean-room answers 679b and 679c).
- A row that the host supplied keeps its level when the link has no bonus lists.

## `C_Item.GetDetailedItemLevelInfo`

VERIFIED on Retail (clean-room answer 679). Test: `c_item_api::c_item::the_detailed_item_level_reads_the_level_and_the_bonus_lists_of_the_link`.

- [x] The first value is the level with the bonus lists of the link. The level for scaling is the one in the link, or modifier 9 when it is not zero. The level of the player does not count.
- [x] An item with a player level curve of its own has the value of that curve at the level of the link.
- [x] An item ID takes no default list.
- [x] The third value is the level of the `ItemSparse` row, before the curve of the era.
- [x] An unknown item gives no values. A missing argument, nil and a wrong type are errors.
- [x] The second value is always a boolean. Gap: the client gives true for an item whose description has both flags 0x18. No table here has these flags, so the value is always false.
- Clients other than Retail and PTR give the level of the item as the first value.

## Proof and known differences

Wowhead is no proof for a plain link: its public tooltip often shows a version with bonus lists. Comparison of 38 items of all expansions on 2027-01-01: 16 have the same level. Before the change none had it. The others are versions:

| Item | Here | Wowhead | Reason |
|---|---|---|---|
| 71588, 87130 | 15 | 46, 45 | VERIFIED: the public tooltip is the one with bonus list 9055 or 9063 ("Heroic") |
| 37715, 47500 | 15 | 34 | VERIFIED for 37715: the one with bonus list 4196 ("Heroic"). INFERRED for 47500: the same bonus tree |
| 264643, 278882 | 80, 250 | 227, 318 | VERIFIED: an upgraded version ("Adventurer 3/6", "Myth 1/6"). UNKNOWN: its bonus lists |
| 237948, 244598, 35149, 70468, 126349, 142753 | 23, 44, 14, 15, 17, 17 | 180, 201, 44, 49, 53, 62 | VERIFIED: the version with the scaling list of its bonus tree |
| 14457, 24735, 24933, 55584, 81613, 63169, 111915, 155255 | 13 to 17 | 74 or 80 | The same, with a list that follows the player |
| 127502 | 15 | 253 | INFERRED: the timewalking version, the only context of its bonus tree |
| 218441 | 79 | 92 | VERIFIED: bonus type 43 is the level in PvP, 626 before the curve. INFERRED: outside PvP it has no effect |

A bonus list of a link gives the public level of its version (11 cases in the test of `plain.rs`).
