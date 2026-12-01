# Forever class stances

Camelot 70707 `Blizzard_ActionBar/Shared/StanceBar.lua:23–46,61–78,128–138` displays forms from the active character. The original controller consumes `UPDATE_SHAPESHIFT_FORMS` (`Blizzard_ActionBarController/ActionBarController.lua:26–29,79–84`; generated `SpellBookDocumentation.lua:996`).

## What it must do

- [ ] Switching class must replace the form roster rather than retain the previous class's buttons and tooltip text. Warrior stance and Paladin aura buttons must display the current class's spell.
- **VERIFIED** source records: Forever 1.60.1.70707 `SkillLineAbility`, `SpellEffect`, `SpellShapeshiftForm`, `SpellLevels`, `SpellMisc` and `SpellName` from Wago Tools. Warrior candidates include Battle (2457), Defensive (71) and Berserker (2458) Stance; Paladin aura spell IDs use the Camelot rank chains, not Retail auras.
- **INFERRED** fixture policy (R88h141): class and unscaled character level select the modeled trainable forms and the last eligible rank. The array order is scenario policy. Native learned spells, quest unlocks, talent forms, and exact roster order remain **UNKNOWN**. Do not claim complete native membership based on a DB2 row.
- A tooltip set from a stance slot reports that rank's spell ID and name. The name must come from the modeled rank when the general spell catalog does not contain it.
- Other profiles keep their existing form inputs.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `stance_hover_follows_the_active_class`.
- `tests/tooltip_basic.rs`: `test_set_shapeshift_populates_spell_tooltip`.
