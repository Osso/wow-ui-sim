# Classic pet stable window

Clients: Mists, Era, Anniversary. Wrath shares the state and numbers the current pet 0.

Authority: clean-room answer 197 (`cleanroom-197.md`, Mists 5.5.4.70631): VERIFIED for Mists, INFERRED for Era and Anniversary, whose stock Lua wins where it differs. Wrath keeps what its stock Lua reads: nothing for an empty slot, `ClickStablePet` 1.

## State

Slot records (`A_Admin.SetStablePetInfo`, [stable-pet-info.md](stable-pet-info.md)), the bought slots and the selected slot. `A_Admin.OpenPetStable()` opens the stable master and fires `PET_STABLE_SHOW`.

| Client | Current pet | Stable slots |
|---|---|---|
| Era, Anniversary | 1 (slot 0 reads the same pet) | 2 and 3, bought one at a time |
| Mists | active slots 1 to 5 | 6 to 205 |

## Functions

A slot argument that is not a number raises a usage error. An index below 1 reads the current pet (INFERRED for the pet the native lookup picks). `A_Admin.SetStablePetInfo` and `ClearStablePetInfo` reject slot 0 outside Wrath, because no reader would see that record.

| Client | Function | Contract | Pinned caller |
|---|---|---|---|
| all | `GetStablePetInfo(slot)` | `icon, name, level, family` and the talent tree (Mists) or loyalty (Era, Anniversary), a string or nil; empty slot: `nil, nil, 0, nil, nil` | `Cata/PetStable.lua:114`, `Classic/PetStable.lua:81` |
| all | `GetStablePetFoodTypes(slot)` | one string per food of the pet's family; none: no values | `Cata/PetStable.lua:252`, `Classic/PetStable.lua:103` |
| all | `PickupStablePet(slot)` | no values; with the stable open, puts the pet on the cursor (`GetCursorInfo` is `"pet", slot`) | `Cata/PetStable.xml:84`, `Classic/PetStable.xml:47` |
| all | `ClickStablePet(slot)` | without a held pet: true, selects the pet; 0 or an empty slot selects none. Held pet on its own slot: one nil, selection unchanged. On another slot: moves it, selects the held pet, true also when the move is refused | `Classic/PetStable.xml:42` |
| all | `GetSelectedStablePet()` | the slot of the selected pet, else 0 | `Classic/PetStable.lua:54` |
| all | `GetNumStableSlots()` | bought slots | `Classic/PetStable.lua:74` |
| all | `GetNextStableSlotCost()`, `BuyStableSlot()` | Era, Anniversary: 500 then 50000 copper; buying takes the money and fires `PLAYER_MONEY`, `PET_STABLE_UPDATE`, else `ERR_NOT_ENOUGH_MONEY` (INFERRED). Mists: no price row is supplied (UNKNOWN), so 0 and nothing | `Classic/PetStable.lua:71`, `PetStable.xml:352` |
| all | `SetPetStablePaperdoll(model)` | no values; a non-model raises an error. Showing the 3D model is a permanent gap | `Classic/PetStable.lua:31` |
| Mists | `SetPetSlot(slot, destination)` | swaps two slots, `PET_STABLE_UPDATE` | `Cata/PetStable.lua` `PetStableSlot_OnReceiveDrag` |
| Mists | `C_PlayerInfo.GetPetStableCreatureDisplayInfoID(slot)` | the record's display ID | `Cata/PetStable.lua:60` |
| Era, Anniversary | `C_StableInfo.GetNumStablePets()` | pets in the bought slots | `Classic/PetStable.lua:75` |
| Mists, Era, Anniversary | `GetPetFoodTypes()` | the food types of the current pet record (Mists: slot 1, INFERRED) | `Classic/PetStable.lua:142`, `Cata/PetPaperDollFrame.xml:185` |

A move takes a destination from 1 to the last bought slot (Era, Anniversary) or 205 (Mists).

## Server stand-in

The native client only sends a swap or a purchase request and waits for the server. The simulator applies it at once and then fires `PET_STABLE_UPDATE`. The order of `PET_STABLE_UPDATE`, `PET_STABLE_UPDATE_PAPERDOLL` and `UNIT_PET` after a swap is UNKNOWN.

## Not modeled

A swap that moves a pet into or out of the current slot dismisses the summoned pet, so `UnitExists("pet")` is false and the pet events fire (INFERRED). The stable records hold no health, power, spells or action bar to summon the new pet from. A drop on the pet's own slot keeps it. On Mists the first active slot stands for the summoned pet (INFERRED).

## Tests

`tests/classic_pet_stable.rs`; Wrath: `tests/wrath_world_trade/stable.rs`.
