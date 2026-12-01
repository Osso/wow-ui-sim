# Client scene visibility

`C_ClientScene.IsSceneTypeActive` reads the host's active scene types. Retail 70783 and Forever 70707 `ClientSceneDocumentation.lua:10–59` declare the optional type, Boolean result, synchronous notifications and named scene types.

## What it must do

- [x] Without a type, return true if any scene type is active. With a type, return true only for that active type. The result does not depend on which type last changed.
- [x] The original scene visibility manager keeps the target frame visible for a default scene, hides it for a minigame scene, and restores it when the minigame ends.
- [x] `A_Admin.SetClientSceneActive(type, active)` is a Retail/Forever host input. INFERRED simulator policy: commit each changed type before firing its `CLIENT_SCENE_OPENED(type)` or `CLIENT_SCENE_CLOSED()` notification.

## How it works

- [Retail map and service observations](../wiki/investigations/retail-map-and-service-observations.md#client-scene-visibility)

## Implementation inventory

- `src/c_api/c_client_scene.rs` — active type membership, query and host update.

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs` — the original XML manager handles scene events and applies the unit-frame filter.

## Known gaps (current cycle)

- [ ] Unchanged membership emits no event.
- [ ] R88h140 verifies the optional-filter predicate on 70688. Native coexistence in actual play and replacement event order remain UNKNOWN. No native transition policy is inferred from the host setter.

## Out of scope

Scene playback and 3D content.
