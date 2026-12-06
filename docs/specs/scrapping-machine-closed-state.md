# Closed scrapping machine

Retail, PTR and WoW Forever start with no scrapping machine open and no pending items. `C_ScrappingMachineUI.HasScrappableItems` returns false; `GetCurrentPendingScrapItemLocationByIndex` accepts a numeric index and returns no value. `CloseScrappingMachine`, `RemoveAllScrapItems`, and `ValidateScrappingList` leave the closed, empty state unchanged.

## Best-guess basis (best-guess, native UNKNOWN)

Retail, PTR and WoW Forever `Blizzard_APIDocumentationGenerated/ScrappingMachineUIDocumentation.lua:11,25,60,69,91` declare these methods and the pending lookup's numeric argument and optional result. `Blizzard_ScrappingMachineUI.lua:1,35–37,77–78,89–91,118–121,137` uses them. The PTR and WoW Forever `Blizzard_ScrappingMachineUI.toc` files have no game-type or screen exclusions and select the XML that loads this Lua consumer. The closed and empty scenario is the simulator's supplied state, not a claim about native behavior for an open machine.

## Known gaps

The closed simulator scenario supplies no machine name. `GetScrappingMachineName` is available and returns an empty string in this scenario; the [owned item context](owned-item-context.md) supplies the machine name for the frame title. The native closed return is unknown.

`GetScrapSpellID`, item insertion, scrapping, and native state transitions are not modeled.

## Pending selections

- VERIFIED declarations: Retail, PTR and Forever `ScrappingMachineUIDocumentation.lua:15,41,73,77,87`. The original Retail frame uses nine indices (0–8) in `Blizzard_ScrappingMachineUI.lua:9–23`, drop and remove at `:205–206`, start at `:31`, cast selection and completion at `:85,102`.
- INFERRED simulator model: the host supplies the spell ID and eligible item IDs through `A_Admin.SetScrappingMachineSpellID` and `SetScrappingMachineItemEligible`. Dropping an eligible owned bag item restores its bag location and adds a pending slot; invalid locations are rejected. Removing a slot leaves bag ownership unchanged. `ScrapItems` starts a pending selection and `RemoveCurrentScrappingItem` advances it on the original cast callback.
- UNKNOWN: native spell ID when closed (simulator zero sentinel), item eligibility policy, exact ordering, server consumption and rewards. The host owns inventory settlement.
- Tests: `addon_coverage::original_scrapping_machine_selection_and_cast` exercises two original slot and cast paths.
