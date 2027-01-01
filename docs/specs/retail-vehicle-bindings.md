# Vehicle seats and vehicle bindings

The selected Retail `Bindings_Standard.xml` controls vehicle seat changes and pitch. See [consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md#retail-vehicle-walk-and-hostile-player-bindings) for the original routes.

## What it must do

- [ ] `VehicleNextSeat` and `VehiclePrevSeat` use the outcome supplied for that direction on the current virtual seat. A valid outcome moves the player and refreshes the original seat diagram. A missing outcome leaves the seat unchanged. VERIFIED (R88h229, Retail 70688): the native wrappers submit opposite directions, not destination IDs.
- [ ] `A_Admin.EnterVehicle` accepts optional one-based `nextSeat` and `previousSeat` on each `seats` row. The indicator layout is separate from that input. VERIFIED (R88h229, 70688 and 70783 tables): indicator 227 uses virtual seats 1 and 4; the diagram button uses its row's virtual seat, not its ordinal.
- [ ] When `hasPitch` is true, `A_Admin.EnterVehicle` can supply a `pitch` table with `flags`, `radians`, `minRadians`, `maxRadians`, and `radiansPerSecond`. The bounds come from the supplied Vehicle row if flags mask 64 is set; otherwise a present row uses float32 ±π/2 (VERIFIED, R88h229 70688). Without a supplied pitch table the simulator has no angle to update.
- [ ] `VehicleAimIncrement`/`VehicleAimDecrement` add the signed float32 step and clamp the result. The default step is float32 `0.1` (VERIFIED, R88h229 70688); interpreting the step as radians is INFERRED. The relative change is not a fraction of the range.
- [ ] Mists, Era and Anniversary have the same seats, seat bindings and pitch (VERIFIED names: both classic captures; INFERRED: the behavior is the one measured on Retail). `PlayerVehicleHasComboPoints` is not there. On Mists the stock seat indicator changes the seat at a left click and ejects a passenger through its right-click menu.
- [ ] Wrath has the same seats and pitch. `UNIT_ENTERED_VEHICLE` has its own order there: unit, vehicle frame, skin, control seat, GUID, indicator. VERIFIED by the stock handlers: 1, 2, 3 and 6; INFERRED: 4 and 5. `VehicleAimRequestNormAngle(0..1)` sets the angle between the limits.
- [ ] `IsVehicleAimAngleAdjustable` is true for a vehicle with a supplied pitch (INFERRED). Wrath gives 1 or nil, because the stock `VehicleMenuBar.lua:630` calculates with the value. Era and Anniversary do not have it.
- [ ] VERIFIED (answer 458): on Mists an addon that calls a hold function (`VehicleAimUpStart` and the other three) gets `ADDON_ACTION_FORBIDDEN`. On Era and Anniversary it does not (wowless lists).
- [ ] Forever has the same pitch model and the same six aim functions. INFERRED: the measurements are from Retail.
- [ ] Press/release affect only the named held direction (VERIFIED separate input bits, R88h229 70688). They change the held input outside a vehicle too (VERIFIED, clean-room answer 458); a vehicle that the player enters then moves its pitch. The simulator advances angle using the supplied elapsed time and hold rate, and sends `VEHICLE_ANGLE_UPDATE` with normalized position then radians when the value changes. Event fields are VERIFIED in 70783 `UnitDocumentation.lua:4783–4791`; linear normalization and event trigger are simulator policy.

## How it works

- [Original tool routes and evidence](../wiki/investigations/consumer-selection-and-red-proof.md#retail-vehicle-walk-and-hostile-player-bindings).

## Implementation inventory

- `src/lua_api/globals/real/vehicle_seats.rs` — per-seat outcomes, switching, and notification.
- `crates/sim-combat/src/lua_api/globals/real/vehicle_seats/inputs.rs` — validate and install the supplied vehicle.
- `src/lua_api/globals/real/vehicle_seats/pitch.rs` — signed aim steps and held inputs.
- `src/lua_api/on_update.rs` — advance vehicle pitch with the simulator tick.

## Tests asserting this spec

- `tests/vehicle_seat_indicator_consumer.rs` — the seat indicator (Retail, Forever, Mists).
- `tests/wrath_key_bindings.rs` — the Wrath vehicle bar, seat diagram and pitch slider.
- `tests/api_gaps_81_bindings.rs` — eight exact, original vehicle binding cases with distinct inputs, plus the diagram-button control.

## Known gaps (current cycle)

- [ ] Native seat eligibility, ordering/wrapping, and request/response timing are UNKNOWN. The simulator does not generate a seat cycling order.
- [ ] Native seat pitch permission, slew rate, simultaneous-key behavior, missing-row behavior, and event trigger timing are UNKNOWN. Native instruction measurements apply to 70688, not automatically to 70783.

## Out of scope

- 3D vehicle physics, projectile power, and absolute-angle requests.
