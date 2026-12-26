# C_Spell.IsSpellPassive

VERIFIED (Retail TOC and source): This spec covers Retail's spell-passive query and its use by the original PlayerSpells action-bar eligibility helper.

**VERIFIED (R88i.14):** The native local result is false for identifier zero or a missing record; otherwise it tests mask 64 in the selected record. **UNKNOWN (R88i.14):** The exact DB2 table and field are not identified. **VERIFIED (Retail runtime TOC):** `Blizzard_PlayerSpells` is LoadOnDemand and lists `ClassTalents/Blizzard_ClassTalentUtil.lua`; that helper calls `C_Spell.IsSpellPassive` at line 183. **VERIFIED (`crates/sim-data/data/spells.rs`):** `SpellInfo` exposes `Attributes_9`, but R88i.14 does not map mask 64 to that field, so this API does not use it.

**VERIFIED (PTR 70493 source):** `SpellDocumentation.lua:982` declares the query. `Blizzard_SpellSearchUtil.lua:60` delegates to `ActionButtonUtil.lua:312`, which exempts passive spells from missing-action checks. **INFERRED:** PTR uses the Retail record and supplied mask contract. `tests/ptr_spell_search.rs` changes the mask for spell 35395 and checks both action-bar statuses.

## What it must do

- [x] VERIFIED (R88i.14): For Retail, return false for a zero identifier or an absent record.
- [x] VERIFIED (R88i.14): For an existing record, return true only when bit 64 is set; UNKNOWN (R88i.14): the exact table and field.
- [ ] INFERRED: bit 64 is that of `Attributes_0` in `SpellMisc` (difficulty 0) of the client. It agrees with the passive mark of all 351 entries of the Retail class books. The [client spell table](client-spell-table.md) has it.
- [ ] A mask of the host for a spell is before the table. The host map is empty by default.
- [ ] UNKNOWN (R88i.14): Keep full argument conversion, error, and event behavior unclaimed until evidence identifies them.

## How it works

- [Lua API architecture](../wiki/systems/lua-api.md)
- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `src/c_api/c_spell.rs` — Retail registration and mask query.
- `src/lua_api/state/sim_state.rs` and `src/lua_api/state.rs` — empty-default host mask input.
- `src/spell_lookup.rs` — `has_flag`, the attributes of the client table.
- `src/lua_api/workarounds/temporary/spell_metadata_defaults.rs` — retains unrelated metadata defaults and no longer provides the false-only method.

## Tests asserting this spec

- `tests/blizzard_player_spells_loads.rs` — original PlayerSpells consumer with passive, active, and absent spell fixtures; callable false/true overlays.
- `tests/c_spell_probes.rs` — zero-identifier result.
- `tests/spell_api.rs` — empty-default host input.
- `tests/client_spell_records.rs`, `tests/forever_spell_passive_consumer.rs` — attribute of the table, host mask first.

## Known gaps (current cycle)

- [ ] The exact native source table and field of mask 64 remain UNKNOWN (R88i.14).
- [ ] Full argument conversion, error, and event behavior remain UNKNOWN (R88i.14).
- [ ] INFERRED (simulator mapping): a "missing record" is a spell without a row in the client spell table.

## Out of scope

- VERIFIED (R88i.14): Other client profiles are out of scope because this evidence covers Retail 12.1.5 only.
