# CreateFrameWithOptions

PTR `CreateFrameWithOptions(options)` constructs a frame from a structured argument. Its declared fields and profile introduction come from the pinned [12.1.5 register](../../data/project/patch-api/sources/12.1.5-register.json). Implementation lives in `src/lua_api/globals/create_frame/`; lifecycle architecture is documented in [addon loading](../addon-loading-pipeline.md).

## What it must do

### Declared surface

- [x] Publish the constructor only with `retail-12-1-5` and on Forever; keep earlier retail absent. `CreateFrameOptions` describes an argument, not a Lua global table.
- [x] Require `frameType`; accept optional `name`, frame `parent`, ordered string-array `inherits`, and numeric `id`; return the created frame.
- [x] Read only `frameType`, `name`, `parent`, `inherits`, `id`, `forbidden` and `hidden` (the Retail parser has no other key, VERIFIED). `hidden` and `forbidden` default to false. Reuse positional construction without changing its argument behavior.

### Order and visibility (clean-room items 77 and 79; Retail 12.1.5, PTR 12.1.7, Forever 1.60.1)

- [ ] VERIFIED on PTR: parent, name and id apply before the templates; then all templates, `hidden`, OnLoad, and OnShow if the frame is visible.
- [ ] VERIFIED on Retail, PTR and Forever: a given id, also 0, is written again after the frame's OnLoad, so it wins over a `SetID` there. An omitted id is not written. INFERRED: the write is also after OnShow. The id argument of `CreateFrame` does the same (INFERRED on the other clients).
- [ ] VERIFIED on Retail and PTR: `hidden=false` and an omitted `hidden` are the same. They add no attribute and do not show the frame. A frame from a hidden template stays hidden, and it and its children get no OnShow until `Show()`.
- [ ] VERIFIED on Retail, PTR and Forever: any truthy `hidden` hides, also `0` and `"false"`.
- [ ] VERIFIED on Retail and PTR: `hidden=true` applies after all inherited templates, as the `hidden="true"` of an own node.
- [ ] INFERRED on Retail and PTR: over a shown template the children get OnLoad, OnShow and OnHide before the frame's OnLoad. The frame gets no OnShow and no OnHide.
- [ ] Forever 1.60.1 publishes the same function (its generated declaration is identical). VERIFIED: the call into the shared creator; INFERRED: the points above. The frame's own OnShow uses the path of the Forever `CreateFrame`.
- [ ] On Forever the normal environment (VERIFIED) and the secure environment (INFERRED) have the function (item 78 C). UNKNOWN: whether the glue screens have it.
- [ ] A tainted caller with a truthy `forbidden` raises `CreateFrameWithOptions(): Cannot create a forbidden frame from a tainted context.` and a second line `Lua Taint: <source>`, and creates no frame. The second line is INFERRED (request 436). The check is VERIFIED on Retail, PTR and Forever; the text is VERIFIED on Retail and INFERRED on PTR and Forever. INFERRED: `forbidden` is read by Lua truth.
- [ ] A secure caller with `forbidden` gets the frame of [`CreateForbiddenFrame`](set-forbidden-restriction.md). ASSUMPTION: the effect of the option in the native creator is UNKNOWN.
- [ ] Templates of a forbidden or full-lockdown scope follow [their own rule](forbidden-template-scope.md).
- [ ] XML is different from `CreateFrame`: `<Frame inherits="T"/>` outside the `<ScopedModifier forbidden="true">` that declares T does not make the frame forbidden. INFERRED on Retail and Forever (request 85; the search for writers of the flag was not complete).

### Simulator assumptions — not native lifecycle evidence

- [x] Nil/omitted parent leaves the frame unparented; valid names, parent substitution, IDs and intrinsic widget types reuse existing semantics.
- [x] Apply inheritance entries in array order; later template mixins override earlier mixins.
- [x] Apply `forbidden` before the template handlers.
- [x] Run template OnLoad before initial OnShow. Hidden frames and frames under hidden parents do not receive an initial OnShow; later Show uses normal visibility dispatch.
- [ ] `forbidden=true` sets the frame flag; false does not clear restrictions inherited from its parent or existing loading scope. This is flag state, not security enforcement.

### PTR native evidence — R24 StaticPopup path

- [x] For the tested StaticPopup template path, the simulator reports a failing `OnLoad` to the installed handler and returns the partial `CreateFrame` frame. The regression test asserts this behavior; R24 labels the native end-to-end return INFERRED from VERIFIED protected dispatch, handler routing and frame publication.
- [x] ParentKey children are assigned before `OnLoad`, and visibility/`OnShow` processing follows it without an `OnLoad`-success gate. R24 marks these orderings VERIFIED; the test also asserts that pre-error state persists, later handler statements do not run, and a visible options-created frame receives `OnShow`.

### Simulator validation policy — not native coercion/error evidence

- [x] Reject malformed options before registering a frame: non-table input, missing/invalid frame type, non-string name, invalid parent, nonfinite/fractional/out-of-range i32 ID, and non-dense or non-string inheritance arrays.
- [x] Reject embedded commas in inheritance entries. PTR joins the entries with `", "`, so an entry with a comma names several templates there (INFERRED). UNKNOWN: the join on Retail and Forever.
- [ ] Reject empty template names and ignore unknown option keys; these validation branches lack focused assertions.

## How it works

- [Frame creation and loading](../addon-loading-pipeline.md)
- [Template inheritance](../xml-template-system.md)
- [Widget state](../widget-system.md)

## Implementation inventory

- `src/lua_api/globals/create_frame/options.rs` — argument decoding and validation.
- `src/lua_api/globals/create_frame/mod.rs` — shared allocation adapter, options flags and initial show dispatch.
- `src/lua_api/globals/create_frame/template_chain.rs` — applies `hidden=true` after the template nodes, and nothing for `forbidden`: the registry marks the frame when it is registered.

## Tests asserting this spec

- `src/loader/tests/wow_api_globals/patch_12_1_5_create_frame_options.rs` — constructor identity, ordered templates, flags/lifecycle, `hidden` over shown and hidden templates, the second `id` write, and malformed inputs.
- `tests/blizzard_static_popup_game_loads.rs::create_frame_onload_error_reports_and_preserves_partial_template` — PTR positional/options template OnLoad error reporting, partial state, parentKeys, visibility and `OnShow`.

## Known gaps (current cycle)

- [ ] Native validation and nil-parent defaults require a real PTR probe; R24 covers only the StaticPopup OnLoad-error path.
- [ ] Native error parity for `CreateFrameWithOptions` is inferred from the shared simulator lifecycle; R24 directly inspected ordinary `CreateFrame`, not this options entry point.
- [ ] Reentrant creation inside OnLoad is not established by this slice.

## Out of scope

- `AllowedWhenUntainted`, secret arguments, protected calls and forbidden-aspect enforcement: no native/security proof is provided by this adapter.
- Native coercion or exact error strings, duplicate names, fractional IDs and inheritance edge precedence: generated type declarations do not specify them.
- Changes to positional CreateFrame lifecycle or unrelated XML loading behavior.
