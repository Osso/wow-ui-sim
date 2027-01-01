# Summon confirmation

INFERRED from `SummonInfoDocumentation.lua:11,15,19,28` (the same on every client but Wrath) and the selected `Blizzard_StaticPopup_Game/GameDialogDefs.lua` confirmation dialog (Retail 2404–2426; Forever 2441–2463).

## What it must do

- [ ] The active request supplies its summoner and destination area to the confirmation dialog.
- [ ] Accept and decline consume the active request and record distinct responses for the host.
- [ ] An inactive request has no summoner, an empty area, and cannot be resolved again.

- [ ] `GetSummonConfirmTimeLeft` returns seconds: the dialog compares the value with 60 and shows it with `SECONDS`.

## Implementation inventory

- `crates/sim-social/src/c_api/c_summon_info.rs`: confirmation queries and response transitions.
- `crates/sim-base/src/lua_api/state_types/social.rs`: supplied request state.

## Tests asserting this spec

- `tests/api_gaps36_consumers.rs`: original confirmation dialog accepts and declines two requests.
- `tests/classic_player_dialogs.rs`: the Mists, Era and Anniversary dialog opens on `CONFIRM_SUMMON`; both buttons resolve the request (not run yet).

## Out of scope

- Actual transport and server confirmation. Native response timing is unknown.
