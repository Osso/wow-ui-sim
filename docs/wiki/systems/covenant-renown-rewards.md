# Covenant Renown and reward model

The Retail and Forever `C_CovenantSanctumUI` progression and reward functions read an environment-local Rust model containing an active covenant ID, level records, weekly/catch-up flags, and reward rows keyed by covenant ID and level. INFERRED: native eligibility and network requests remain outside the model.

## Data flow

`A_Admin.SetCovenantRenown` supplies an active covenant and its ordered level records. `C_Covenants.GetActiveCovenantID`, `GetRenownLevel`, `GetRenownLevels` and the status predicates read that model. For a covenant without supplied rows, `GetRenownLevels` reads the client table RenownRewards (`renown_levels.rs`) and locks the levels above the active level, 1 without data. `GetRenownLevel` still gives 0 without data. `GetCovenantIDs` and `GetCovenantData` read `covenant-display.json` (`src/c_api/covenant_display.rs`). A changed active level emits the documented new/old level event. `RequestCatchUpState` emits the documented catch-up update event for the supplied local state.

`A_Admin.SetCovenantRenownRewards` supplies documented reward fields, indexed independently of current progress. The empty Retail catalog returns no rows. Forever retains the previous scenario reward for covenant 1, level 5; this fixture is not native evidence. Other profiles retain their previous fallback.

The pinned Retail and Forever `Blizzard_APIDocumentationGenerated/CovenantSanctumDocumentation.lua:65–171,189–220` describes the methods, events and rows. `Blizzard_LandingSoulbinds/Blizzard_LandingRenownButton.lua:30–32` reads the active level. `Blizzard_CovenantRenown/Blizzard_CovenantRenown.lua:75,94,350–374` requests and consumes status. `Blizzard_CovenantToasts/Blizzard_CovenantRenownToast.lua:47–82,121,177` consumes reward and level records. The toast TOCs allow Game loading (Retail standard, Forever standard and camelot).

## Sources

- [Progress contract](../../specs/covenant-renown-progression.md)
- [Reward contract](../../specs/covenant-renown-rewards.md)
- [Implementation](../../../src/c_api/scenario_observations/covenant_renown.rs)
- [Consumer tests](../../../tests/api_gaps_33_covenant.rs)

## See Also

- [[lua-api]] — C API namespace registration.
- [[appearances-wardrobe-api]] — reward display also uses collection sources.
