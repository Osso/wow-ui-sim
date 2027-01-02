# Item levels of Retail and PTR

An item without bonus lists shows the level that the client calculates, not the level of its `ItemSparse` row. Every reader (tooltips, `C_Item.GetItemInfo`, comparison, stats) has the same level.

Code: `src/c_api/item_descriptor/{plain,scaling,bonus,detailed}.rs`, `src/items.rs`. Data: `data/item-descriptor/plain-scaling.tsv`, written by `tools/gen_plain_item_scaling.py --cache DIRECTORY`.

## Rules

- [ ] A level of an older era goes through the curve of each later row of `ItemSquishEra`. An item with era 0 is of the first era. VERIFIED: the calculation and the tables. INFERRED from public levels: the switch of the client is on. Its writer is UNKNOWN (clean-room answer 672).
- [ ] An item without bonus lists takes the scaling list (bonus type 49 or 51) of the default context 0 of its bonus tree. Of this list only the level counts. INFERRED.
- [ ] A default list that only names another list (bonus type 50) does not count. INFERRED from 10 items, for example 193540: 72, not 80.
- [ ] Of several default scaling lists, the one with the highest priority number counts. About 11,500 items have three: plain, rare (+3) and epic (+6). INFERRED from 5 items.
- [ ] The level of an item that follows the player is that for the player in tooltips of a link, and that for level 90 in the other readers.
- A link with bonus lists takes the lists of the link only, then the curve.
- A row that the host supplied keeps its level when the link has no bonus lists.

## `C_Item.GetDetailedItemLevelInfo`

VERIFIED on Retail (clean-room answer 679). Test: `c_item_api::c_item::the_detailed_item_level_reads_the_level_and_the_bonus_lists_of_the_link`.

- [ ] The first value is the level with the bonus lists of the link. The level for scaling is the one in the link, or modifier 9 when it is not zero. The level of the player does not count.
- [ ] An item with a player level curve of its own has the value of that curve at the level of the link.
- [ ] An item ID takes no default list.
- [ ] The third value is the level of the `ItemSparse` row, before the curve of the era.
- [ ] An unknown item gives no values. A missing argument, nil and a wrong type are errors.
- [ ] The second value is always a boolean. Gap: the client gives true for an item whose description has both flags 0x18. No table here has these flags, so the value is always false.
- Clients other than Retail and PTR give the level of the item as the first value.

## Proof and known differences

Comparison with Wowhead on 2027-01-01: 30 of 38 items of all expansions have the same level. Before the change none had it. The other eight are no proof of a fault, because the public tooltip shows another version of the item:

| Item | Here | Wowhead | Reason |
|---|---|---|---|
| 71588, 87130 | 15 | 46, 45 | VERIFIED: the public tooltip is the one with bonus list 9055 or 9063 ("Heroic") |
| 37715, 47500 | 15 | 34 | VERIFIED for 37715: the one with bonus list 4196 ("Heroic"). INFERRED for 47500: the same bonus tree |
| 264643, 278882 | 80, 250 | 227, 318 | VERIFIED: an upgraded version ("Adventurer 3/6", "Myth 1/6"). UNKNOWN: its bonus lists |
| 127502 | 15 | 253 | INFERRED: the timewalking version, the only context of its bonus tree |
| 218441 | 79 | 92 | VERIFIED: bonus type 43 is the level in PvP, 626 before the curve. INFERRED: outside PvP it has no effect |

A bonus list of a link gives the public level of its version (11 cases in the test of `plain.rs`).

Three groups of default lists also differ:

- Config 277 (63 items: 175, Wowhead 263): the PvP level of type 43.
- Config 249 (86 items: 83, Wowhead 593): INFERRED: Wowhead shows the level before the squish of patch 12.0.0. The table "Stat squish" of Warcraft Wiki gives 86 to 170 for 623 to 730.
- Config 300 (188 items: 201, Wowhead 14): with the default list 1723 Wowhead also shows 201. UNKNOWN: whether the client applies this list to a link without bonus lists.
