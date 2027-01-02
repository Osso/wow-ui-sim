# Tooltip comparison (lt-ff6d, R88n.6)

## Verified Retail boundary

R88n.6 (Retail 12.1.5.70688) establishes the ordinary prototype and result routes.

- Comparison items are tables. An accepted nonzero decoded item GUID takes precedence over a link, independently of inventory lookup; the GUID that a host supplied for a worn item (`A_Admin.SetEquippedItemGUID`) names that item; otherwise a hyperlink containing item: is used. Invalid required arguments raise errors. An optional finite signed-32 numeric or numeric-string item level truncates toward zero; an invalid optional value is ignored.
- CompareItem checks the descriptor, the backed GameTooltip, and optional backed Frame in that order; success returns no values. VERIFIED (native): the typed callback container exists; its native dispatch timing is UNKNOWN. VERIFIED (pinned documentation): `TooltipComparisonDocumentation.lua:63–72` declares `TOOLTIP_SHOW_ITEM_COMPARISON` as a callback event with the comparison descriptor, tooltip, and optional anchor frame. INFERRED (simulator): after validation, Retail and Forever dispatch the documented event synchronously through the existing event dispatcher; the original manager's registered callback consumes it. No direct manager call or inferred tooltip hook is installed. PTR declares the event but lacks the modeled global callback registration used by this bridge.
- GetItemComparisonInfo publishes no values on producer failure and one record on success, with method, item, and a one-based additionalItems table even when empty. Existing Enum.TooltipComparisonMethod already supplies 0/1/2/3.
- GetItemComparisonDelta checks two required descriptors, an optional paired descriptor, and optional Lua truthiness; it does not infer an equipped operand. On success it publishes one one-based table of strings, including empty; unresolved inputs return no values.

The simulator reuses ordinary object backing and available access restrictions. Arbitrary native guard states, full contextual error decoration, native stack-capacity outcomes and unsupported restricted-object cases are not claimed. Do not loosen any access check to get comparison output.

## Explicit simulator inference

Use the current SimState equipment and bag storage, existing item descriptor/catalog and item-link builders, and the existing host-supplied item tooltip stat rows keyed by effective item level. No default equipment or stat data is inserted. A syntactically recognized simulator item GUID does not imply occupancy; resolve it from the live bag slot. Broader native GUID grammar is not modeled. INFERRED (Retail audit 52): an upgraded equipped copy must preserve its owned level through the original manager’s GUID lookup. The comparison record has the hyperlink and the GUID of the worn or carried copy, the same GUID as `C_Item.GetItemGUID`. Thus the stock manager shows the state of that copy, such as Soulbound, and the change rows count the gems of its own link. INFERRED from the stock `GetComparisonItemData`, which reads the GUID before the link. The native descriptor encoding is UNKNOWN.

## Selection

VERIFIED on Retail, PTR and WoW Forever unless marked (clean room answer 392, b). Tests: `tests/tooltip_comparison_selection.rs`, `tests/tooltip_hover.rs::original_comparison_of_a_linked_item_names_the_worn_and_the_bag_item`.

- [x] Armor and accessories compare with the worn item of their slot, method `Single`. Two worn rings or trinkets: `item` is that of the higher slot, `additionalItems[1]` the other.
- [x] A hand item compares with each hand that can hold it, method `Single`: the main hand first, then the off hand.
- [x] A shown item that needs both hands and a worn main hand item that does not: `WithBothHands`, also with an empty off hand.
- [x] A worn item that needs both hands and a shown item that does not: the bag items for the other hand are the additional items, best first. The method is `WithBagMainHandItem` if the shown item can go in the off hand, else `WithBagOffHandItem`. Without such an item: `Single`. INFERRED: only bags 0-4, only items that the player can use, and the order item level, then place. A preference of the specialization is not modeled.
- [x] Bows, guns, crossbows, wands and thrown weapons compare with slot 16 on Retail and PTR, and with slot 18 on WoW Forever. A relic compares with slot 18 on WoW Forever only.
- [x] Profession tools and gear compare with the worn items of the same kind and profession, method `Single`. INFERRED: with two worn gear items, the order is that of rings.
- [ ] UNKNOWN: items with one special data field have a selection of their own.
- [ ] UNKNOWN: the numbers and the text of a combined comparison.

## Changes

- The numbers are those of `docs/specs/item-values.md`, or the rows that a host supplied. Delta is proposed minus equipped. Paired rows go to the proposed side when addPairedStats is truthy, otherwise to the equipped side, as the two-hands and bag-pair branches of the original consumer suggest (INFERRED). An unknown item gives no result; equal items give an empty table.
- Texts (answer 339, 3 d; VERIFIED on Mists, INFERRED on the other clients): damage per second with one decimal, stats with `TOOLTIP_ITEM_COMPARE_FORMAT`, sockets with their picture. The sign and the number are green or red. Wrath has no such format and uses its own font colors (INFERRED).
- Order on Retail (VERIFIED, answer 661, 15; INFERRED on PTR and Forever): damage per second, armor, resistances, stats in the order of `docs/specs/item-values.md`, sockets. On the other clients the resistances follow the stats (INFERRED).
- Sockets on Retail (INFERRED on PTR and Forever): the same format with sign, color and number, and the picture, two spaces and the name as the label. The sockets that a bonus of the link adds count. VERIFIED for a lost socket (answer 661, 15), INFERRED for a gained one. On the other clients a gained socket has the picture and the name, and a lost one has no row (INFERRED).
- Attack power and ranged attack power have no row on Retail (VERIFIED, answer 661, 15), PTR and Forever (INFERRED).
- [ ] The same answer omits the resistance stat types 51-56 in one place and lists resistances in the order in another. The simulator shows them.
- [ ] Forever: some ratings use `TOOLTIP_ITEM_COMPARE_FORMAT_PERCENTAGE` (VERIFIED, answer 661, 15; which ones is UNKNOWN).
- The two-entry cache of the client is not modeled.

## Sources and profile applicability

Original Retail SharedXMLGame TooltipComparisonManager.lua:11–20,148–165,208–260,290–292 and Mainline GameTooltip.lua:483–490. The original Retail manager test uses real GameTooltip and ShoppingTooltip frames, two catalog helms, and host-supplied stat rows, and independently rejects constant Info and Delta. VERIFIED: both Retail and Forever original `TooltipComparisonManager.lua:381–387` register `TOOLTIP_SHOW_ITEM_COMPARISON`, and `GameTooltip.lua:483–491` requests comparison. `tests/tooltip_hover.rs::original_backpack_hover_shows_selected_equipped_comparison` exercises the original bag hover and update with two reversed equipment pairs, automatic comparison disabled, and a direct original-manager control. Native callback dispatch timing, login/equipment population, and native formatting remain UNKNOWN. Matching generated TooltipComparisonDocumentation.lua declares the surface on PTR and Forever; publishing the Retail simulator adapter there is separate inference, not another native claim.
