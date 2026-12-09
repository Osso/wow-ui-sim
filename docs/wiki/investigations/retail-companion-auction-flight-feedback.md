# Retail companion, auction, and flight feedback

Audit 46 traced five original Retail UI failures to simulator producers rather than widget layout. R88h231 establishes the consumer contracts, not native server outcomes.

## Auction and mail

- VERIFIED: `Blizzard_AuctionHouseUI/Shared/Blizzard_AuctionHouseFrame.lua:10–31` calls `PlaceBid` before `Blizzard_StaticPopup/StaticPopup.lua:973–1010` installs the listener. Any `AUCTION_HOUSE_SHOW_ERROR` ends the pending popup; successful completion must match its auction ID. INFERRED: queue the declared `NotEnoughMoney` for a wallet refusal and keep the listing, balance and inbox unchanged. The popup's error listener does not read the return from `PlaceBid`.
- VERIFIED: `Blizzard_MailFrame/MailFrame.lua:545–582` reads `isInvoice` from result 5 and the invoice's paid amount and count from results 4 and 11. The native buyer getter has 12 results and the rejected-row path has seven (R88h231). INFERRED: a locally won item has a buyer invoice without a disclosed seller or scheduled ETA.

## Companions and flights

- VERIFIED: `Blizzard_Collections/Shared/Blizzard_PetCollection.xml:1587–1605` submits the same GUID for Summon and Dismiss, and the shared Lua `:271–276,315–327` refreshes the label on `COMPANION_UPDATE`. INFERRED: repeating the owned active GUID from the Journal clears it. The original secured action click activates a placed GUID through the same state transition; the native repeat policy is UNKNOWN.
- VERIFIED: `Blizzard_FlightMap/FM_FlightPathDataProvider.lua:233–250` submits the reachable slot and uses the slot fare on hover; `Blizzard_UIErrorsFrame/Mainline/UIErrorsFrame.lua:20–22,146–148` consumes a code and text from `UI_ERROR_MESSAGE`. INFERRED: notify for an unaffordable selection using the published taxi error key. Native trigger, payload and deferred settlement refusal feedback are UNKNOWN.

## Sources

- [Retail UI route and proof policy](consumer-selection-and-red-proof.md)
- [Buyout and invoice contract](../../specs/auction-item-buyout.md)
- [Shared taxi departure and Retail refusal](../../specs/forever-taxi-travel.md)
- [Original consumers and test fixtures](../../../tests/ui_fix_65.rs)
