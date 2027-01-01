# Character service assignments

`C_CharacterServices.AssignFCMDistribution`, `AssignNameChangeDistribution`, `AssignRaceOrFactionChangeDistribution` and `AssignHCTDistribution` use a character service that the account owns: a free transfer, a new name, a new race or faction, a hardcore transfer.

## What it must do

- [ ] Every client except Wrath has the first three functions, in the game and on the Glue screens. PTR and Forever also have `AssignHCTDistribution`. VERIFIED on Retail 70688 and Forever 70707 (clean room answer 552); PTR and Classic have the names in the wowless captures.
- [ ] The simulator has no such service. A call with right arguments returns `true, 0` (argument error, no client token) and sends no event. VERIFIED on Retail and Forever; INFERRED on PTR and Classic. The validate-only flag does not change this.
- [ ] A missing or wrong argument is a usage error. The two destination accounts and the destination realm of a free transfer can be nil.
- [ ] `AssignPCTDistribution` (paid transfer) follows the same rules (INFERRED from the free transfer and the stock callers); PTR and Forever pass a super district before the validate-only flag. `AssignUpgradeDistribution` changes nothing and returns nothing, as the account has no upgrade (INFERRED).
- [ ] Forever has a surname after the character name (VERIFIED). PTR has it too (INFERRED: its stock Lua passes it). Retail and Classic do not.
- [ ] An addon that calls one of them gets zero values and `ADDON_ACTION_FORBIDDEN`. VERIFIED on Retail and Forever that the call gives zero values; INFERRED on the others.

## Implementation inventory

- `crates/sim-social/src/c_api/c_character_services/assignments.rs`
- `src/lua_api/globals/real/protected_globals.rs`

## Tests asserting this spec

- `tests/c_character_services_probes.rs`: `an_assignment_without_a_service_is_an_argument_error_without_a_token`
