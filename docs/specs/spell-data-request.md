# Spell data requests

Retail and Forever declare `C_Spell.RequestLoadSpellData(spellIdentifier)` and `SPELL_DATA_LOAD_RESULT(spellID, success)` in `SpellDocumentation.lua` (Retail lines 938 and 1044; Forever lines 1012 and 1118). The declarations specify no function results and a synchronous event. The simulator uses its spell catalog as its available data, not an external cache service.

## What it must do

- [ ] INFERRED simulator policy: a resolved catalog ID emits the documented success event; an absent catalog ID emits the failure event. Original `Spell:ContinueOnSpellLoad` listeners run only for successful requests.
- [ ] An unresolved string identifier has no spell ID to publish; it returns no values. The simulator does not infer an ID from an unknown name.

## Implementation inventory

- `src/c_api/c_spell.rs` — catalog lookup, identifier resolution and event dispatch.
- `src/lua_api/workarounds/temporary/object_api_request_load_callbacks.rs` — legacy-only behavior.

## Tests asserting this spec

- `tests/quest_async.rs` — original selected ObjectAPI success/failure callback behavior.

## Known gaps (current cycle)

- [ ] Native cache eviction, asynchronous misses, exact unresolved-string behavior, and native argument coercions are unverified.

## Out of scope

- Cache/network fetch simulation and spell eligibility or override policy.
