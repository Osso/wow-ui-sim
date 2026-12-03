# Retail carried bag cleanup

Retail `ContainerDocumentation.lua:554–556` declares `C_Container.SortBags`; `Blizzard_UIPanels_Game/Mainline/ContainerFrame.xml:312–325` binds the original cleanup button.

## What it must do

- [ ] INFERRED: Cleanup compacts carried-bag items in stable item-ID order, preserving stack sizes. Respect the existing right-to-left and excluded-bag preferences and locked items.
- [ ] Changed bags emit `BAG_UPDATE` and the batch emits `BAG_UPDATE_DELAYED`.

## How it works

- [Shared cleanup behavior](forever-bag-sort.md).

## Implementation inventory

- `src/c_api/item_spell/c_container/sort.rs`: carried and bank bag sorting.

## Tests asserting this spec

- `tests/retail_visible_ui_13.rs`: original cleanup button, two distinct bag fixtures.

## Known gaps (current cycle)

- Native ordering, stack merging and completion timing are UNKNOWN pending R88h160.

## Out of scope

- Cross-bag routing and stack merging.
