# Crafting order lifecycle

The simulator models local customer and host-designated crafter orders in Retail.

Forever declares the same functions and loads the same window files, but has no crafting orders: VERIFIED for build 1.60.1.70707, wago.tools has no `CraftingOrder` table (Retail 12.1.5.70783: 2067 rows), `SkillLineAbility` has none of the order abilities of the simulator, and the Forever `Camelot/Blizzard_ProfessionsFrame.xml` has no orders page.

## What it must do

- [ ] INFERRED: The customer form places orders with its supplied recipe and reagent allocation, and My Orders lists them independently; cancel changes only an eligible local customer order.
- [ ] INFERRED: Customer requests select public Created orders by skill-line ability and sort; the original form uses the results to suggest commission.
- [ ] INFERRED: Crafter requests select eligible external Created orders by profession, order type, optional ability, and favorite selection. Return a sorted flat local list and invoke the supplied callback.
- [ ] INFERRED: Claim selects a single eligible external order. Release returns it to Created. Reject changes a Created order to Rejected. Fulfill changes a Claimed, fulfillable order to Fulfilled. Each operation emits its documented response with the order ID; valid claims and releases/fulfillment emit claimed-order lifecycle events.
- [ ] INFERRED: `A_Admin.SetCraftingOrderCrafterProfession(orderID, profession)` designates a host-supplied order as external to the current customer; the record no longer appears in My Orders and cannot be canceled by that customer.

VERIFIED declaration source: Retail and Forever `Blizzard_APIDocumentationGenerated/CraftingOrderUIDocumentation.lua`, lines 52 (CancelOrder), 62 (ClaimOrder), 82 (FulfillOrder), 154 (GetCustomerOrders), 172 (GetMyOrders), 238 (ListMyOrders), 275 (PlaceNewOrder), 286 (RejectOrder), 298 (ReleaseOrder), 309 (RequestCrafterOrders), 319 (RequestCustomerOrders). GetClaimedOrder/GetCrafterOrders at 94/112. Events at 386–515. Enum values: `ProfessionConstantsDocumentation.lua:78–177`.

## Implementation inventory

- `crates/sim-items/src/c_api/c_crafting_orders.rs`: order placement and customer listing.
- `crates/sim-items/src/c_api/c_crafting_orders/customer_lifecycle.rs`: customer requests and cancellation.
- `crates/sim-items/src/c_api/c_crafting_orders/crafter_lifecycle.rs`: local crafter requests and state transitions.
- `src/c_api/crafting_reagents.rs`: typed order state.

## Tests asserting this spec

- `tests/player_requests.rs`: original customer order form, My Orders, and crafter order page/view.

## Out of scope

UNKNOWN: native server escrow, crafting completion, capacity, delay and error policy, expiration, search bucketing, NPC order rules, reputation and remote order creation. The model does not claim native server results.
