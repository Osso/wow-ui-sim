# Faction choice of a neutral player

A Pandaren starts without a faction and joins one in the window `DestinyFrame`.

## What it must do

- [ ] `SHOW_FACTION_SELECT_UI` opens the window (stock code). `A_Admin.FireEvent` sends it; the simulator has no quest that does.
- [ ] `NeutralPlayerSelectFaction(1)` joins the Horde and `(2)` the Alliance (arguments of `DestinyFrame.xml`). The reply comes after the call: `UNIT_FACTION("player")`, then `NEUTRAL_FACTION_SELECT_RESULT(true)`. INFERRED: this order.
- [ ] INFERRED: a player who has a faction, and any other number, get `NEUTRAL_FACTION_SELECT_RESULT(false)`.
- [ ] Everything that reads the faction of the player uses the choice (`PlayerState::faction`): `UnitFactionGroup`, PvP, garrison, spell texts.
- [ ] `A_Admin.SetPlayerRace` clears the choice.
- Wrath has no neutral race and no such function.

## Implementation inventory

- `crates/sim-quests/src/lua_api/globals/real/neutral_faction.rs`
- `crates/sim-base/src/lua_api/state_types/character_world.rs`: `PlayerState::faction`

## Tests asserting this spec

- `tests/mists_windows.rs`

## Known gaps

- The choice does not change the reputations of the scenario.
