# Item levels of Retail and PTR

An item without bonus lists shows the level that the client calculates, not the level of its `ItemSparse` row. Every reader (tooltips, `C_Item.GetItemInfo`, comparison, stats) has the same level.

Code: `src/c_api/item_descriptor/{plain,scaling,bonus}.rs`, `src/items.rs`. Data: `data/item-descriptor/plain-scaling.tsv`, written by `tools/gen_plain_item_scaling.py --cache DIRECTORY`.

## Rules

- [ ] A level of an older era goes through the curve of each later row of `ItemSquishEra`. An item with era 0 is of the first era. VERIFIED: the calculation and the tables. INFERRED from public levels: the switch of the client is on. Its writer is UNKNOWN (clean-room answer 672).
- [ ] An item without bonus lists takes the scaling list (bonus type 49 or 51) of the default context 0 of its bonus tree. Of this list only the level counts. INFERRED.
- [ ] A default list that only names another list (bonus type 50) does not count. INFERRED from 10 items, for example 193540: 72, not 80.
- [ ] Of several default scaling lists, the one with the highest priority number counts. About 11,500 items have three: plain, rare (+3) and epic (+6). INFERRED from 5 items.
- [ ] The level of an item that follows the player is that for the player in tooltips of a link, and that for level 90 in the other readers.
- A link with bonus lists takes the lists of the link only, then the curve.
- A row that the host supplied keeps its level when the link has no bonus lists.

## Proof and known differences

Comparison with Wowhead on 2027-01-01: 30 of 38 items of all expansions are right. Before the change all 38 were wrong. The other eight (the reasons are suspected, not proved):

| Item | Here | Wowhead | Suspected reason |
|---|---|---|---|
| 71588, 87130 | 15 | 46, 45 | raid difficulty |
| 37715, 47500 | 15 | 34 | version for timewalking |
| 127502 | 15 | 253 | upgrade step |
| 264643 | 80 | 227 | upgrade step |
| 278882 | 250 | 318 | upgrade step |
| 218441 | 79 | 92 | default list with bonus type 43, not modeled |

Three small groups also differ: scaling config 300 (188 items: 201, Wowhead 14), 249 (86 items: 83, Wowhead 593) and 277 (63 items: 175, Wowhead 263).
