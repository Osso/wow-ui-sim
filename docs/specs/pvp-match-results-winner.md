# PvP match results winner

VERIFIED: Retail and Forever `PvpInfoDocumentation.lua:145–153` declare `C_PvP.GetActiveMatchWinner`. The selected Retail `Blizzard_PVPMatch/PVPMatchResults.lua:115–138` and Forever `Camelot/PVPMatchResults.lua:53–74` read the match faction and winner. The legacy faction and expiration queries are evidenced by those consumers, not generated declarations.

## What it must do

- [ ] INFERRED: After the host supplies a winner and signals completion, the live scoreboard closes and the original results panel shows the supplied outcome and the Leave button. The modern winner query reads the supplied result after the scoreboard reaches Complete. VERIFIED (R88h174): the native legacy `GetBattlefieldWinner` returns nil outside Complete; the original results frame instead reads the modern query.
- [ ] INFERRED: The Forever results panel reads its remaining shutdown time from the same battlefield queue deadline as Retail.

## How it works

- [PvP match completion](pvp-match-completion.md)

## Implementation inventory

- `src/c_api/pvp_match_type.rs` publishes the supplied winner.
- `src/c_api/pvp_match_type/scoreboard.rs` publishes the player match faction.
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs` publishes the remaining queue deadline.

## Tests asserting this spec

- `tests/visible_ui_pvp_match.rs::original_match_results_show_both_winners_after_the_live_board`

## Known gaps (current cycle)

- [ ] UNKNOWN: Native no-winner value and event ordering. A missing simulator observation is not a fabricated winning team.

## Out of scope

PvP rewards, rating, and server-side completion.
