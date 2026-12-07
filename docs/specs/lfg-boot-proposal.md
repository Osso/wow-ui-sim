# LFG vote to remove a player

INFERRED from the selected Retail `Blizzard_GroupFinder/Mainline/LFDFrame.lua:64–76` and `Blizzard_StaticPopup_Game/GameDialogDefs.lua:2683–2705`. Native returns and rejection timing outside the selected consumer remain UNKNOWN.

## What it must do

- [x] `GetLFGBootProposal()` projects the active received proposal, target, reason, vote counts, local vote and time remaining. Inactive state does not open the vote prompt.
- [x] `SetLFGBootVote(accept)` records one yes or no vote for an active proposal and publishes the proposal update event so the original prompt closes. It does not submit another vote after the local player votes.

## Implementation inventory

- `src/lua_api/state_types/collections.rs`: supplied proposal and response.
- `src/lua_api/globals/real/lfg_completion.rs`: legacy queries and vote.

## Tests asserting this spec

- `tests/player_actions_consumers.rs::original_lfg_vote_dialog_projects_proposal_and_records_vote`.

## Out of scope

Server-owned vote resolution and kicking another player.
