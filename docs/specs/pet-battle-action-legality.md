# Pet-battle action legality

Every client but Wrath models the turn permissions `C_PetBattles.CanPetSwapIn`, `CanActivePetSwapOut` and `IsSkipAvailable`.

## What it must do

- [ ] INFERRED: these profiles use the same five boolean inputs to `A_Admin.SetPetBattleActionLegality`: three swap-in permissions, swap-out permission and skip availability. All start false. Invalid inputs must leave the previous turn intact.
- [ ] INFERRED: `CanPetSwapIn(slot)` returns one boolean for one-based slots 1–3, false outside that range. `IsSkipAvailable()` returns one boolean for the current turn. These calls match `Blizzard_PetBattleUI/Shared/Blizzard_PetBattleUI.lua`.
- [ ] VERIFIED (PTR/Mists `PetBattlesDocumentation.lua`): the declaration omits `CanActivePetSwapOut`. VERIFIED (consumers): PTR `Shared/Blizzard_PetBattleUI.lua:686` and Mists `:694` call it unconditionally in the SwitchPet branch, so the modeled query is published on every profile but Wrath from the same supplied state; omitting it would drive the real button into a nil call once swap-in legality allows the branch. The wowless lists of Era and Anniversary name the three queries as well.

## Implementation inventory

- `crates/sim-housing/src/c_api/c_pet_battles.rs` — turn inputs and queries.
- `src/lua_api/globals/admin.rs` — host registration.

## Tests asserting this spec

- `tests/keep_models_89.rs` — supplies turn changes through the public admin setter and checks the Lua queries and profile boundaries.
- `tests/pet_battle_action_legality.rs` — refreshes the real SwitchPet/Skip buttons through `PetBattleActionButton_UpdateState` after the admin setter (Retail, Forever, PTR).

## Known gaps

- UNKNOWN: native turn rules, invalid-slot policy and secret-argument handling. No permissions are derived from pet health.
