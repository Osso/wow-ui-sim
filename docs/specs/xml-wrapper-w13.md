# XML inline-script wrapper (W13)

How the simulator compiles an inline XML `<OnLoad>`-style body into a
handler on the profiles where native behavior is verified — Retail and
Forever (W13, clean-room answer set 4). The native client builds the
single-line chunk `return function(<args>) <body> end` with no newline
before the trailing ` end`, uses a per-handler argument list, and
protected-calls the chunk in the same invocation, so a body ending in
`--` comments out the trailing ` end` and its second expression
evaluates immediately (once per applied template stage). See
[xml-template-system.md](../xml-template-system.md) for the loader
architecture.

## What it must do

### Native wrapper text (Retail, Forever)
- [ ] Inline bodies compile as the single-line text `return function(<args>) <body> end` with no newline before the trailing ` end`.
- [ ] A body ending in `--` comments out the trailing ` end`, so the chunk returns the body's second expression instead of a function.

### Per-handler argument lists
- [ ] `OnAttributeChanged` exposes `self, name, value`; `OnSizeChanged` exposes `self, newWidth, newHeight`; `OnEvent` exposes `self, event, ...`.
- [ ] Argument names are real parameters (no `local ... = ...;` shim) on native profiles.

### Immediate protected evaluation
- [ ] The formatted wrapper is protected-called in the same invocation that installs it; extra results are discarded.
- [ ] A body `end, <expr>--` evaluates `<expr>` exactly once per applied template stage (e.g. LOW, MEDIUM, HIGH, DIALOG for `WowlessTemplate1/2/3 → WowlessFrame`).
- [ ] Errors during immediate evaluation are reported through the script-error handler and never abort loading.
- [ ] The ordinary install leaves a callable handler whose body is the text before the injected `end`.

### Preserved profiles
- [ ] PTR and legacy profiles (Wrath, Mists, Era, Anniversary) keep the previous generic multi-line wrapper verbatim.
- [ ] Intrinsic (`intrinsicOrder` / intrinsic-default) bindings keep the lazy install form on every profile; W13 covers only the ordinary wrapper.
- [ ] Chunk names are unchanged (`@generated/...` identities via the existing chunk cache).

## How it works

- [xml-template-system.md](../xml-template-system.md) — XML-to-widget conversion, template inheritance chains, inline scripts.

## Implementation inventory

- `src/loader/helpers.rs` — native wrapper text, per-handler params, immediate-evaluation emission in generated XML code.
- `src/lua_api/globals/loader_script_bindings.rs` — `__wow_uisim_evaluate_xml_wrapper` protected compile+call in the caller's environment.
- `src/lua_api/globals/create_frame/template_chain/parser.rs` — fast-handler rejection of immediate bodies (slow path emits the native chunk).

## Tests asserting this spec

- `tests/wowless_xml_wrapper.rs` — comment termination, per-stage immediate evaluation, protected errors, per-handler args (Retail/Forever only).

## Known gaps (current cycle)

- [ ] Exact chunk name for the native wrapper is UNKNOWN (clean-room W13); simulator chunk names are intentionally unchanged.
- [ ] `inherit="prepend"/"append"` chained forms install the helper result as `__new`; chained *call-time* error reporting follows the existing path (wrap-time evaluation itself is protected by the helper).
- [ ] Whether native evaluation fires at *every* inheritance stage is INFERRED; the per-stage test pins the simulator contract.

## Out of scope

- W14 (`<Attributes>` → `OnAttributeChanged` at creation) and W15 (child/parent `OnLoad`/`OnShow` order): UNKNOWN per clean-room answers; not changed here.
- PTR and legacy wrapper semantics: not covered by W13 evidence; preserved verbatim.
