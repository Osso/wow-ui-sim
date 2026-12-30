# Classic auction house

Clients: Wrath, Mists, Era, Anniversary. Consumer: `Blizzard_AuctionUI`.

The legacy globals read and change the shared auction lists of the simulator. They add only sort order, the last browse query and the Auctions-tab flag.

Wrath has no `C_AuctionHouse`: no file of the 3.3.5 stock cache names it (VERIFIED).

INFERRED (wowless API lists): Era and Anniversary have no `C_AuctionHouse`. Their stock money templates call it only with the key `useAuctionHouseCopperValue`, which only `Blizzard_AuctionHouseUI` sets; that addon admits `cata`, `mists` and `mainline`.

## Lists

- VERIFIED (vendor `AuctionFrame_SetSort`): the criterion that was set last is the primary one; `GetAuctionSort(list, 1)` returns it.
- INFERRED: `reverse=false` is ascending. Sorts apply to the browse list when a query runs.
- Without a query, the browse list shows every row in supplied order.
- A browse query filters by name, required level, usability, minimum quality and category, and returns pages of 50.
- Mists and Era take `filterData`; Wrath takes selector ordinals. INFERRED: Wrath trade goods and glyph subclass IDs follow the row names.
- The level column is the required level.
- The browse list and the replicate list start with Refreshing Spring Water (159) and Gnoll Casting Gloves (892). VERIFIED: both are in the Era 1.15.9 item effects. INFERRED: the icon, quality and item level come from the item table of the simulator, not from an Era export.

## Actions

The simulated server answers at once.

- Posting splits the sell stack into the requested auctions and takes a deposit.
- A bid takes money and lists the auction on the Bids tab. INFERRED: the next bid is 5% higher.
- A buyout takes money, ends the listing and mails the item. Cancelling an own auction mails the item back.
- The leading bidder needs and pays only the price minus the present bid, for a raise and for a buyout. VERIFIED on Mists for the wallet test (clean-room answer 474); INFERRED for the charge and for Wrath, Era and Anniversary.
- Too little money changes nothing and raises `UI_ERROR_MESSAGE` with `ERR_NOT_ENOUGH_MONEY`.
- `ClickAuctionSellItemButton` swaps the cursor item and the sell slot.
- With a WoW Token in the sell slot, the post button gives its GUID, the 11th value of `GetAuctionSellItemInfo`, to `C_WowTokenUI.StartTokenSell` (`Classic/Blizzard_AuctionUI.lua:2303`; not on Wrath). The simulator records the request; no auction follows.
- With an empty sell slot, `GetAuctionSellItemInfo` gives nil for name, texture and usability, quality -1 and 0 for the numbers. VERIFIED consumers: Wrath indexes `ITEM_QUALITY_COLORS[quality]`; the other clients compare `count` and multiply `price` (`Classic/Blizzard_AuctionUI.lua:1958,1970`). INFERRED: the exact values.
- INFERRED: while the Auctions tab is shown, using a bag item moves it to the sell slot.
- `CancelSell` and `CloseAuctionHouse` change nothing: no multisell stays pending and no auctioneer session is modeled.

## Deposit

VERIFIED on Mists, INFERRED on Wrath, Era and Anniversary:

- The client computes `stacks * trunc(f32(u32(count * sellPrice * 5) / 100) * minutes / step)`; durations 1, 2 and 3 are 720, 1440 and 2880 minutes.
- There is no minimum. Minimum bid and buyout do not change the deposit.
- `CalculateAuctionDeposit` returns no values. Wrath is the exception (INFERRED): its `Blizzard_AuctionUI` displays the result of `(duration, count)`.

`step` is 240 minutes. At classic expansion level 0 it is 720 (VERIFIED in the Mists code, request 96 Q3); INFERRED that Era and Anniversary use it.

## Not modeled

Other bidders, expiry, the seller's mail on a sale, the WoW Token sale and the neutral auction house (deposit rate 25).
