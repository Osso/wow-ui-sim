# ModelScene actor scripts

Scripts of an XML `<Actor>` template. Source: clean-room answer 249 (Retail 12.1.5.70688, Mists 5.5.4.70631).

## What it must do

- [ ] **VERIFIED:** An actor has no `SetScript`, `GetScript`, `HasScript` or `HookScript`; a mixin can add its own.
- [ ] **VERIFIED:** XML installs exactly `OnLoad`, `OnUpdate`, `OnModelLoading`, `OnModelLoaded`, `OnModelCleared` and `OnAnimFinished`, without a Lua method. Another known script name is skipped with `Unknown script element`.
- [ ] **VERIFIED (Retail), UNKNOWN (Mists):** `OnLoad` runs after the XML of the actor is applied.

## Tests asserting this spec

- `tests/wowless_lua_warnings.rs`: `actor_template_*`
- `tests/widget_methods_model_scene.rs`: `model_scene_actor_has_no_script_methods`

## Known gaps (current cycle)

- [ ] `inherits` of an `<Actor>` template is not applied, so `inherit` on its scripts has nothing to join. No stock file of the seven clients uses it.
