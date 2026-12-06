# Commentator match scoreboard and player presentation

VERIFIED (declarations): the original `Blizzard_Commentator` scoreboard and nameplate consume match observations and a persistent, caller-owned history snapshot. Retail and Forever declarations in `CommentatorFrameDocumentation.lua` specify the API shapes: 145, 294, 323, 542, 660, 770, 897, 1166, 1332, 1539; history structures at 1814–1889 (Forever).

## What it must do

- [ ] INFERRED: `SetCommentatorHistory` replaces the supplied series, team directory and name override directory; `GetCommentatorHistory` returns an independent snapshot in the declared structure.
- [ ] INFERRED: `GetOrCreateSeries` finds a series by its pair of team names, independent of ordering, or creates it with zero scores. `SetSeriesScore` changes only the named team's score. `ResetSeriesScores` clears both scores for that pair.
- [ ] INFERRED: `A_Admin.SetCommentatorMatch` replaces the current observation (`teamNames`, `dampeningPercent`, `unitColors` as token-to-RGBA, `crowdControl` as token-to-`{spellId, expiration, duration}`). The scoreboard reads current team names and dampening; the nameplate reads its token's color and CC timing. An absent CC observation returns no values.
- [ ] INFERRED: An absent color is an explicit missing-input error; native fallback is UNKNOWN.
- [ ] INFERRED: The nameplate reads a supplied override by original player name; absent overrides return no values.

## How it works

- [Scenario observations](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/c_api/c_commentator/history.rs`: structured history and score operations.
- `src/c_api/c_commentator/match_readings.rs`: supplied match observations and projections.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `original_commentator_scoreboard_and_nameplate` uses the runtime-selected scoreboard and nameplate mixins.

## Known gaps (current cycle)

- [ ] UNKNOWN: native score ordering, validation, match color semantics and historical persistence timing.

## Out of scope

- Native live match services, 3D camera state, and other commentator APIs.
