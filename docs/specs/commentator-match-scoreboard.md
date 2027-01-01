# Commentator match scoreboard and player presentation

VERIFIED (declarations): the original `Blizzard_Commentator` scoreboard and nameplate consume match observations and a persistent, caller-owned history snapshot. Retail and Forever declarations in `CommentatorFrameDocumentation.lua` specify the API shapes: 145, 294, 323, 542, 660, 770, 897, 1166, 1332, 1539; history structures at 1814–1889 (Forever).

## What it must do

- [ ] INFERRED: `SetCommentatorHistory` replaces the supplied series, team directory and name override directory; `GetCommentatorHistory` returns an independent snapshot in the declared structure.
- [x] VERIFIED (R88h180, Forever 70707 native data): `GetOrCreateSeries` finds a series by the unordered pair of team names, or creates it with zero scores in supplied order. An existing series retains its names, scores and order. `ResetSeriesScores` selects or creates the same pair and clears only its scores. `SetSeriesScore` changing only the named team's score remains INFERRED.
- [ ] INFERRED: `A_Admin.SetCommentatorMatch` replaces the current observation (`teamNames`, `dampeningPercent`, `unitColors` as token-to-RGBA, `crowdControl` as token-to-`{spellId, expiration, duration}`). The scoreboard reads current team names and dampening; the nameplate reads its token's color and CC timing. An absent CC observation returns no values.
- [x] VERIFIED (R88h180, Forever 70707 native data): missing match or team yields a zero color result. The cached Forever CC getter requires active commentary and returns spell ID, expiration and duration when data is present. The simulator uses its supplied spectating flag and returns no CC values when inactive. Exact native inactive result arity and zero-color alpha are UNKNOWN; Retail behavior retains the prior model.
- [ ] INFERRED: The nameplate reads a supplied override by original player name; absent overrides return no values.

- [x] VERIFIED (clean-room answer 511, Retail 70688 and Forever 70707): without the player permission or the spectator context the gated calls give no Lua values, do nothing and fire nothing. The simulator has no spectated match data, so they do so with the spectating flag too, except `GetNumPlayers` (0) and the two camera flags (INFERRED). No values for `GetMapInfo`, `GetInstanceInfo`, `GetWargameInfo`, `GetStartLocation`, `GetUnitData`, `GetCameraPosition` and `GetCombatEventInfo` is INFERRED.
- [x] VERIFIED (511): the settings start with the client values, and their setters have no gate. `SetCameraCollision` and `SetSmoothFollowTransitioning` need the spectator context. `SetUseSmartCamera` from off to on clears the lock.
- [x] The local reads of an empty match: `GetMatchDuration` 0 (VERIFIED), `GetTimeLeftInMatch`, `GetPlayerData` and `GetCurrentMapID` nil, tracked spells nil and `PlayerNotFound`, zero `GetTeamColor` (INFERRED).
- [x] The name and team directories, `FlushCommentatorHistory`, `ResetSettings` and `SwapTeamSides` fire their event at once (VERIFIED; the arguments of the name and team events are INFERRED). Removing an unknown override fires nothing (INFERRED). `ResetSettings` changes no setting: only the event is proved.
- [x] `GetMoveSpeed` is not published: the client has no such name (VERIFIED, 511). `SetMoveSpeed`, the zoom calls and the tracking lists have no reader, so they only check their arguments.

## How it works

- [Scenario observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/c_api/c_commentator/history.rs`: structured history and score operations.
- `crates/sim-social/src/c_api/c_commentator/directories.rs`: name and team directories, side swap and their events.
- `crates/sim-social/src/c_api/c_commentator/spectator_calls.rs`: the table of gated calls and the empty match.
- `src/c_api/scenario_observations/commentator_readings.rs`: settings and flags.
- `src/c_api/c_commentator/match_readings.rs`: supplied match observations and projections.

## Tests asserting this spec

- `tests/commentator_api.rs`: results outside a match, settings, directories and events.
- `tests/visible_ui_defects.rs`: `original_commentator_scoreboard_and_nameplate` uses the runtime-selected scoreboard and nameplate mixins.

## Known gaps (current cycle)

- [ ] UNKNOWN: native score ordering, validation, match color semantics and historical persistence timing.

## Out of scope

- Native live match services, 3D camera state, and other commentator APIs.
