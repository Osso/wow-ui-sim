# Outgoing duel request

VERIFIED: Retail and Forever `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:653/654` call `StartDuel` from `/duel`. Both pinned `DuelInfoDocumentation.lua` files describe the separate incoming `DUEL_REQUESTED` event. The pinned global strings supply `ERR_DUEL_REQUESTED`.

## What it must do

- [ ] INFERRED: Resolve the named supplied player, or the current player target when unnamed. Record an outgoing challenge against that GUID and emit normal UI feedback.
- [ ] INFERRED: Do not raise an incoming offer for the local player as a side effect of submitting a request.

## How it works

- [Interactions](../admin-api/interactions.md)

## Implementation inventory

- `src/lua_api/globals/real/interaction_dialogs/duel.rs`: Local outgoing target selection and submission, separate from incoming offers.

## Tests asserting this spec

- `tests/visible_ui_17_duel.rs`: Original chat Enter, two supplied opponent identities and original UI feedback.

## Known gaps (current cycle)

- UNKNOWN: Native proximity, name/realm matching, acceptance, cancellation and notification timing.

## Out of scope

- Duel settlement, remote player delivery and countdown.
