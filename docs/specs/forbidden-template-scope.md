# Templates of a forbidden scope

A template that is declared in `<ScopedModifier forbidden="true">` or `<ScopedModifier fullLockdown="true">` keeps that mark. `CreateFrame` reads the marks of the templates that the call names. R = Retail, T = PTR, F = Forever, M = Mists. Source: requests 436 and 437; the labels are of those answers.

## What it must do

- [ ] An untainted `CreateFrame` with a marked template gives a frame that has the mark. Its OnLoad and its template children see the state already. VERIFIED on R, T, F, M.
- [ ] A tainted caller is refused for `forbidden` and for `fullLockdown` alone. No frame is registered: no global name, no child, no OnLoad, no return value and no `ADDON_ACTION_*` event. VERIFIED on R, T, F, M.
- [ ] The error on R, T and F is `CreateFrame(): Cannot create a forbidden frame from a tainted context.` and a second line `Lua Taint: <source>`, without a position.
- [ ] The error on M is `<file>:<line>: CreateFrame(): Cannot create a forbidden frame from a tainted context.`, with the position of the Lua caller and without a taint line. ASSUMPTION: Era, Anniversary and Wrath use this form too; there is no evidence for them. Wrath has no such scope in its stock files.
- [ ] `CreateFrameWithOptions` uses the same rule with its own name in the text. Its taint line is INFERRED on R and F.
- [ ] The template list is split at spaces and commas. All names are tested before the frame is made, and the marks of all names are combined. VERIFIED.
- [ ] Only the templates that the call names count; `inherits` is not followed. So an unmarked template that inherits a marked one is not refused, and its frame is not forbidden. The first part is VERIFIED, the result INFERRED.
- [ ] A template also keeps `addToSecureEnv` and `hideFromGlobalEnv`. They say where the name of a frame that `CreateFrame` makes from it goes: also to the secure environment, and not to `_G`. INFERRED: they count for the named children of the template too. Test: `a_template_keeps_the_name_marks_of_its_scope`.
- [ ] An XML frame has the marks of the scope around itself, not those of its template (request 85, INFERRED).

## How it works

- [Template inheritance](../xml-template-system.md)
- [ScriptObject full lockdown](script-object-full-lockdown.md)
- [`CreateFrameWithOptions`](create-frame-with-options.md)
- [`SetForbidden` and `CreateForbiddenFrame`](set-forbidden-restriction.md)

## Implementation inventory

- `src/loader/xml_frame/preparation.rs` — stores the marks when a template is registered.
- `crates/sim-xml/src/template.rs` — `get_template_scope`.
- `crates/sim-frames/src/lua_api/globals/create_frame/template_scope.rs` — list, refusal and marks of the new frame.
- `src/lua_api/globals/real/source_location.rs` — `with_caller_position`.

## Tests asserting this spec

- `tests/forbidden_template_scope.rs`
- `tests/blizzard_private_auras_ui_loads.rs::private_aura_anchor_places_and_refreshes_rendered_frames` — a stock template on Retail, PTR and Forever.
- `src/loader/tests/wow_api_globals/patch_12_1_5_create_frame_options.rs` — the full text for the `forbidden` option.

## Known gaps

- [ ] A template name that does not exist is ignored. So a tainted `"Unknown, Marked"` gets this refusal, but the client reports the unknown name first.
- [ ] The client can remove `fullLockdown` from the marks with an add-on mask. The mask is zero outside an add-on load (INFERRED); which add-ons have it is UNKNOWN. It is not modelled.
- [ ] While a marked frame is made, every new object is forbidden; see [`CreateForbiddenFrame`](set-forbidden-restriction.md).
