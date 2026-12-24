# Animation factory

`SimpleAnimGroup:CreateAnimation(animationType?, name?, templateName?)` returns an owned animation. Both pinned revisions have the same optional arguments; PTR adds an `AddAnimations` forbidden-aspect check. [Pinned register](../../data/patch-api/sources/12.1.5-register.json). The factory uses the requested animation type and resolves the template as an XML node; see [item 43 evidence](../wiki/systems/xml-template-system.md#createanimation-inherited-nodes-item-43).

## What it must do

- [ ] XML `AnimationGroup` instances bind an inherited `parentKey` on the owning region when the instance supplies no key. An explicit instance key takes precedence. This is separate from publishing a virtual template's name.

- [ ] `childKey`/`SetChildKey` is a dotted key path from the group owner. `targetKey`/`SetTargetKey` is a dotted key path from the animation: `$parent` is the group and `$parent.$parent` its owner. Both setters return `true` and store the path; a missing or nil argument raises an error and keeps the old target. A template can name a child that is created later. A missing parent, a last object that is not a region (`SetTargetKey("Missing")` stays at the animation) or an empty key gives no target, `GetTarget()` returns nil and nothing is animated. Vendor consumer: `Blizzard_UIPanels_Game/Classic/LootFrame.xml:160-184`.
- [ ] The path walk of `childKey`, `targetKey` and anchor `relativeKey` (VERIFIED, clean-room answer 204 A): `$parent` is a case-insensitive match of the first seven characters of a segment. Each other segment is a raw field read, without `__index`. The accepted value is a table whose raw `[0]` is a frame identity, also a copy of it. A missing field or another value stops the walk at the last object: `SetChildKey("Missing")` animates the owner. `$parent` without a parent, or a step from a normal object into a forbidden object with full lockdown, gives no result. The walk does not search native slots.
- [ ] XML `target` is one global name: a leading `$parent` becomes the name of the nearest named ancestor ("Top" without one), then one raw global read (VERIFIED, answer 204 A). A value that is not a region keeps the previous target (UNVERIFIED). `SetTargetName` does the same (INFERRED).
- [ ] Retail reads a second field table that tainted code cannot access before the normal fields (VERIFIED, answer 204 A). Not modeled.
- [x] Omitted/nil type and name create distinct generic animations with order one and duration zero; explicit type/name and group ownership are retained.
- [x] Named instances advance on the owner's ordered timeline and deliver their own completion callback once.
- [x] Register top-level virtual animation definitions, including typed animation tags, without creating runtime objects or publishing template names as globals.
- [x] Resolve XML `inherits` parent-first, left-to-right, and apply inherited properties before instance overrides.
- [x] `CreateAnimation` and `CreateAnimationGroup` take one literal virtual template name. They do not split comma-separated names into a list. A group instance gets the template's looping mode and child animations without publishing its declaration's name or parent key.
- [x] Preserve requested runtime type, name, and owner. Template `name`, `virtual`, and `parentKey` do not replace instance identity.
- [x] Apply timing, alpha, flipbook, supported target configuration, KeyValues, and Scripts before a single `OnLoad` invocation. Inline instance parent keys are bound before that callback; inherited script chaining follows existing loader rules.
- [x] Match the literal template name case-insensitively for ASCII; do not trim it. A registered Frame node is valid without changing the requested animation type.
- [x] Reject a missing node or a node already active on entry before allocation, global publication, or append. The exact errors are `<Group>:CreateAnimation(): Couldn't find inherited node "NAME"` and `<Group>:CreateAnimation(): Recursively inherited node "NAME"`. Use the group name or `AnimationGroup` for an unnamed group. When formatting is tainted, append `\nLua Taint: SOURCE`.
- [x] Append before applying inherited properties. A missing inherited descendant queues `Couldn't find inherited node: NAME` through the simulator warning queue, does not raise, and continues; an active node queues `Recursively inherited node: NAME` and skips that edge. Both keep the appended animation.
- [x] Publish a named animation to the ordinary global before applying inheritance only when that global is nil; keep an existing non-nil global value.
- [x] Accept a named virtual XML `<Font>` declaration as a factory template node; the requested animation type still selects the instance class.
- [x] On Retail and Forever, `GetTarget()` returns the group owner by default, the assigned region after `SetTarget(region)`, or one nil if the effective target is absent. A valid Frame or Texture assignment returns one true and affects playback. Missing, nil, non-table, and wrong-type targets error without replacing the current target. Clean-room item 40a–c: Retail getter `0x144981000` and parser `0x1408e10e0`; Forever getter `0x144dea270` and parser `0x1408b78d0`. Caller-specific prefixes and protected arguments are unverified.
- [x] Clear the animation registry with other template registries when creating a fresh environment.
- [x] Preserve inline XML animations and inherited animation-group templates on PTR and earlier retail.

## How it works

- [Animation query lifecycle](animation-query-lifecycle.md)
- [Addon loading](../addon-loading-pipeline.md)
- [XML templates](../xml-template-system.md)

### Animation ancestry

Registered animation instances satisfy `IsObjectType("Animation")` while
`GetObjectType()` returns their exact subtype. The query uses registered instance
identity and excludes animation groups, control points and frame lookalikes.
Forever's captured hierarchy places `Translation` under `TranslationBase` and
`Animation`. The selected 70707 AuraContainer checks the base type during adoption.
[Captured Forever type hierarchy](https://github.com/wowless/wowless/blob/69a3654e08305de6fd5ce3533faf7e5597135109/data/products/wow_classic_beta/uiobjects.yaml)

**VERIFIED (clean-room item 43b, Retail 70688 / Forever 70707):** Missing-parent branches `0x14055701b` / `0x14056a64b`, global nil-check/store `0x14056509a–0x14056510d` / `0x14057839a–0x14057840d`, and inherited-node registries for virtual Fonts `0x14484bd10` / `0x1448ab0b0` support these requirements. The [item 43 wiki table](../wiki/systems/xml-template-system.md#createanimation-inherited-nodes-item-43) records the full address pairs. Delivery through the simulator warning queue is INFERRED; severity is unmodeled.

## Implementation inventory

- `crates/sim-xml/src/animation_templates.rs`: typed virtual-animation registry, virtual Font factory lookup, and checked inline inheritance resolution.
- `crates/sim-xml/src/types_animation.rs`, `crates/sim-xml/src/types.rs`: animation attributes/children and top-level typed tags.
- `src/loader/xml_file.rs`: registration of virtual animation declarations.
- `src/loader/helpers_anim.rs`: shared property, key-value, script, and inline-instance application.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/templates.rs`: check the entry before allocation; resolve inheritance and apply properties to the registered instance.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/creation.rs`: optional-template factory integration and named-instance publication.
- `src/lua_api/frame/methods/button_anchor_hierarchy/shared.rs`: named-child global publication; `CreateAnimation` keeps occupied ordinary globals.

## Tests asserting this spec

- [Animation identity](../../tests/animation_object_type.rs) — subtype checks and
  adoption by the selected Blizzard `CustomAuraButton`, including ownership and
  forbidden-object partitioning.
- `tests/animation_factory.rs`: retained real TOC/XML regression, optional arguments, named lifecycle.
- `tests/animation_factory_templates.rs`: exact entry errors, no append or global binding on entry failure, missing-descendant continuation with queued status and nil-only global publication, virtual Font acceptance, Frame acceptance, traversal-cycle append and warning, literal name matching, and inherited properties and script behavior.
- `tests/wowless_loader_templates.rs`: names with spaces match only when the lookup preserves those spaces; group error policy stays separate.
- `tests/animation_set_target.rs`: default and explicit target identity, error diagnostics, unchanged state after rejection, and explicit-target playback.
- `tests/xml_animation_group_onload.rs`, `tests/animation_group.rs`: existing regressions.

Focused proof at `61eb0d358`: **93 passed per profile** (PTR and earlier retail), with no failures or compiler warnings. The retained `8819650b5` fixture and expanded tests first failed on missing template application. A second RED test established missing global KeyValues and update-script application before reusing the existing XML value formatter and binding `OnUpdate`.

```text
cargo test --test integration --offline --no-default-features --features sound,gui,client-<profile> -- animation_factory:: animation_factory_templates:: animation_anim:: animation_group:: animation_group_state:: animation_query_lifecycle:: animation_set_parent:: anim_target_visibility:: xml_animation_group_onload:: xml_parsing_animations:: --nocapture
```

Profiles ran separately. Logs: `/tmp/animation-templates-61eb0d358-{ptr,retail}.log`. Commands/revision/scope: `/tmp/animation-templates-proof-ledger.json`. Root `cargo fmt` ran before code commits. No broad/check/readability/artifact gates ran.

## Audit credit boundary

The PTR `changed:SimpleAnimGroup.CreateAnimation` row is best-effort/behavioral from committed code/test/spec review at `df07f0c37` over implementation commits `b171612210` and `61eb0d358`. That historical credit covers the ordinary factory, supported XML fields and scripts, isolation, and PTR/earlier-retail behavior. The item 43 tests cover the entry and traversal rules above for Retail and Forever. They do not establish PTR `AddAnimations` enforcement, `SecretArguments` enforcement, native coercion, or unsupported engine fields.

## Known gaps (current cycle)
- [ ] The client resolves a target path at `Play()` and when the group enters the next order, and keeps that target. The simulator walks the raw fields at `Play`, `Restart`, `GetTarget` and each tick. The difference is visible only when a script changes the named field, or the key, while that order plays. No vendor Lua file calls `SetChildKey` or `SetTargetKey`.
- [ ] Existing engine methods for transforms/origin and `SetTargetParent` remain no-ops; XML values are dispatched through the shared path, not claimed as functional motion/target support. `childKey` targeting is tested.
- [ ] Rotation `radians`, path control points/curve, and texture-coordinate offsets have no shared XML application support. No implementation claim for those fields or vertex-color animation data.
- [ ] Errors from generated chunks or template scripts can occur after registration. Rollback and obscured wrapper tails are outside the item 43 evidence.
- [ ] The simulator's XML warning queue does not store native severity metadata. The full cross-kind field map, native callback boundaries, and broader script security are unverified.
- [ ] UNKNOWN (item 43b): whether shipped UI registers `GameFontNormal` as a virtual `<Font>` and the full result of applying a Font node to an animation. The factory does not apply Font properties.

## Out of scope

Vendor edits, a broad FrameTemplate rewrite, new animation engine capabilities, and broader native security enforcement.
