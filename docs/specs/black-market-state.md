# Black Market state

`C_BlackMarket` exposes supplied auction rows to the Retail, WoW Forever and Mists Blizzard Black Market UI. Its model is in [`src/c_api/c_black_market.rs`](../../src/c_api/c_black_market.rs); see the [Lua API architecture](../lua-api.md) for the API boundary.

## What it must do

- [ ] VERIFIED (clean-room answer 341, Mists 5.5.4.70631): Mists registers `C_BlackMarket` with its 8 functions in each world Lua state, and not in the login and character screens. The captured `wow_classic` list of wowless does not have it. `BLACK_MARKET_OPEN` loads and shows the stock panel.
- [ ] INFERRED (wowless API lists): Era and Anniversary have no `C_BlackMarket`. The stock panel files in their caches load on demand and nothing opens them there. Wrath has none: no file of the 3.3.5 client names it.
- [x] Show supplied listings in the original Blizzard panel.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): `GetHotItem` returns one of the current listings; the supplied `hotItemMarketID` selects that listing by its market ID.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707; Retail consumer `Blizzard_BlackMarketUI.lua:171, 228, 236-244`): the original UI carries `marketID` through its `selectedMarketID`/`auctionID` fields into `GetItemInfoByID` and `ItemPlaceBid`, so the simulator resolves those calls by `marketID` despite the native reconstruction's generic “item ID” wording.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): reject bids for missing listings, nonpositive remaining-time status, or amounts below `max(minBid, currBid + minIncrement)` without changing listing state.
- [x] INFERRED (R88em, Retail 12.1.5.70688 and Forever 1.60.1.70707): outside a market interaction, `GetNumItems`, `IsViewOnly`, and item getters return no values; `RequestItems` requires an interaction and returns no values.
- [x] INFERRED (R88em): `A_Admin.SetBlackMarketState` simulates `BLACK_MARKET_OPEN` and starts the interaction, which remains open until `Close`.
- [ ] INFERRED: compare the confirmed bid with the current wallet. An unaffordable bid does not update the listing or emit a successful result; no native insufficient-funds code is assumed.
- [x] Dispatch `BLACK_MARKET_BID_RESULT(marketID, resultCode)` for bids that reach listing validation. **INFERRED (R88em; native evidence pending):** `0` means success, `1` means below minimum, and `2` means the market ID is unknown.
- [ ] INFERRED: a replacement snapshot with no featured listing clears the old Hot Item card and keeps the Black Market browse surface open.
- [x] Respect the supplied view-only flag by hiding the Blizzard bid controls.
- [ ] INFERRED (Forever, R88h230): replacing a visible snapshot with a different view-only flag restarts the interaction so the original controls reflect the new mode. Bids submitted in view-only mode cannot change a listing.
- [ ] INFERRED (Forever, R88h230): bids from an already-leading player cannot change the listing, even if equal gold leaves the stock Bid control enabled. Native bid responses and any separate selection notification are UNKNOWN.
- [x] Treat index zero as invalid; it must not return the first listing.

## How it works

- The Rust API registration and supplied-state model live in [`src/c_api/c_black_market.rs`](../../src/c_api/c_black_market.rs).
- The Lua frame and row consumers live in Blizzard's `Blizzard_BlackMarketUI` addon.

## Implementation inventory

- `src/c_api/c_black_market.rs` — Retail/Forever/Mists listing model, `C_BlackMarket` methods, and `A_Admin.SetBlackMarketState`.
- `src/c_api/mod.rs` — profile-gated module declaration.
- `src/lua_api/globals/missing_surface.rs` — profile-gated namespace registration.
- `src/lua_api/globals/admin.rs` — profile-gated setter registration.
- `src/lua_api/state/sim_state.rs` and `src/lua_api/state.rs` — per-environment state and default.

## Tests asserting this spec

- `tests/black_market_model.rs` — loads the Blizzard UI, tests a shared hot-item/listing ID, places rejected and accepted bids through `C_BlackMarket.ItemPlaceBid`, and checks the original event-driven row and hot-deal refresh, view-only controls, and index-zero behavior on Retail, Forever and Mists.
- `tests/black_market_namespace.rs` — the clients and screens that have the namespace.
- `tests/blizzard_black_market_ui_loads.rs` — the load on demand; on Mists through the stock `BLACK_MARKET_OPEN` handler.

## Known gaps (current cycle)

- [ ] INFERRED (R88em): bid-result codes and dispatch timing remain unknown; the simulator maps an expired listing to its existing market-not-found result code.

## Out of scope

- Live auction-server requests, bid settlement, and persistent auction data are not modeled; the host supplies scenario state through `A_Admin`.
