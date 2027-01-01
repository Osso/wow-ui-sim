# Retail WoW Token confirmations

The Retail WoW Token UI reads account observations and submits decisions about pending auction quotes and redemption requests. The simulator does not execute purchases or modify account balances.

## What it must do

- [x] INFERRED: The buy and sell dialogs consume only a pending quote of the matching side; each accept or decline records the original quote and decision.
- [x] INFERRED: The confirmation dialog uses the supplied quote's remaining seconds, not a fixed countdown.
- [x] INFERRED: The redemption button starts a request only when the player owns a token. Cancel clears the pending request without changing inventory.
- [x] INFERRED: Confirmation submits only the matching pending redemption. The original dialog distinguishes empty inventory from inventory with an owned token.
- [x] INFERRED: Redemption dates, subscription wording and logout warnings reflect supplied account observations.

## How it works

- [Original Retail token consumer selection](../wiki/investigations/consumer-selection-and-red-proof.md#retail-wow-token-confirmations).

## Implementation inventory

- `src/c_api/c_wowtoken_secure/retail.rs` — Retail secure publication, query projections and transaction decisions.
- `crates/sim-base/src/lua_api/state_types/wow_token.rs` — auction quote, account observations and redemption request state.

## Tests asserting this spec

- `tests/retail_secure_token_consumers.rs` — original addon handlers, countdown and dialog state.

## Out of scope

- Native server transaction outcomes, balance and game-time fulfillment, and other profiles.
