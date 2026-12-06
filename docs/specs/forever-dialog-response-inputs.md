# Forever dialog responses

VERIFIED declaration sources: Forever/Retail `UIGenericWidgetDisplayDocumentation.lua:11,15`, `CovenantPreviewDocumentation.lua:11`, `ContributionCollectorDocumentation.lua:15`, `WeeklyRewardsDocumentation.lua:29`, and `GuildInfoDocumentation.lua:236` (Retail:212). INFERRED contracts use the current host-supplied scenario.

## What it must do

- [x] Acknowledge the current generic display without closing it; Close ends that display and records the closed identity.
- [x] Close the covenant preview interaction without closing other active interactions.
- [x] Enable hardcore guild handoff when the entered name matches a current roster member; disable it when not found.
- [x] Submit an active contribution with a supplied success result; do not settle its rewards locally.
- [x] Submit a supplied weekly reward claim ID while the vault can claim; do not invent server settlement.

## Implementation inventory

- `src/c_api/generic_widget_display.rs`: generic display lifecycle and responses.
- `src/c_api/c_player_interaction_manager.rs`: covenant preview interaction close.
- `src/c_api/c_guild_info.rs`: roster membership query.
- `src/c_api/c_contribution_collector.rs`: contribution submission.
- `src/c_api/c_weekly_rewards/vault.rs`: reward claim submission.

## Tests asserting this spec

- `tests/forever_startup_gaps.rs`: original Forever dialog consumers.

## Out of scope

UNKNOWN: native transport response, matching rules for realm-qualified names, confirmation restrictions, and request settlement.
