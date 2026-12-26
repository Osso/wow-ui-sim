# Method surface of the widget types

Each widget type exposes the methods of the same type in the native client, and no other method. Lua code tests for a method to find the kind of an object (`if frame.UpdateItemContextMatching then`), so an extra method changes the behavior of stock code.

## What it must do

- [x] Retail, PTR, Forever, Mists, Era and Anniversary give each object only the methods in the generated native list of its type and of the parents of that type.
- [x] A type name without a list is an error (`no native method list for widget type '...'`). The exceptions are the XML intrinsics before their template is loaded and `SimpleWindow`; they use the list of their `WidgetType`.
- [x] `ModelFFX`, `MapScene`, `UiCamera` and `TaxiRouteFrame` are native types that wowless does not list. `CreateFrame` accepts them. `ModelFFX` has the methods of `Model` and the others those of `Frame`. `ModelFFX` also has `AddCharacterLight`, `AddLight`, `AddPetLight` and `ResetLights`; on Retail, PTR and Forever `MapScene` also has `GetMaxCharacterSlotCount`, `GetModelDrawLayer`, `GetViewInsets`, `SetModelDrawLayer` and `SetViewInsets`. Source: `SimpleModelFFXAPIDocumentation.lua` and `SimpleMapSceneAPIDocumentation.lua` in the UI cache. The lights have no effect (3D is out of scope); the insets and the layer are kept. Evidence: `UI.xsd` of the six clients declares the tags; stock login screens use `ModelFFX` on all six and `MapScene` on Retail, PTR and Forever.
- [x] `CreateFrame` rejects a name that the client does not have. Era and Anniversary have no `ArchaeologyDigSiteFrame`, `QuestPOIFrame` and `ScenarioPOIFrame`; only Retail, PTR and Forever have `RadialProgress`.
- [x] On Retail, PTR and Forever, `CreateFrame` knows the type `Checkout` and `GetObjectType()` of that object returns `BlizzardCheckout`. **VERIFIED** (clean room answer 238). **INFERRED:** `CreateFrame("BlizzardCheckout")` fails.
- [x] `WorldFrame` has the methods of `Frame`.
- [x] Wrath has no native list. It keeps the hand-written exclusions in `wrath_filter.rs`.
- [x] A test compares each type with the native list. It accepts no extra method. The missing methods must be the rows of `crates/sim-data-profile/data/missing_methods/<client>.txt`: a new row and an outdated row both fail.
- [x] `self-test` expects the methods of the wowless data without the rows of that list and without the rows of `widget_method_corrections.tsv`. Another absent method, an extra method and an outdated row fail. It prints each type that it does not compare.
- [x] The methods of a type are on the index table of that type, not on each object.
- [x] A missing method gets a row only when the native list gains it. Do not add a row for a method that the simulator had.

## How it works

- [Method lookup and its history](../wiki/investigations/method-dispatch-refactor.md)

## Implementation inventory

- `tools/gen_widget_methods.py`, `crates/sim-data-profile/data/widget_method_corrections.tsv` — make the lists from the wowless data.
- `crates/sim-data-profile/data/widget_methods_<client>.rs` — the lists. Anniversary uses the Era list.
- `crates/sim-data-profile/src/missing_methods.rs` — the known absent methods of each type, for the test and for `self-test`.
- `crates/sim-data-profile/src/native_widget.rs` — lookup of a type and its inherited methods.
- `src/lua_api/methods/frame_metatable.rs` — one method table for each native type.
- `src/lua_api/methods/frame_metatable/wrath_filter.rs` — the Wrath exclusions.

## Tests asserting this spec

- `tests/method_diff_coverage.rs` — extra, missing and creatable types on the six clients with a list.
- `tests/widget_type_methods.rs` — method tests of stock code, unknown type names, native types that wowless does not list, and the types that Era does not have.
- `src/lua_api/methods/frame_metatable.rs` (unit test) — a type name without a list is an error.
- `crates/sim-data-profile/src/native_widget_tests.rs` — inheritance and case of the names.
- `src/self_test.rs` (unit test) — known, unknown and outdated absent methods.
- `tests/animation_transforms.rs` — transform methods are on the type.

## Known gaps (current cycle)

- [ ] The missing-method rows were made on 2026-12-25 from programs older than the filter, corrected by hand for the later method registrations. The first run of the test must confirm them.
- [ ] Seven client types are not in the wowless data. **INFERRED:** `ModelFFX`, `MapScene`, `UiCamera` and `TaxiRouteFrame` are four of them. The other names are unknown and `CreateFrame` rejects them like any unknown name.
- [ ] **UNKNOWN:** the own methods of `UiCamera` and `TaxiRouteFrame`. No generated documentation file names these types, so the methods are absent.
- [ ] **UNKNOWN:** the native value of `MapScene:GetMaxCharacterSlotCount()` (here 0), the sublayer of `GetModelDrawLayer()` (here 0), and the insets and layer before the first set call (here 0 and `ARTWORK`).
- [ ] **UNKNOWN:** whether the game (not the login screen) can create the four types. The wowless test suite calls `ModelFFX` "glue only".
- [ ] **UNKNOWN:** what `IsObjectType` of a `Checkout` accepts.
- [ ] `VectorGraphics` has a list on Retail, PTR and Forever, but no known way to create the object.

## Accepted errors of stock code

- `Blizzard_PhotoSharingBrowser.lua:66,73` calls `NavigateTo` on a `Browser`. Retail, PTR and Forever have no native `NavigateTo` (**VERIFIED**, clean room answer 238), and no file of the stock UI supplies it. **INFERRED:** the call is an error in the native client too. The simulator has no method and no stub for it.

## Out of scope

- Wrath parity: no source gives the 3.3.5a methods for each type.
- The behavior of the methods.
