# Wrath globals over shared models

## What it must do

- [ ] A Wrath global reads or changes the same simulator model as the function of the other clients. It keeps no state of its own.
- [ ] Arguments and return order are those of the Wrath FrameXML consumer.
- [ ] A global that has the same arguments and returns as a `C_*` function is an alias of it. A missing `C_*` function stops the start with an error.
- [ ] `ShowingCloak()` and `ShowingHelm()` give 1 or nil. `ShowCloak(value)` and `ShowHelm(value)` accept "1" and "0"; "0" hides the item. VERIFIED consumer: `InterfaceOptionsPanels.xml:588-606`. INFERRED: "0" hides, because the option panel passes it for "off".
- [ ] A change fires `PLAYER_FLAGS_CHANGED` with "player". INFERRED from the consumer at `InterfaceOptionsPanels.xml:601`.
- [ ] `CheckButton:SetChecked` accepts the strings "1", "true", "0" and "false" on Wrath. VERIFIED consumers: `InterfaceOptionsPanels.xml:589,628`, `SpellBookFrame.lua:405-412`. Other clients keep their behavior.
- [ ] `UnitDefense(unit)` gives the skill and a modifier of 0; the model has no defense rating. `GetCombatRating` uses the numbers of `PaperDollFrame.lua:9-33`: crit 9-11, haste 18-20. Hit (6-8) is 0. VERIFIED numbers. `GetMaxCombatRatingBonus` gives 33 (INFERRED resilience cap).
- [ ] `GetTitleName(index)` gives only the name, and `IsTitleKnown(index)` gives 1 or 0. VERIFIED consumers: `PaperDollFrame.lua:2605-2608`. A second return went to `strtrim` as the letters to remove ("he Patien").
- [ ] The game scenario supplies skills, reputation, currency and companions for the character pane (`state/shipped_scenario/wrath.rs`). Professions are not in the skill list.
- [ ] Reputation and skill lists show only the rows that no collapsed header hides. A selection stays on its faction or skill. `SetFactionInactive` moves a faction to an "Inactive" header at the end; `SetFactionActive` returns it. A change fires `UPDATE_FACTION` or `SKILL_LINES_CHANGED` (INFERRED from the consumers).
- [ ] `CallCompanion` and `DismissCompanion` change the shared mount model or the active critter, and fire `COMPANION_UPDATE` with the type. INFERRED: no cast time. `PickupCompanion` puts the spell on the cursor.

## How we count what is left

`python3 tools/wrath_missing_globals.py --help`. The scan finds capitalized global calls in the Wrath FrameXML and add-ons that no vendor file defines, and checks each name in a running program. It can contain dead vendor code and false names.

## Implementation inventory

- `src/lua_api/globals/real/wrath_globals/mod.rs`: registration, `flag`, `flag_argument`, aliases
- `character.rs`, `world_trade.rs`, `social_quest.rs`: one file for each panel group

## Tests asserting this spec

- `tests/wrath_option_toggles.rs`
- `tests/wrath_character_pane.rs`
