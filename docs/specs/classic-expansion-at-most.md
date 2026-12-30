# Classic expansion predicates

`ClassicExpansionAtLeast(expansionLevel)` and `ClassicExpansionAtMost(expansionLevel)`. Evidence: clean-room answer 413, part 3.

## What it must do

- [ ] VERIFIED: on Retail, PTR and Forever `ClassicExpansionAtLeast` gives true and `ClassicExpansionAtMost` gives false for each accepted level.
- [ ] VERIFIED for Mists, INFERRED for Wrath, Era and Anniversary: they compare the level with the expansion of the client.
- [ ] VERIFIED: a number or a numeric text from 0 to 4294967295 is accepted. The fraction is cut off.
- [ ] VERIFIED: nil or no argument gives the usage text; another value gives `outside of expected range 0 to 4294967295` and the usage text.
- [ ] A secret level needs an untainted caller.
- UNKNOWN: the value of `GetClassicExpansionLevel()` on Retail and PTR; the simulator gives 10.

## Implementation and tests

- `src/lua_api/globals/stubs/global_stubs.rs`, `src/lua_api/workarounds/temporary/client_info_defaults.rs`
- `tests/classic_expansion_at_most.rs`
