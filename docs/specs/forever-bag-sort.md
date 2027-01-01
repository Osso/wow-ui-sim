# Forever bag cleanup

The original Clean Up Bags button sorts the carried inventory through `C_Container.SortBags` (Forever 70707 `ContainerDocumentation.lua:554–556`).

## What it must do

- [ ] INFERRED (R88h145): Compact each carried bag in stable ascending item-ID order. Fill from the end instead when the existing right-to-left preference is set. Leave excluded bags and special keystone positions alone. One locked carried item refuses the whole sort with `ERR_ITEM_LOCKED`. Do not split or merge stacks.
- [ ] Keep stack counts and item metadata with the moved item. Publish `BAG_UPDATE` for each changed bag and one `BAG_UPDATE_DELAYED` after the batch.

## How it works

- `Blizzard_UIPanels_Game.toc:118–119,124` selects `Mainline/ContainerFrame.xml:360–374`, which binds the original button.

## Implementation inventory

- `crates/sim-items/src/c_api/item_spell/c_container/sort.rs` plans and applies inventory changes.

## Tests asserting this spec

- `tests/forever_bag_sort.rs` clicks the original button with two inventory layouts.

## Out of scope

- Native ordering, stack merging, and sorting items across bags.
