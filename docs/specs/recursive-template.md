# Templates that inherit themselves

A template can reach itself through `inherits`, or a script can create a frame from a template that is being applied at that moment. The first is a load log line, the second a Lua error. Source: request 438. It checked Retail and Mists.

## What it must do

- [ ] `CreateFrame` with a template that inherits itself, directly or through other templates, raises no error and returns the frame. Each template of the loop is applied once. VERIFIED on Retail and Mists; ASSUMPTION on the other clients.
- [ ] The repeated template is skipped with the log line `Recursively inherited node: X`. The log of the simulator is standard error. No `LUA_WARNING`: whether the client has one is UNKNOWN.
- [ ] An XML child of a template that inherits the same template is made, without the content of that template, with the same log line and no Lua error. The same is true when the child reaches the template through `inherits` or through the child of another template. Templates of the child that are not being applied are applied. INFERRED from the loop rule; request 439 is open.
- [ ] A call that names only a template which inherits one that is being applied makes the frame and skips the one that is being applied. INFERRED from the loop rule.
- [ ] Names are compared as the template registry finds them: the exact name first, then without case. So `inherits="x"` on `X` is a loop, unless a second template `x` is registered.
- [ ] `CreateFrame` is refused when its template list names a template that is being applied. VERIFIED. No frame is made (ASSUMPTION).
- [ ] The error on Retail has two lines and no position: `CreateFrame(): Recursively inherited node 'X'`, then `No Lua Taint` or `Lua Taint: <source>`. VERIFIED on Retail; ASSUMPTION: PTR and Forever have the same text.
- [ ] The error on Mists is `<file>:<line>: CreateFrame(): Recursively inherited node "X"`, with the position of the Lua caller and no taint line. VERIFIED on Mists; ASSUMPTION: Wrath, Era and Anniversary have the same text.
- [ ] The name in the error is the name from the call. VERIFIED on Mists, INFERRED on Retail.
- [ ] A template is being applied from before its inherited templates until its own content is complete, with the OnLoad and OnShow of its child frames. So a child script of a base template cannot name the derived template, but a child script of the derived template can name the base. INFERRED from the loop rule.
- [ ] The OnLoad of the frame itself runs after its templates, so it can name them. ASSUMPTION.
- [ ] An error in a script or in the middle of a chain ends the use of all templates of that call.

## How it works

- [Template inheritance](../xml-template-system.md)
- [Templates of a forbidden scope](forbidden-template-scope.md) — the same list rules and the same error form
- [Animation factory](animation-factory.md) — the equal rule for animation templates

## Implementation inventory

- `crates/sim-xml/src/template.rs` — `walk_templates` (loop and log line), `get_open_templates`, `list_without_open_templates` (a list that starts with templates that are being applied).
- `src/lua_api/globals/create_frame/template_use.rs` — the templates in use, the refusal, and the list for a frame that must skip them.
- `src/lua_api/globals/create_frame/template_scope.rs` — `creation_error`, the error form of each client.

## Tests asserting this spec

- `tests/recursive_template.rs`

## Known gaps

- [ ] The log line is written when the simulator resolves a template list for the first time, not for each frame.
- [ ] The simulator sets the mark when it makes the regions and child frames of a template, and removes it after the last of them (`apply_template_nodes`). Mixins, KeyValues, attributes and scripts of all templates of the list are applied before that, so Lua code that these start (for example a `__newindex`) does not see the template in use.
- [ ] Animation groups and bar textures of a template are made after all templates of the list, so a script of these does not see the template in use.
- UNKNOWN: the order of this error and the forbidden refusal. The simulator tests the recursion first.
- UNKNOWN: the function name for `CreateFrameWithOptions` and `CreateForbiddenFrame`. The simulator uses their own names.
