# Black Market state

`C_BlackMarket` exposes supplied auction rows to the Retail, WoW Forever and Mists Blizzard Black Market UI. Its model is in [`src/c_api/c_black_market.rs`](../../src/c_api/c_black_market.rs); see the [Lua API architecture](../lua-api.md) for the API boundary.

## What it must do

- [ ] VERIFIED (clean-room answer 341, Mists 5.5.4.70631): Mists registers `C_BlackMarket` with its 8 functions in each world Lua state, and not in the login and character screens. The captured `wow_classic` list of wowless does not have it. `PLAYER_INTERACTION_MANAGER_FRAME_SHOW(27)` loads and shows the stock panel; no stock file registers `BLACK_MARKET_OPEN`.
- [ ] INFERRED (wowless API lists): Era and Anniversary have no `C_BlackMarket`. The stock panel files in their caches load on demand and nothing opens them there. Wrath has none: no file of the 3.3.5 client names it.
- [x] Show supplied listings in the original Blizzard panel.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): `GetHotItem` returns one of the current listings; the supplied `hotItemMarketID` selects that listing by its market ID.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707; Retail consumer `Blizzard_BlackMarketUI.lua:171, 228, 236-244`): the original UI carries `marketID` through its `selectedMarketID`/`auctionID` fields into `GetItemInfoByID` and `ItemPlaceBid`, so the simulator resolves those calls by `marketID` despite the native reconstruction's generic “item ID” wording.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): reject bids for missing listings, nonpositive remaining-time status, or amounts below `max(minBid, currBid + minIncrement)` without changing listing state.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): outside a market interaction, `GetNumItems`, `IsViewOnly`, and item getters return no values; `RequestItems` requires an interaction and returns no values.
- [ ] VERIFIED (clean room 359, Mists 5.5.4.70631, Retail 12.1.5.70688, Forever 1.60.1.70707; INFERRED for PTR): `A_Admin.SetBlackMarketState` opens the market with `BLACK_MARKET_OPEN`, then `PLAYER_INTERACTION_MANAGER_FRAME_SHOW(27)`. The open sends no `BLACK_MARKET_ITEM_UPDATE`.
- [ ] VERIFIED (clean room 359): `RequestItems` fires no event. The list answer comes later as `BLACK_MARKET_ITEM_UPDATE`; here at the next timer pass. A request counts only in an open market and when the clock is above the last request plus 1 (INFERRED: seconds). The first request after the open has no limit.
- [ ] Before the first answer the client has no list: the item getters give nothing and `GetNumItems` gives 0 (INFERRED). A later request keeps the old list until its answer. A list that the NPC sends by itself counts at once.
- [ ] VERIFIED (clean room 359): `Close` with an open market fires `BLACK_MARKET_CLOSE`, `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(27)`, clears the state, then fires `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(0)`. The market is still open for the handlers of the first two. A nested or repeated `Close` fires nothing.
- [ ] A second state from the same NPC is only a new list: `BLACK_MARKET_ITEM_UPDATE`. INFERRED: a changed `viewOnly` is another NPC, so the open market closes with its three events and the new one opens.
- [ ] INFERRED: compare the confirmed bid with the current wallet. An unaffordable bid does not update the listing or emit a successful result; no native insufficient-funds code is assumed.
- [x] Dispatch `BLACK_MARKET_BID_RESULT(marketID, resultCode)` for bids that reach listing validation. **INFERRED (R88em; native evidence pending):** `0` means success, `1` means below minimum, and `2` means the market ID is unknown.
- [ ] A new list with no featured listing keeps the old Hot Item card: the stock `BlackMarketFrame_UpdateHotItem` changes the card only for a featured item. The card is hidden at the next open.
- [x] Respect the supplied view-only flag by hiding the Blizzard bid controls.
- [ ] INFERRED (Forever, R88h230): bids submitted in view-only mode cannot change a listing.
- [ ] INFERRED (Forever, R88h230): bids from an already-leading player cannot change the listing, even if equal gold leaves the stock Bid control enabled. Native bid responses and any separate selection notification are UNKNOWN.
- [x] Treat index zero as invalid; it must not return the first listing.

## How it works

- The Rust API registration and supplied-state model live in [`src/c_api/c_black_market.rs`](../../src/c_api/c_black_market.rs).
- The Lua frame and row consumers live in Blizzard's `Blizzard_BlackMarketUI` addon.

## Implementation inventory

- `src/c_api/c_black_market.rs` — Retail/Forever/Mists listing model, `C_BlackMarket` methods, and `A_Admin.SetBlackMarketState`.
- `src/c_api/c_player_interaction_manager.rs` — the shared close of an interaction, with the market events and state.
- `src/c_api/mod.rs` — profile-gated module declaration.
- `src/lua_api/globals/missing_surface.rs` — profile-gated namespace registration.
- `src/lua_api/globals/admin.rs` — profile-gated setter registration.
- `crates/sim-base/src/lua_api/state/sim_state.rs` and `src/lua_api/state.rs` — per-environment state and default.

## Tests asserting this spec

- `tests/black_market_model.rs` — loads the Blizzard UI, tests a shared hot-item/listing ID, places rejected and accepted bids through `C_BlackMarket.ItemPlaceBid`, and checks the original event-driven row and hot-deal refresh, view-only controls, and index-zero behavior on Retail, Forever and Mists.
- `tests/black_market_namespace.rs` — the clients and screens that have the namespace.
- `tests/blizzard_black_market_ui_loads.rs` — the load on demand; the supplied state opens and closes the stock panel.
- `tests/black_market_events.rs` — the exact events of open, request, close and reopen.

## Known gaps (current cycle)

- [ ] INFERRED (R88em): bid-result codes and dispatch timing remain unknown; the simulator maps an expired listing to its existing market-not-found result code.

## Out of scope

- Live auction-server requests, bid settlement, and persistent auction data are not modeled; the host supplies scenario state through `A_Admin`.
