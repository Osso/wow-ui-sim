# Retail class stances

The shared class-change producer selects the active class's forms for the original Retail stance bar. `Blizzard_ActionBar/Shared/StanceBar.lua:27–44,61–75` reads the form list and each spell's icon. `Blizzard_APIDocumentationGenerated/SpellBookDocumentation.lua:931–934` declares `UPDATE_SHAPESHIFT_FORMS`.

## What it must do

- [ ] Selecting Warrior or Druid replaces the Paladin aura buttons with the class's forms. Selecting Paladin shows the auras that the player knows.
- [ ] Use the spell catalogue for icon and name. Battle, Defensive and Berserker Stance and Cat, Bear and Travel Form use the Retail spell IDs, not the Camelot rank IDs.
- [ ] INFERRED: The standard Retail scenario provides those forms in the simulator's order. Native learned-spell, specialization, level and talent gates are UNKNOWN.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `retail_stance_bar_selects_class_forms`.
