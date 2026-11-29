# Bag new-item flags

**VERIFIED cached Retail** and **INFERRED Forever** `Blizzard_APIDocumentationGenerated/NewItemsDocumentation.lua:11,15,31` describe ClearAll and RemoveNewItem without return values and IsNewItem returning a boolean. The selected `Blizzard_UIPanels_Game_Mainline.toc` loads the container consumer; `Mainline/ContainerFrame.lua` updates the glow and flash at Retail 1688–1719 / Forever 1878–1909 and refreshes on BAG_NEW_ITEMS_UPDATED at Retail 558–559 / Forever 611–612. R88h19 does not establish native flag/event timing.

## What it must do

- [ ] INFERRED scenario rule: pre-existing bag items are not new; arriving items from bag transfers, item-add inputs and acquisitions are new at their destination slot.
- [ ] Removing an item from its slot clears newness. Acknowledging one flag with RemoveNewItem or all flags with ClearAll does not remove inventory.
- [ ] IsNewItem returns one boolean; both mutators return zero values.
- [ ] The original container UI reflects the flags on its ordinary update path. Event dispatch timing and paid-item classification remain unknown; this contract does not invent an event schedule.

## Tests

`tests/bags.rs::original_bag_glow_tracks_arrivals_and_clears` exercises original container rendering and bag transfers.
