# Retail Inspect Guild replies

Retail accepts host-supplied guild information for the unit being inspected. The original Inspect UI formats the guild name, realm, member count, and achievement points from that reply.

## What it must do

- [ ] Return `(achievementPoints, numMembers, guildName, realmName)` in that order. The four non-nil result types are VERIFIED in `Blizzard_APIDocumentationGenerated/PaperDollInfoDocumentation.lua:95–110` (R88h133).
- [ ] A matching `INSPECT_READY` updates the original Guild tab. The native empty reply is UNKNOWN; the simulator supplies `(0, 0, "", "")` so the original event handler can format the realm even when the tab is disabled.
- [ ] `A_Admin.SetInspectGuildInfo(unit, points, members, name, realm)` supplies one reply for a nonempty unit token; `A_Admin.SetInspectGuildInfo(unit, nil)` removes it. The host dispatches the normal inspect reply event separately. Native reply timing is UNKNOWN.

## How it works

- [Inspect Guild original callback](../wiki/investigations/retail-callback-inputs.md)

## Implementation inventory

- `src/c_api/scenario_observations/inspect_guild.rs` — per-unit replies and host input.

## Tests asserting this spec

- `tests/blizzard_inspect_ui_loads.rs` — original Inspect and Guild tabs with no guild and two distinct supplied guilds.

## Out of scope

- Inspect talents, item level, and transfer of guild state between profiles.
