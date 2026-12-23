# Wrath combat text

## What it must do

- [ ] `Blizzard_CombatText` loads and shows messages. `CombatTextSetActiveUnit(unit)` records the tracked unit. VERIFIED consumer: `Blizzard_CombatText.lua:537`.
- [ ] Wrath has the math aliases `cos`, `sin`, `tan` and their relatives, with angles in degrees. VERIFIED consumers: `Blizzard_CombatText.lua:607`, `FrameXML/SparkleFrame.lua:128`. INFERRED: the definitions of later clients' `Compat.lua`.

## Implementation inventory

- `src/c_api/c_combat_text.rs`, `src/c_api/registration.rs`
- `src/wrath/compat_bootstrap.lua`

## Tests asserting this spec

- `tests/classic_combat_text_wrath.rs`
