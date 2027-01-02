# Method surface of the widget types

Each widget type exposes the methods of the same type in the native client, and no other method. Lua code tests for a method to find the kind of an object (`if frame.UpdateItemContextMatching then`), so an extra method changes the behavior of stock code.

## What it must do

- [x] Retail, PTR, Forever, Mists, Era and Anniversary give each object only the methods in the generated native list of its type and of the parents of that type.
- [x] A type name without a list is an error (`no native method list for widget type '...'`). The exceptions are the XML intrinsics before their template is loaded and `SimpleWindow`; they use the list of their `WidgetType`.
- [x] `ModelFFX`, `MapScene`, `UiCamera` and `TaxiRouteFrame` follow the section below.
- [x] `CreateFrame` rejects a name that the client does not have. Era and Anniversary have no `ArchaeologyDigSiteFrame`, `QuestPOIFrame` and `ScenarioPOIFrame`; only Retail, PTR and Forever have `RadialProgress`.
- [x] Wrath has no `ModelScene`: `CreateFrame` rejects it and an XML element makes no frame. **INFERRED**: the `UI.xsd` of 3.3.5a does not declare the type and no Wrath UI file names it.
- [x] On Retail, PTR and Forever, `CreateFrame` knows the type `Checkout` and `GetObjectType()` of that object returns `BlizzardCheckout`. **VERIFIED** (clean room answer 238). **INFERRED:** `CreateFrame("BlizzardCheckout")` fails.
- [x] `WorldFrame` has the methods of `Frame`.
- [x] Wrath has no native list. It keeps the hand-written exclusions in `wrath_filter.rs`.
- [x] A test compares each type with the native list. It accepts no extra method. The missing methods must be the rows of `crates/sim-data-profile/data/project/missing_methods/<client>.txt`: a new row and an outdated row both fail.
- [x] `self-test` expects the methods of the wowless data without the rows of that list and without the rows of `widget_method_corrections.tsv`. Another absent method, an extra method and an outdated row fail. It prints each type that it does not compare.
- [x] The methods of a type are on the index table of that type, not on each object.
- [x] A missing method gets a row only when the native list gains it. Do not add a row for a method that the simulator had.

- [ ] Forever has the methods of Retail 12.0.0 to 12.1.0 that its native list names: `ClearScripts`, `IsRolesetFiltered`, `ResizeToBoundsRect`, `SetVertexColorFromBoolean`, the countdown formatter of a Cooldown, smooth scaling and `SetDesaturateEmbeddedTextures` of a font string, and `GetModelUnitGUID` of an actor. The actor methods without 3D effect absorb the call.

### IsObjectType

- [ ] `IsObjectType` accepts, in any case, the name that `GetObjectType` returns and the names of the native parents: `Object` for every object, `Region`, `SimpleRegion` for textures, lines and font strings, `Texture` for lines and mask textures, `Scale` and `Translation` for the line animations. An animation, an animation group, a control point and a model scene actor are no `Region` and no `Frame`. INFERRED from the wowless data of Retail and Forever; the other clients follow their own list. Wrath has no list and keeps its old rules.
- [ ] A `Checkout` accepts `BlizzardCheckout`, `Frame`, `Region` and `Object`, but not `Checkout` (INFERRED, the same data).

### Models and actors

No model loads and nothing is drawn (a permanent gap). A value that Lua sets must read back.

- [ ] A new `DressUpModel` and a new actor have `GetAutoDress()` true and `GetObeyHideInTransmogFlag()`, `GetUseTransmogChoices()` and `GetUseTransmogSkin()` false (wowless data of Retail and Forever). `SetDoBlend(false)` is kept.
- [ ] `GetViewTranslation`, `GetModelDrawLayer`, `GetAnimation`, `GetAnimationVariation`, `GetSpellVisualKit`, `IsUsingCenterForOrigin`, `GetAnimationBlendOperation` (`Anim` for a new actor) and `GetModelPath` return the last set value.
- [ ] A `DressUpModel` has the transmog preview of an actor. INFERRED: `Dress` and `DressPlayerSlot` put the appearances of the equipment of the player into the preview.
- [ ] INFERRED: a method that reports the success of a load or of an attachment returns false: `AttachToMount`, `DetachFromMount`, `SetModelByHyperlink`, `SetPlayerModelFromGlues`, `SetFrontEndLobbyModelFromDefaultCharacterDisplay`, `ReleaseFrontEndCharacterDisplays`. `CalculateMountScale` returns 1, `GetMaxBoundingBox` nothing. `SetModelByPath` keeps the asset and returns true.

### Other types

- [ ] INFERRED: `QuestPOIFrame:DrawAll()` draws the areas of each quest in the log; `GetNumTooltips()` is the count of the last `UpdateMouseOverTooltip`. The simulator draws each supplied polygon as it is, so `EnableMerging`, `EnableSmoothing`, `SetMergeThreshold` and `SetNumSplinePoints` change nothing. Known gap: the client merges two areas of one quest by default, when more than a quarter of the corners of the smaller one is inside the other (VERIFIED, answer 651m); no stock file changes this. `GetScenarioTooltipText()` is nil.
- [ ] `OffScreenFrame:GetMaxSnapshots()` is 1 on a new frame (wowless data) and then the set value. The simulator takes no snapshot: `TakeSnapshot()` is 0, no ID is valid, and `ApplySnapshot` returns false. `UsesNPOT()` is true. Both give nil to an add-on and report the refused call (VERIFIED, answer 651m).
- [ ] `FogOfWarFrame` returns the set background and mask texture, a file ID as a number and a path as a string. INFERRED: an atlas replaces the texture, and a texture the atlas.
- [ ] A `Browser` loads no page, so its history, cookie, ticket and link methods do nothing.
- [ ] `SetSmoothProgress` sets the value of `GetSmoothProgress` until the next step of the animation, without a limit of 0 to 1. A value that is no finite number raises the usage text (VERIFIED, answer 651m).

- [ ] `FontString:FindCharacterIndexAtCoordinate(x, y)` returns the one-based byte of the letter under the point in the text with its escapes, and whether the point is on that row. A point outside gives the nearest row, and there the first letter or the place after the last one. Without text it returns nothing. `x` and `y` are in units of the FontString from the bottom left of the screen (VERIFIED, answer 651m).
- [ ] `FontString:CalculateScreenAreaFromCharacterSpan(left, right)` returns one `{left, bottom, width, height}` for each row, from the bottom left corner of the FontString, without the letter `right`; a span of equal places has no width. A reversed span or one past the text gives nil (VERIFIED, answer 651m). An inline icon has no width in both methods.
- [ ] No blip is drawn on the `Minimap`, so `SetUsingSoftCursor` and `UpdateMouseoverAtPoint` (PTR, Forever) hover nothing.

### ModelFFX and MapScene

wowless does not list these two native types. The source of each label is clean room answer 273.

- [x] `ModelFFX` has the methods of `Model` and accepts `IsObjectType("Model")`. **VERIFIED** for Retail, PTR, Forever and Mists; **INFERRED** for Era.
- [x] Its own methods are `AddCharacterLight`, `AddLight`, `AddPetLight` and `ResetLights`. **VERIFIED** for Retail and PTR. **VERIFIED** for Forever, Mists and Era that the four names exist; **INFERRED** that they are the complete list there.
- [x] An `Add…Light` method needs an index position (nil or a number that is not negative) and a table with `point`, else it raises its usage text. **VERIFIED** for Retail; **INFERRED** for the other clients. No light is stored, because 3D is out of scope.
- [x] `MapScene` has the methods of `Frame`, not of `Model`. **VERIFIED** for Retail.
- [x] Its own methods are `GetMaxCharacterSlotCount`, `GetModelDrawLayer`, `GetViewInsets`, `SetModelDrawLayer` and `SetViewInsets`. **VERIFIED** for Retail and PTR; Forever has the same five names. The slot count is 4 (**VERIFIED** for Retail). A new object has the layer `ARTWORK`, the sublayer 0 and the insets 0, 0, 0, 0 (**VERIFIED**).
- [x] `SetModelDrawLayer(nil)` is an error (**VERIFIED**). The error text is ours; the native text is **UNKNOWN**.
- [x] The client creates both types only at the login and character screens. **VERIFIED** for `ModelFFX` on Retail, PTR, Forever and Mists, and for `MapScene` on Retail, PTR and Forever. Mists has no `MapScene` (**VERIFIED**), and Era has none (**INFERRED**). The screen rule of Era is **UNKNOWN**; the simulator uses the same rule there. Anniversary and Wrath were not examined (**UNKNOWN**) and are treated as Era.
- [x] In game, `CreateFrame` raises `Unknown frame type`. **VERIFIED** for Retail; **INFERRED** for the other clients.
- [x] No client creates `UiCamera` or `TaxiRouteFrame`; `CreateFrame` rejects them. **VERIFIED** for Retail, PTR, Forever and Mists that they are not frame types; **INFERRED** for Era.
- [x] An XML element of a type that the client cannot create makes no frame and no Lua error, and the simulator logs `Unable to create frame type: <name>`. **INFERRED**.

## How it works

- [Method lookup and its history](../wiki/investigations/method-dispatch-refactor.md)

## Implementation inventory

- `tools/gen_widget_methods.py`, `crates/sim-data-profile/data/project/widget_method_corrections.tsv` — make the lists from the wowless data.
- `crates/sim-data-profile/data/third-party/wowless/widget_methods_<client>.rs` — the lists. Anniversary uses the Era list.
- `crates/sim-data-profile/src/missing_methods.rs` — the known absent methods of each type, for the test and for `self-test`.
- `crates/sim-data-profile/src/native_widget.rs` — lookup of a type and its inherited methods.
- `crates/sim-base/src/lua_api/methods/frame_metatable.rs` — one method table for each native type.
- `crates/sim-base/src/lua_api/methods/frame_metatable/wrath_filter.rs` — the Wrath exclusions.

## Tests asserting this spec

- `tests/frame_creation.rs` (`wrath_has_no_model_scene`) — Wrath rejects `ModelScene`.
- `tests/method_diff_coverage.rs` — extra, missing and creatable types on the six clients with a list.
- `tests/widget_type_methods.rs` — method tests of stock code, unknown type names, native types that wowless does not list, and the types that Era does not have.
- `crates/sim-base/src/lua_api/methods/frame_metatable.rs` (unit test) — a type name without a list is an error.
- `crates/sim-data-profile/src/native_widget_tests.rs` — inheritance and case of the names.
- `src/self_test.rs` (unit test) — known, unknown and outdated absent methods.
- `tests/animation_transforms.rs` — transform methods are on the type.

## Known gaps (current cycle)

- [ ] The missing-method rows were made on 2026-12-25 from programs older than the filter, corrected by hand for the later method registrations. The first run of the test must confirm them.
- [ ] Seven client types are not in the wowless data. **INFERRED:** `ModelFFX` and `MapScene` are two of them. The other names are unknown and `CreateFrame` rejects them like any unknown name.
- [ ] **UNKNOWN:** the native result of `MapScene:SetModelDrawLayer` for a layer name that does not exist (here the layer stays).
- [ ] `VectorGraphics` has a list on Retail, PTR and Forever, but no known way to create the object.

## Accepted errors of stock code

- `Blizzard_PhotoSharingBrowser.lua:66,73` calls `NavigateTo` on a `Browser`. Retail, PTR and Forever have no native `NavigateTo` (**VERIFIED**, clean room answer 238), and no file of the stock UI supplies it. **INFERRED:** the call is an error in the native client too. The simulator has no method and no stub for it.

## Out of scope

- Wrath parity: no source gives the 3.3.5a methods for each type.
- The behavior of the methods.
