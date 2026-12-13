# Pet-battle action legality

## Contract

- `C_PetBattles.CanPetSwapIn(slot)` returns one boolean: whether the one-based pet slot may swap in now (slots 1–3 read the modeled legality array; any other slot reads `false`). `C_PetBattles.IsSkipAvailable()` returns one boolean: whether skipping this turn is available. `C_PetBattles.CanActivePetSwapOut()` returns the modeled swap-out permission.
- The values come from `A_Admin.SetPetBattleActionLegality(canSwapIn1, canSwapIn2, canSwapIn3, canSwapOut, skipAvailable)`; before any supply they are all `false`.
- Consumers (VERIFIED): Retail and Forever `Blizzard_PetBattleUI/Shared/Blizzard_PetBattleUI.lua` calls `IsSkipAvailable` to enable the skip button and `CanPetSwapIn(i)` per pet frame (also `CanActivePetSwapOut` in its action-usability checks). The same Lua exists in the PTR and Mists caches (`AllowLoadGameType: standard, mists` in `Blizzard_PetBattleUI.toc`).
- No generated declaration for these three functions was found in any profile cache; their `C_PetBattles` members are VERIFIED in the Retail secure-publication census (`data/secure-publication/retail-12-1-5-70688.csv`). Argument and miss behavior beyond the consumer call shapes above is UNKNOWN; the slot-index handling (out-of-range reads `false`) is INFERRED from the provider contract.

## Publication

- Retail, Forever: Rust producer since the base model (`src/c_api/c_pet_battles.rs`); unchanged by this lane.
- PTR, Mists: Rust producer added by this lane (same model, same admin setter). Base publication there was the temporary Lua `false` constants, now deleted.
- Wrath, Era, Anniversary: neither getter is published (base publication; no PetBattleUI consumer is selected).

## Tests asserting this spec

- `tests/keep_models_89.rs`: `pet_battle_legality_round_trips_on_ptr_and_mists`, `pet_battle_legality_absent_on_wrath_era_anniversary`.

## Open questions

- Native declarations and secret-argument policy for the three getters (UNKNOWN).
- Whether PTR/Mists natively publish `CanActivePetSwapOut` alongside the other two (the consumer file is shared; only the two Lua-covered getters are extended here to stay inside base publication).
