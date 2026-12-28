# Templates that inherit themselves

A template can reach itself through `inherits`, or a script can create a frame from a template that is being applied at that moment. The first is a load log line, the second a Lua error. Sources: requests 438 and 439, which checked Retail and Mists, and request 436 for the order of the errors.

## What it must do

- [ ] `CreateFrame` with a template that inherits itself, directly or through other templates, raises no error and returns the frame. Each template of the loop is applied once. VERIFIED on Retail and Mists; ASSUMPTION on the other clients.
- [ ] The repeated template is skipped with the log line `Recursively inherited node: X`, with the name as `inherits` has it. VERIFIED on Retail and Mists; ASSUMPTION on the other clients. The log of the simulator is standard error. No `LUA_WARNING`: whether the client has one is UNKNOWN.
- [ ] An XML child of a template that inherits the same template is made. It gets nothing from that template; its own element is applied. The log line is the same and there is no Lua error. VERIFIED on Retail and Mists; ASSUMPTION on the other clients.
- [ ] The same is true when the child reaches the template through `inherits` or through the child of another template (VERIFIED rule on Retail and Mists, INFERRED for these forms). Templates of the child that are not being applied are applied.
- [ ] `CreateFrame` tests only the names in the call, before the creation starts. VERIFIED on Retail and Mists; ASSUMPTION on the other clients. A call that names only a template which inherits one that is being applied makes the frame and skips the one that is being applied (INFERRED).
- [ ] The lookup and the comparison of names ignore case: `X` and `x` are the same template. VERIFIED on Retail and Mists; ASSUMPTION on the other clients.
- [ ] `CreateFrame` is refused when its template list names a template that is being applied. VERIFIED. No frame is made (ASSUMPTION).
- [ ] The names in the call are tested from left to right. For each name the recursion is tested before the [refusal of a tainted caller](forbidden-template-scope.md), and the first name that fails gives the error. VERIFIED on Retail, PTR, Forever and Mists; ASSUMPTION on the other clients.
- [ ] The error on Retail has two lines and no position: `CreateFrame(): Recursively inherited node 'X'`, then `No Lua Taint` or `Lua Taint: <source>`. VERIFIED on Retail; ASSUMPTION: PTR and Forever have the same text.
- [ ] The error on Mists is `<file>:<line>: CreateFrame(): Recursively inherited node "X"`, with the position of the Lua caller and no taint line. VERIFIED on Mists; ASSUMPTION: Wrath, Era and Anniversary have the same text.
- [ ] The name in the error is the name from the call. VERIFIED on Mists, INFERRED on Retail.
- [ ] A template is being applied from immediately before to immediately after its application, with its inherited templates, its attributes and its children. The mark is on the template, for all frames. So the OnLoad of a child of X cannot name X, but a child script of a derived template, or an XML child in its own element, can name the base. VERIFIED on Retail and Mists; ASSUMPTION on the other clients.
- [ ] The OnLoad of the frame itself runs after its templates, so it can name them. VERIFIED on Retail and Mists; ASSUMPTION on the other clients. Without a stop condition such a script recurses, on the client too (INFERRED); the simulator has no guard for it.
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

- [ ] The simulator writes the log line at once when it resolves a template list. The line can come more than once for one list, and not at all for a later frame with the same list. The client collects it, passes it on when the creation ends, after all OnLoad scripts, and keeps at most 100 in the pending list (VERIFIED on Retail and Mists). It writes the list at a later update (VERIFIED on Mists, INFERRED on Retail). File and line at the start of the line are INFERRED and not modelled.
- [ ] Outside Wrath the template registry keeps `X` and `x` as two templates and tries the exact name first. The client has one. What it does with a second registration of the same name is UNKNOWN.
- [ ] The simulator sets the mark when it makes the regions and child frames of a template, and removes it after the last of them (`apply_template_nodes`). Mixins, KeyValues, attributes and scripts of all templates of the list are applied before that, so Lua code that these start (for example a `__newindex`) does not see the template in use. The client includes the attributes in the marked time (request 439).
- [ ] Animation groups and bar textures of a template are made after all templates of the list, so a script of these does not see the template in use.
- UNKNOWN: the function name for `CreateFrameWithOptions` and `CreateForbiddenFrame`. The simulator uses their own names.
