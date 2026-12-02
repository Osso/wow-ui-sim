# Spell description alternatives

INFERRED simulator contract from the pinned original UI and R88h149; native settlement, timing and predicate details remain unknown.

## What it must do

- [ ] The compound alternatives in spell 19750 must render exactly one of the two numeric expressions, never their concatenation.

## How it works

- [Original producer boundaries](../wiki/investigations/forever-visible-ui-audit8.md)

## Implementation inventory

- `src/spell_description_resolver.rs`

## Tests asserting this spec

- `tests/forever_transaction_consumers.rs::action_tooltip_selects_one_healing_alternative`

## Known gaps (current cycle)

- [ ] Exact consumer proof pending.

## Out of scope

Native server validation and exact event timing.
