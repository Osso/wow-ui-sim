# Spell data requests

Retail, PTR, Forever, Mists, Era and Anniversary declare `C_Spell.RequestLoadSpellData(spellIdentifier)` and `SPELL_DATA_LOAD_RESULT(spellID, success)` in `SpellDocumentation.lua` (Retail lines 938 and 1044; PTR 1029 and 1135; Forever 1012 and 1118; Mists, Era and Anniversary 656 and 729). The declarations specify no function results and a synchronous event. The simulator uses its spell catalog as its available data, not an external cache service.

## What it must do

- [ ] INFERRED simulator policy: a spell of the [client table](client-spell-table.md) emits the documented success event; an absent ID emits the failure event. Original `Spell:ContinueOnSpellLoad` listeners run only for successful requests.
- [ ] On Mists, Era and Anniversary the global `GetSpellDescription(spell)` gives the text of `C_Spell.GetSpellDescription`; `Classic/Spell.lua:47` calls it from load callbacks.
- [ ] An unresolved string identifier has no spell ID to publish; it returns no values. The simulator does not infer an ID from an unknown name.

## Implementation inventory

- `src/c_api/c_spell.rs` — catalog lookup, identifier resolution and event dispatch.

## Tests asserting this spec

- `tests/quest_async.rs` — original selected ObjectAPI success/failure callback behavior.

## Known gaps (current cycle)

- [ ] Native cache eviction, asynchronous misses, exact unresolved-string behavior, and native argument coercions are unverified.

## Out of scope

- Cache/network fetch simulation and spell eligibility or override policy.
