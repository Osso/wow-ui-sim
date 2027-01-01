# ModelScene actor scripts and listing

Scripts of an XML `<Actor>` template, and the lists that contain an actor. Source of the script rules: clean-room answer 249 (Retail 12.1.5.70688, Mists 5.5.4.70631).

## What it must do

- [ ] **VERIFIED:** An actor has no `SetScript`, `GetScript`, `HasScript` or `HookScript`; a mixin can add its own.
- [ ] **VERIFIED:** XML installs exactly `OnLoad`, `OnUpdate`, `OnModelLoading`, `OnModelLoaded`, `OnModelCleared` and `OnAnimFinished`, without a Lua method. Another known script name is skipped with `Unknown script element`.
- [ ] **VERIFIED (Retail), UNKNOWN (Mists):** `OnLoad` runs after the XML of the actor is applied.
- [ ] **INFERRED (answer 663: UNKNOWN):** `GetChildren`, `GetNumChildren`, `GetRegions` and `GetNumRegions` of a scene do not contain its actors; only `GetActorAtIndex` and `GetNumActors` do. Sources: the Blizzard documentation gives `GetChildren` the return type `SimpleFrame`; Wowless keeps `Actor` objects in their own `actors` list, apart from `children` and `regions`.

## Tests asserting this spec

- `tests/wowless_lua_warnings.rs`: `actor_template_*`
- `tests/widget_methods_model_scene.rs`: `model_scene_actor_has_no_script_methods`, `model_scene_lists_an_actor_only_as_an_actor`

## Known gaps (current cycle)

- [ ] `inherits` of an `<Actor>` template is not applied, so `inherit` on its scripts has nothing to join. No stock file of the seven clients uses it.
