# Summon confirmation

INFERRED from Retail and Forever `SummonInfoDocumentation.lua:11,15,19,28` and the selected `Blizzard_StaticPopup_Game/GameDialogDefs.lua` confirmation dialog (Retail 2404–2426; Forever 2441–2463).

## What it must do

- [ ] The active request supplies its summoner and destination area to the confirmation dialog.
- [ ] Accept and decline consume the active request and record distinct responses for the host.
- [ ] An inactive request has no summoner, an empty area, and cannot be resolved again.

## Implementation inventory

- `src/c_api/c_summon_info.rs`: confirmation queries and response transitions.
- `src/lua_api/state_types/social.rs`: supplied request state.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: original confirmation dialog accepts and declines two requests.

## Out of scope

- Actual transport and server confirmation. Native response timing is unknown.
