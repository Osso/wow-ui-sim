# Item interaction conversion inputs

VERIFIED declarations: Retail and Forever `ItemInteractionUIDocumentation.lua:19,28,52,65`. INFERRED simulator contract: the host supplies charge and conversion observations; the client submits the selected item for interaction.

## What it must do

- [x] Project host-supplied charge amounts, recharge rate and time to the original recharge message.
- [x] Project the conversion currency and amount for the owned item selected by location. An absent cost projects zero currency and amount (INFERRED from the original consumer check).
- [x] Match the supplied interaction spell ID in the original cast-start handler.
- [ ] Submit the selected pending item identity for interaction without inventing a server result.

## Implementation inventory

- `src/c_api/c_item_interaction.rs`: state, observation projection and request capture.

## Tests asserting this spec

- `tests/forever_startup_gaps.rs`: original item interaction frame cases.

## Out of scope

UNKNOWN: native catalogue, default charge values, conversion eligibility, transport and reward settlement.
