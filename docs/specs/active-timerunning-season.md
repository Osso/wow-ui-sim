# Active timerunning season

Retail and Forever expose the active event season separately from the player's timerunning season. The pinned Retail `Blizzard_APIDocumentationGenerated/TimerunningUIDocumentation.lua:11-20` and Forever 70707 `TimerunningUIDocumentation.lua:10` declare `C_TimerunningUI.GetActiveTimerunningSeasonID`.

## What it must do

- [ ] Return the supplied signed active-season ID as one Lua number, including `0` for the no-season scenario.
- [x] Keep the active season independent of the player's timerunning season. Forever supplies it with `A_Admin.SetActiveTimerunningSeasonID(id)` (nonnegative signed-32-bit scenario ID).
- [x] Let the pinned `Blizzard_TimerunningUtil` select its no-season and Pandaria configurations from the supplied value.

## Best-guess basis

Native evidence for retail 12.1.5 build 70688 identifies a dedicated cached signed integer and numeric output. The connection between the cached read and output is emulated, not verified. Initial `0` is the simulator's no-season scenario, not an observed live default.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-quests/src/c_api/c_timerunning_ui.rs`: Retail and Forever namespace and query; Forever admin input.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: supplied active-season state.
- `src/lua_api/state.rs`: initial no-season scenario.

## Tests asserting this spec

- `tests/blizzard_timerunning_util_loads.rs`: pinned consumer with no season and Pandaria season.

## Known gaps (current cycle)

- [ ] Native cache refresh, events, and runtime transitions are unknown.
- [ ] Other client profiles are not published without profile-specific declaration evidence.

## Out of scope

- Simulating server-side season scheduling.

## Glue clicks

`C_LiveEvent.OnLiveEventBannerClicked(timerunningSeasonID)` and `OnLiveEventPopupClicked(timerunningSeasonID)` exist on the Glue screens only, on Retail and Forever (VERIFIED, clean-room 549; INFERRED on PTR). They return no value and fire no event. A missing or bad season gives the usage text. `tests/live_event_clicks.rs` checks this.

**VERIFIED (Forever 70707, R88h206):** A banner click and a timerunning choice report distinct notifications with the supplied season ID. `LiveEventDocumentation.lua:11–29` declares both members. `Blizzard_TimerunningCharacterCreate.toc:3–7` selects the Glue-only load-on-demand addon; its Lua reports at lines 68, 200 and 341.

**INFERRED (simulator):** The Glue-only dispatcher records a banner or popup notification for the host. Both callers read the active event season, not the character's season. The notification does not show or close a dialog, create a character, or imply any server acknowledgment. `tests/forever_startup_services.rs` checks two supplied seasons for each click path.
