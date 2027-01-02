# Model-scene catalogue

`C_ModelInfo` gives the scenes, actors, actor displays and cameras of the tables of the active client. Actor script tags, positions, orientations, scales, origin flags and display rows are the exported values. An actor from an `<Actor>` template gets the methods of its `mixin` before its scripts run, so the stock `ModelSceneActorMixin` reads these fields. Both model-scene transition paths use these values; no 3D rendering is provided. `ModelSceneActor:SetAnimationBlendOperation` accepts documented `ModelBlendOperation` values 0 and 1 but does not render; other frame types do not expose it. Retail, PTR and WoW Forever `FrameAPIModelSceneFrameActorBaseDocumentation.lua:354–360`, and Mists, Era and Anniversary versions at `:349`, declare the method. Retail `ModelAnimationSharedDocumentation.lua:6–14` declares the enum. Wrath does not expose this method.

## Tables

`python3 tools/gen_model_scenes.py CLIENT --cache DIR` writes the complete table of one client from the wago.tools exports `UiModelScene`, `UiModelSceneActor`, `UiModelSceneActorDisplay` and `UiModelSceneCamera` to `crates/sim-data-profile/data/blizzard/model_scenes_<client>.rs`; `--check` compares without writing. The build and the hash of each export are in the `.provenance.json` file beside it. The Anniversary profile reads the Era table: it is the 1.15.9 client, not the 2.5.6 product that wago.tools names `wow_anniversary`.

- An ID without a row gives zero values, not one nil. VERIFIED for `GetModelSceneInfoByID`, `GetModelSceneActorInfoByID` and `GetModelSceneCameraInfoByID` on Forever 1.60.1.70707 (clean-room answer 487). INFERRED for the other clients and for `GetModelSceneActorDisplayInfoByID`; the stock documentation of all four has `MayReturnNothing`.
- No client gets scenes of another client. The Forever table lacks 309 (quest portrait), 641 (Perks celebration) and 727 (Allied Races), which stock Forever files name. VERIFIED: the local 1.60.1.71139 data have no such scene row either. A Forever quest offer with a creature portrait and no own scene therefore raises the stock Lua error (INFERRED native result).
- `GetQuestPortraitGiver` gives the scene ID as its fifth value, nil if the stored ID is 0. `A_Admin.SetQuestPortraitGiver` takes it as its last argument.

VERIFIED: the Retail rows for scene 309 contain camera 311 and actors 824 (`mount`) and 826 (`rider`), not a `player` actor. Retail `QuestFrame.lua:7,487,507–523` uses scene 309 by default and chooses the mount tag for a creature portrait without a mount. A supplied player portrait (`-1`) requires a scene with the appropriate player tag. Mists uses scene 865 (`Classic/QuestFrame.lua:11`).

`ModelSceneMixin:GetPlayerActor` tries the race labels and uses the `player` tag when they are absent.

## Cameras

VERIFIED in this section means clean-room answer 489 for Retail, Mists and Forever.

`GetModelSceneCameraInfoByID` gives the 15 documented fields of `UIModelSceneCameraInfo` from the row; `target` and `zoomedTargetOffset` are `Vector3DMixin` values. Stock `ModelSceneMixin` and `OrbitCameraMixin` make and move the camera object; the native `ModelScene` keeps only position, axes, clip values, field of view and light.

- `cameraType` is `"OrbitCamera"` for table value 0, the only value in the tables. VERIFIED. For another value the client gives an empty name and the start values of a camera; the generator stops there.
- Angles are in radians. VERIFIED from stock code: `Blizzard_CatalogShop_SharedUtil.lua:103` converts them with `math.deg`.
- `SetCameraOrientationByYawPitchRoll` turns the axes X (forward), Y ("right") and Z (up) by roll, pitch, yaw. VERIFIED, with +Y on the left of the screen.
- A new scene has its camera at (0, 0, 0), a field of view of 54 degrees, near 0.2 and far 100. VERIFIED. Its axes are X, Y and Z (INFERRED).
- `Project3DPointTo2D` gives x and y from the bottom left of the scene, with its effective scale included. For a = width / height, the vertical angle is the field of view divided by sqrt(1 + a * a), and the horizontal tangent is a times the vertical one. VERIFIED.
- The third value is (far - depth) / (far - near), without a clamp, and 0 for equal clip values. VERIFIED.
- A point behind the camera is reflected through the center, and its third value uses the negative depth. VERIFIED. A point at depth 0 is divided by 0: x and y are infinite, or NaN on the axis (INFERRED), the third value is far / (far - near). VERIFIED for the division.
- A scene without a valid rectangle gives no values, also not nil. VERIFIED.
- The projection uses the full frame. View insets and view translation do not change it; they are only stored for their getters. VERIFIED.
- A change of the camera or of the light direction asks for no new picture, because nothing draws it.

## Known gaps

3D rendering remains unsupported; no model loads, so `IsLoaded` of an actor is false and it has no bounding box; this catalogue does not claim full `C_ModelInfo` parity. Character-create APIs may store camera-profile and zoom state for Lua readback, but blur, camera-profile, model-dress and preview-gear visuals remain part of this permanent 3D gap; see [character-create blur](character-create-blur.md) and [character-create camera and preview state](character-create-visual-state.md).
