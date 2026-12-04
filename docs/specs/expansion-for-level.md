# Expansion lookup by level

`GetExpansionForLevel(playerLevel)` is a documented Retail and Forever global. The pinned profile cap records provide the simulator's inferred mapping; this is not a claim about native level-squish progression.

## What it must do

- [ ] INFERRED: return the expansion with the smallest known cap which covers the positive player level, preferring the newer expansion for equal caps. Return no values when no cap covers the level.
- [ ] INFERRED: Retail's original `LFGListUtil_GetCurrentExpansion` must use the supplied player level to select the expansion.

## Evidence

VERIFIED: `Blizzard_APIDocumentationGenerated/ExpansionDocumentation.lua:71` (Retail), :80 (Forever and PTR) declares the numeric argument and optional numeric return. Retail `Blizzard_GroupFinder/Blizzard_GroupFinder_Mainline.toc` selects the game Mainline `LFGList.lua`, whose utility at line 4083 calls the global. The model uses existing `EXPANSION_LEVEL_CAPS` in `src/client_profile.rs`; it does not introduce expansion numbers or level caps.

## Implementation inventory

- `src/lua_api/globals/real/client_info.rs`: level lookup and publication.

## Tests asserting this spec

- `tests/lfg_queue_consumers.rs`: Retail original GroupFinder utility.
- `tests/forever_lfg_vanilla_style_apis.rs`: Forever cap lookup.

## Known gaps

- [ ] UNKNOWN: native level-squish brackets, gaps, tie behavior and handling of out-of-range input.
