# Inspect Guild replies

Retail and Forever accept host-supplied guild information for the unit being inspected. Forever's Camelot panel displays the inspected guild's name and member count, not the local player's guild.

## What it must do

- [ ] Return `(achievementPoints, numMembers, guildName, realmName)` in that order. The four declared non-nil result types are VERIFIED in `Blizzard_APIDocumentationGenerated/PaperDollInfoDocumentation.lua:95–110` for Retail (R88h133) and `:104–119` for Forever (R88h145). UNKNOWN (70688 native, R88h157): the actual fourth slot for an absent or local realm and return arity for an absent guild. Native result-builder initialization of an empty realm string does not prove Lua publication.
- [ ] A matching `INSPECT_READY` updates the original Guild tab. The native empty reply is UNKNOWN; the simulator supplies `(0, 0, "", "")` so the original event handler can format the realm even when the tab is disabled.
- [ ] `A_Admin.SetInspectGuildInfo(unit, points, members, name, realm)` supplies one reply for a nonempty unit token; `A_Admin.SetInspectGuildInfo(unit, nil)` removes it. The host dispatches the normal inspect reply event separately. Native reply timing is UNKNOWN.

## How it works

- [Inspect Guild original callback](../wiki/investigations/retail-callback-inputs.md)

## Implementation inventory

- `src/c_api/scenario_observations/inspect_guild.rs` — per-unit replies and host input.

## Tests asserting this spec

- `tests/blizzard_inspect_ui_loads.rs` — original Retail Inspect and Guild tabs with no guild and two distinct supplied guilds.
- `tests/forever_inspect_guild_and_honor.rs` — original Camelot Guild tab with two supplied rosters and a distinct local guild.

## Out of scope

- Inspect talents, item level, and transfer of guild state between profiles.
