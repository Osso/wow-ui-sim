# Retail carried bag cleanup

Retail `ContainerDocumentation.lua:554–556` declares `C_Container.SortBags`; `Blizzard_UIPanels_Game/Mainline/ContainerFrame.xml:312–325` binds the original cleanup button.

## What it must do

- [x] INFERRED: Cleanup compacts carried-bag items in stable item-ID order, preserving stack sizes.
- [ ] Respect the existing right-to-left and excluded-bag preferences.
- [ ] VERIFIED (clean room 270, Retail 70688): one locked carried item refuses the whole sort with `ERR_ITEM_LOCKED`.
- [ ] Changed bags emit `BAG_UPDATE` and the batch emits `BAG_UPDATE_DELAYED`.

## How it works

- [Shared cleanup behavior](forever-bag-sort.md).

## Implementation inventory

- `crates/sim-items/src/c_api/item_spell/c_container/sort.rs`: carried and bank bag sorting.

## Tests asserting this spec

- `tests/retail_visible_ui_13.rs`: original cleanup button, two distinct bag fixtures.
- `tests/item_interaction_pending.rs`: refusal with a locked item.

## Known gaps (current cycle)

- VERIFIED (R88h160): no arguments, no return values; original button ignores the result. Native restrictions, ordering, merges, reagent routing and completion timing remain UNKNOWN. The shared carried-sort plan is a simulator policy, not a copy of native bank-sort semantics.

## Out of scope

- Cross-bag routing and stack merging.
