# Outgoing duel request

VERIFIED: Retail and Forever `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:653/654` call `StartDuel` from `/duel`. Both pinned `DuelInfoDocumentation.lua` files describe the separate incoming `DUEL_REQUESTED` event. R88h169 confirms that Retail and Forever pass the first string and second flag to a resolver; it does not establish how the resolver works.

## What it must do

- [ ] INFERRED: Resolve the unit token (`StartDuel(contextData.unit, true)` of the unit menu) or the name (`/duel NAME`), or the current target when there is no argument. Only a player other than the local player counts. Record an outgoing challenge against that GUID.
- [ ] INFERRED: Do not raise an incoming offer for the local player as a side effect of submitting a request.

## How it works

- Wrath has its own `StartDuel` (`wrath_globals/unit_menu.rs`), which prints `ERR_DUEL_REQUESTED`. The other clients have the function of `duel.rs`.
- [Interactions](../admin-api/interactions.md)

## Implementation inventory

- `src/lua_api/globals/real/interaction_dialogs/duel.rs`: Local outgoing target selection and submission, separate from incoming offers and without an inferred sender-side event.

## Tests asserting this spec

- `tests/classic_request_windows.rs`: the duel row of the stock party menu and both buttons of the stock duel dialog on Mists, Era and Anniversary.
- `tests/visible_ui_17_duel.rs`: Original chat Enter, two supplied opponent identities and the original edit-box completion.

## Known gaps (current cycle)

- UNKNOWN: Native proximity, name/realm matching, acceptance, cancellation and whether submission produces any local feedback. No sender event is synthesized.

## Out of scope

- Duel settlement, remote player delivery and countdown.
