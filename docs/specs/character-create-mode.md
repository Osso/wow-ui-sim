# Character-Create Mode Input

`C_CharacterCreation.SetInCharacterCreate` supplies the character-creation mode flag used by the Glue character-create screen. The cached Forever consumer is `Blizzard_CharacterCreate/Camelot/Blizzard_CharacterCreate.lua` in `CharacterCreateMixin:OnShow` and `OnHide`.

## What it must do

- [ ] Forever registers the setter through the Glue API installer chain; the Game installer chain does not register it. Glue-only visibility is INFERRED because cross-environment Lua table copying is UNKNOWN.
- [ ] The setter requires one argument and uses Lua truthiness: `false` clears the mode; `true`, zero, strings, and tables set it. Missing or nil raises `Usage: C_CharacterCreation.SetInCharacterCreate(inCharacterCreate)`.
- [ ] The setter returns no values, raises for inaccessible secret arguments, and fires no named event.
- [ ] The setter updates the modeled `in_character_create` flag and has no effect when the requested state is already active. On a false-to-true entry, it also clears the R41 altered-form choice; see [character-create altered form](character-create-altered-form.md).
- [ ] VERIFIED (Retail 12.1.5.70688, PTR 12.1.7.70668, Forever 1.60.1.70707): a rebuilt preview asks for the class intro. A new race, a new sex, each successful class selection (also of the same class), `ResetCharCustomize` and the false-to-true entry set one pending signal. The same race or sex, `SetCustomizationChoice` and `SetCharacterCreateType` do not set it.
- [ ] VERIFIED: a later update, never the call, sends `CHAR_CREATE_BEGIN_ANIMATIONS` without arguments and clears the signal. INFERRED: a signal that is still pending when character creation is left is dropped at that update.
- [ ] A new race, class or sex drops the visual kits and the auxiliary models of the old preview.
- [ ] VERIFIED: Mists has neither intro event; the older clients get none here.
- [ ] Retail uses the same handler behavior. The simulator exposes the modeled setter on Glue screens only.

R27 native probe: Forever's Glue registration, argument truthiness, error behavior, return count, mode-flag mutation, repeated-state no-op, and absence of named events are VERIFIED for build 1.60.1.70707. Retail's handler pattern is VERIFIED for build 12.1.5.70688. PTR's handler exists, but its registration location is UNKNOWN; the simulator retains its prior user-approved PTR registration.

## How it works

- [Addon loading pipeline](../addon-loading-pipeline.md)
- [Event system](../event-system.md)

## Implementation inventory

- `src/c_api/c_character_creation.rs`: implements the mode setter and Glue-screen registration.
- `src/c_api/c_character_creation/preview_intro.rs`: the pending signal and the event of the class intro.
- `src/lua_api/env_runtime.rs`: updates the C API surface when the selected screen changes.
- `src/lua_api/workarounds/temporary/character_create_defaults.rs`: retains the existing PTR registration path while using the shared setter.

## Tests asserting this spec

- `tests/glue_character_select.rs::character_create_mode_is_glue_only_and_uses_lua_truthiness`: checks screen-specific publication, accepted truthy values, no return values, errors, state changes, and no event.
- `tests/character_creation_modern_glue.rs`: checks which calls ask for the intro, that one event comes at the next update, and that a new preview drops the old kits.
- `tests/glue_character_select.rs::each_class_plays_its_intro_without_an_error` and `::retail_druid_animation_creates_and_destroys_its_auxiliary_model`: run the stock class animations.
- `tests/character_create_altered_form.rs`: checks the mode-entry altered-form reset.
- `tests/glue_character_select.rs::character_select_screen_shows_character_select_not_login`: loads the original Glue consumers, including the CharacterCreate screen transition.

## Known gaps (current cycle)

- [ ] `CHAR_CREATE_ANIM_KIT_FINISHED(animKitID, spellVisualKitID)` is not sent: the simulator has no kit lifetimes. `PlayAnimKitOnCharacter` never asks for it (VERIFIED). So the stock screen stays in the first class animation: it starts no idle animation and no repeat, and the druid and demon hunter models stay hidden.
- [ ] Native entry/exit reset targets other than the R41 altered-form choice remain UNKNOWN. Do not invent scene, selection, or customization resets.
- [ ] PTR registration location is UNKNOWN; keep the existing user-approved registration path.
- [ ] Targeted Forever tests remain pending slot 3 admission.

## Out of scope

- Modeling the 3D creation scene, selected race/class preview state, customization choices, or helper side effects without corresponding simulator inputs.
