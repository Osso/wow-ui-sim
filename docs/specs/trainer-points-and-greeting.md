# Trainer: greeting, professions and points

## What it must do

- [ ] `GetTrainerGreetingText()` gives the greeting of the trainer, which the stock window shows. It is server text: `A_Admin.SetTrainerGreeting(text)` sets it and the default is a usual class trainer greeting.
- [ ] `GetNumPrimaryProfessions()` counts the primary professions that the character has; each that it unlearns goes.
- [ ] `UnitCharacterPoints("player")` gives the unspent talent points and the free places of the two primary professions. INFERRED: two zeros for another unit.
- [ ] `IsTrainerServiceLearnSpell(index)` gives 1 for a service and nil for a header. INFERRED: the second value, a pet spell, is nil because there is no pet trainer.
- [ ] Wrath: `GetTrainerServiceStepReq(index)` gives the name and the state of the step that the trainer needs, or nothing. `A_Admin.SetTrainerStep(name, isDone)` supplies it; the default is no step.

## Implementation inventory

- `src/c_api/trainer_service.rs`
- `src/lua_api/globals/real/classic_trainer.rs`

## Tests asserting this spec

- `tests/classic_class_trainer.rs`: `the_trainer_greets_and_knows_the_points_of_the_character`, `a_step_is_in_the_requirements`
- `tests/shared_classic_globals.rs`: `old_reads_use_the_state_of_the_simulator`
