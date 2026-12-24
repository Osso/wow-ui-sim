# Classic pet stable window

Clients: Mists, Era, Anniversary. Wrath shares the state and numbers the current pet 0.

## State

Slot records (`A_Admin.SetStablePetInfo`, [stable-pet-info.md](stable-pet-info.md)), the bought slots and the selected slot. `A_Admin.OpenPetStable()` opens the stable master and fires `PET_STABLE_SHOW`.

| Client | Current pet | Stable slots |
|---|---|---|
| Era, Anniversary | 1 (slot 0 reads the same pet) | 2 and 3, bought one at a time |
| Mists | active slots 1 to 5 | 6 to 205 |

## Functions

| Client | Function | Contract | Pinned caller |
|---|---|---|---|
| all | `GetStablePetInfo(slot)` | `icon, name, level, family` and the talent tree (Mists) or loyalty (Era, Anniversary); nothing for an empty slot | `Cata/PetStable.lua:114`, `Classic/PetStable.lua:81` |
| all | `GetStablePetFoodTypes(slot)` | the food types of the pet's family | `Cata/PetStable.lua:252`, `Classic/PetStable.lua:103` |
| all | `PickupStablePet(slot)` | with the stable open, puts the pet on the cursor (`GetCursorInfo` is `"pet", slot`) | `Cata/PetStable.xml:84`, `Classic/PetStable.xml:47` |
| Mists | `SetPetSlot(slot, destination)` | swaps two slots, `PET_STABLE_UPDATE` | `Cata/PetStable.lua` `PetStableSlot_OnReceiveDrag` |
| Mists | `C_PlayerInfo.GetPetStableCreatureDisplayInfoID(slot)` | the record's display ID | `Cata/PetStable.lua:60` |
| Era, Anniversary | `ClickStablePet(slot)` | selects the slot, drops a held pet there (swap, `PET_STABLE_UPDATE`); nothing for a slot not bought | `Classic/PetStable.xml:42` |
| Era, Anniversary | `GetSelectedStablePet()` | the selected slot, else 0 | `Classic/PetStable.lua:54` |
| Era, Anniversary | `GetNumStableSlots()`, `C_StableInfo.GetNumStablePets()` | bought slots; pets in them | `Classic/PetStable.lua:74` |
| Era, Anniversary | `GetNextStableSlotCost()`, `BuyStableSlot()` | 500 then 50000 copper; buying takes the money and fires `PLAYER_MONEY`, `PET_STABLE_UPDATE`, else `ERR_NOT_ENOUGH_MONEY` | `Classic/PetStable.lua:71`, `PetStable.xml:352` |
| Era, Anniversary | `GetPetFoodTypes()` | the food types of the current pet record | `Classic/PetStable.lua:142` |
| Era, Anniversary | `SetPetStablePaperdoll(model)` | nothing: the 3D model is a permanent gap | `Classic/PetStable.lua:31` |

INFERRED throughout: return meanings come from the callers, the prices are the Wrath 3.3.5 table's first two, slot 0 as the current pet follows from the dismissed-pet branch at `Classic/PetStable.lua:148`.

## Not modeled

Swapping a stabled pet with the current one does not change the summoned pet (`UnitName("pet")`).

## Tests

`tests/classic_pet_stable.rs`; Wrath: `tests/wrath_world_trade/stable.rs`.
