# Classic pet stable info

Clients: Mists, Era, Anniversary. Wrath has the whole stable window.

- `GetStablePetInfo(slot)` returns `icon, name, level, family` and a fifth value of the slot record: the talent tree on Mists (`Cata/PetStable.lua:114`), the loyalty text on Era and Anniversary (`Classic/PetStable.lua:81`). An empty or unsupplied slot returns nothing.
- `A_Admin.SetStablePetInfo(slot, record)` supplies it ([stable-pet-info.md](stable-pet-info.md)). Era and Anniversary records also carry `loyaltyName`. The current pet is slot 0 there and slot 1 on Mists.
- INFERRED: the fifth-value meanings come from the Lua variable names at the callers.

Test: `tests/classic_pet_stable_info.rs`.

## Not modeled

The other globals of these windows: `GetSelectedStablePet`, `ClickStablePet`, `GetNumStableSlots`, `GetStablePetFoodTypes`, `PickupStablePet`, `BuyStableSlot`, `GetNextStableSlotCost`. The windows do not finish an update without them.
