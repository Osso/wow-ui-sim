# Outgoing duel request

VERIFIED: Retail and Forever `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:653/654` call `StartDuel` from `/duel`. Both pinned `DuelInfoDocumentation.lua` files describe the separate incoming `DUEL_REQUESTED` event. Clean-room answer 530 (Retail, Mists, PTR, Forever; Era and Wrath UNKNOWN) gives the resolver.

## What it must do

- [x] VERIFIED (answer 530): The first argument is a unit token or, if that gives no other player, a player name. With a false second argument it may be the start of the name, with a true one it is the whole name; case does not count. Without a text the present target counts. Record an outgoing challenge against the GUID of that player.
- [x] VERIFIED (answer 530): Without such a player nothing happens. In no case is there a return value, a chat line, a UI error or a Lua error.
- [x] INFERRED: The visible players of the model are the target, the focus and the connected group members, in this order. The local player does not count.
- [ ] INFERRED: `ForfeitDuel()` (`/yield`, `/forfeit`; each client but Wrath) ends the request that waits, with `DUEL_FINISHED`. The simulator has no fight of a duel.
- [ ] Mists, Era and Anniversary: `GetDuelerInfo()` gives the GUID and the level of the player who asked (stock popup of the duel to the death). INFERRED: nothing for a player whom the client does not know.
- [x] INFERRED: Do not raise an incoming offer for the local player as a side effect of submitting a request.

## How it works

- Wrath has its own `StartDuel` (`wrath_globals/unit_menu.rs`), which prints `ERR_DUEL_REQUESTED`. The other clients have the function of `duel.rs`.
- [Interactions](../admin-api/interactions.md)

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/real/interaction_dialogs/duel.rs`: Local outgoing target selection and submission, separate from incoming offers and without an inferred sender-side event.

## Tests asserting this spec

- `tests/classic_request_windows.rs`: tokens, names and the target as arguments, the duel row of the stock party menu and both buttons of the stock duel dialog on Mists, Era and Anniversary.
- `tests/visible_ui_17_duel.rs`: Original chat Enter, two supplied opponent identities and the original edit-box completion.

## Known gaps (current cycle)

- UNKNOWN: Native proximity, realm names, the third argument of Mists, PTR and Forever, acceptance, cancellation, and what starts the chat line `ERR_DUEL_REQUESTED`. No sender event is synthesized.

## Out of scope

- Duel settlement, remote player delivery and countdown.
