# Animation factory

`SimpleAnimGroup:CreateAnimation(animationType?, name?, templateName?)` returns an owned animation. Both pinned revisions have the same optional arguments; PTR adds an `AddAnimations` forbidden-aspect check. [Pinned register](../../data/patch-api/sources/12.1.5-register.json). Virtual XML animation definitions are separate from frame/group templates; see [XML templates](../xml-template-system.md).

## What it must do

- [ ] XML `AnimationGroup` instances bind an inherited `parentKey` on the owning region when the instance supplies no key. An explicit instance key takes precedence. This is separate from publishing a virtual template's name.

- [x] Omitted/nil type and name create distinct generic animations with order one and duration zero; explicit type/name and group ownership are retained.
- [x] Named instances advance on the owner's ordered timeline and deliver their own completion callback once.
- [x] Register top-level virtual animation definitions, including typed animation tags, without creating runtime objects or publishing template names as globals.
- [x] Resolve XML `inherits` parent-first, left-to-right, and apply inherited properties before instance overrides.
- [x] `CreateAnimation` and `CreateAnimationGroup` take one literal virtual template name. A comma-separated list is not a valid name. A group instance gets the template's looping mode and child animations without publishing its declaration's name or parent key.
- [x] Preserve requested runtime type, name, and owner. Template `name`, `virtual`, and `parentKey` do not replace instance identity.
- [x] Apply timing, alpha, flipbook, supported target configuration, KeyValues, and Scripts before a single `OnLoad` invocation. Inline instance parent keys are bound before that callback; inherited script chaining follows existing loader rules.
- [x] Reject unknown template names and inheritance cycles before factory instance allocation; do not silently ignore them. This is simulator error policy, not verified native error behavior.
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

## Implementation inventory

- `src/xml/animation_templates.rs`: dedicated virtual-animation registry and checked inheritance resolution.
- `src/xml/types_animation.rs`, `src/xml/types.rs`: animation attributes/children and top-level typed tags.
- `src/loader/xml_file.rs`: registration of virtual animation declarations.
- `src/loader/helpers_anim.rs`: shared property, key-value, script, and inline-instance application.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/templates.rs`: compile checked template application before allocation, then apply to the registered instance.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/creation.rs`: optional-template factory integration and named-instance publication.

## Tests asserting this spec

- [Animation identity](../../tests/animation_object_type.rs) — subtype checks and
  adoption by the selected Blizzard `CustomAuraButton`, including ownership and
  forbidden-object partitioning.
- `tests/animation_factory.rs`: retained real TOC/XML regression, optional arguments, named lifecycle.
- `tests/animation_factory_templates.rs`: inheritance, alpha/flipbook configuration, child target, KeyValues/scripts, OnLoad ordering, instance isolation, invalid/cyclic templates, fresh-environment clearing, and inline/group inheritance.
- `tests/animation_set_target.rs`: default and explicit target identity, error diagnostics, unchanged state after rejection, and explicit-target playback.
- `tests/xml_animation_group_onload.rs`, `tests/animation_group.rs`: existing regressions.

Focused proof at `61eb0d358`: **93 passed per profile** (PTR and earlier retail), with no failures or compiler warnings. The retained `8819650b5` fixture and expanded tests first failed on missing template application. A second RED test established missing global KeyValues and update-script application before reusing the existing XML value formatter and binding `OnUpdate`.

```text
cargo test --test integration --offline --no-default-features --features sound,gui,client-<profile> -- animation_factory:: animation_factory_templates:: animation_anim:: animation_group:: animation_group_state:: animation_query_lifecycle:: animation_set_parent:: anim_target_visibility:: xml_animation_group_onload:: xml_parsing_animations:: --nocapture
```

Profiles ran separately. Logs: `/tmp/animation-templates-61eb0d358-{ptr,retail}.log`. Commands/revision/scope: `/tmp/animation-templates-proof-ledger.json`. Root `cargo fmt` ran before code commits. No broad/check/readability/artifact gates ran.

## Audit credit boundary

The PTR `changed:SimpleAnimGroup.CreateAnimation` row is best-effort/behavioral from committed code/test/spec review at `df07f0c37` over implementation commits `b171612210` and `61eb0d358`. Credit is limited to the checked ordinary factory, XML-template, supported-field, script, isolation, simulator-error, and PTR/earlier-retail profile behavior above. The generated PTR `AddAnimations` forbidden-aspect check, `SecretArguments`/security enforcement, native coercion, unsupported engine fields, and native error semantics are unverified.

## Known gaps (current cycle)
- [ ] Existing engine methods for transforms/origin and named/key targets remain no-ops; XML values are dispatched through the shared path, not claimed as functional motion/target support. `childKey` targeting is tested.
- [ ] Rotation `radians`, path control points/curve, and texture-coordinate offsets have no shared XML application support. No implementation claim for those fields, vertex-color animation data, or native coercion/errors.
- [ ] Template script runtime errors can occur after instance registration. Unknown names/cycles and generated-chunk syntax errors are checked before factory allocation; arbitrary script failures are not transactional.
- [ ] Native lifecycle, script environment/security, template-type compatibility, and forbidden-aspect behavior remain unverified.

## Out of scope

Vendor edits, a broad FrameTemplate rewrite, new animation engine capabilities, native security enforcement, broad suites, final check/readability gates, delegation, publishing, and deployment are excluded from this bounded implementation task.
