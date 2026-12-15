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
- [ ] Preserve a newline already in the source after a line comment. `GeneralDockManager` in `Mainline/FloatingChatFrame.xml` depends on this distinction.
- [ ] `end, expr--` closes the function and comments out the suffix. The chunk evaluates `expr` and returns the function as its first result.

### Per-handler argument lists
- [ ] `OnAttributeChanged` exposes `self, name, value`; `OnSizeChanged` exposes `self, w, h` (W18 supersedes W13); `OnEvent` exposes `self, event, ...`.
- [ ] The three signatures declare real parameters (VERIFIED templates, INFERRED name mapping). Other signatures retain their current argument and vararg contracts pending native confirmation.

### Immediate protected evaluation
- [ ] The formatted wrapper is protected-called in the same invocation that installs it; extra results are discarded.
- [ ] A body `end, <expr>--` evaluates `<expr>` exactly once per applied template stage (e.g. LOW, MEDIUM, HIGH, DIALOG for `WowlessTemplate1/2/3 → WowlessFrame`).
- [ ] Errors during immediate evaluation are reported through the script-error handler and never abort loading.
- [ ] The ordinary install leaves a callable handler whose body is the text before the injected `end`.

### Fast template path (Retail, Forever)
- [ ] A body split into fast sequence parts must keep locals declared in one part visible to later parts: `local W13Copy = value; self.seen = W13Copy` in `OnAttributeChanged` stores the attribute value (7 for `SetAttribute("flavor", 7)`), never the global of the same name (99).
- [ ] Immediate evaluation from the fast template path is protected: `end, error("wrap boom")-- owner = self` in `OnLoad` reports through the configured error handler, installs no handler, and loading continues instead of escaping `CreateFrame`.

### Preserved profiles
- [ ] PTR and legacy profiles (Wrath, Mists, Era, Anniversary) keep the previous generic multi-line wrapper verbatim.
- [ ] Intrinsic and ordinary inline handlers use the same protected wrapper. Method and function references retain their existing binding behavior.

## How it works

- [xml-template-system.md](../xml-template-system.md) — XML-to-widget conversion, template inheritance chains, inline scripts.

## Implementation inventory

- `src/loader/helpers.rs` — native wrapper text, per-handler params, immediate-evaluation emission in generated XML code.
- [ ] `src/lua_api/globals/loader_script_bindings.rs` — protected compile+call in the caller's environment. The evaluate helper is held in the registry under `__wow_uisim_evaluate_xml_wrapper` (never published as a global); host chunks receive it as a local argument from Rust (`evaluate_xml_wrapper_value`), so addon, secure, and scoped environments need no private global and never resolve `debug` in their fenv. Evaluation uses the protected call that closes failed-call upvalues before error reporting.
- `src/loader/helpers.rs` — native wrapper text, per-handler params, immediate-evaluation emission; `method` wins over `function` when both are declared (a redeclared `method="Ping" function=""` keeps the method binding on slow and fast paths).
- `src/lua_api/globals/create_frame/template_chain/parser.rs` — a single assignment whose right-hand side is a bare handler-parameter name routes to the compiled inline wrapper instead of the fast-literal/global table; a sequence part referencing a local declared by an earlier part routes to the compiled inline wrapper instead of split fast variants (native profiles only).
- `src/lua_api/globals/create_frame/template_chain/builders.rs` — shared template wrapper construction; the inline wrapper is protected-called on native profiles (errors reported, no handler installed) and propagates errors on other profiles, mirroring `evaluate_xml_wrapper_global`.
- `src/lua_api/globals/create_frame/template_chain/assignment_builders.rs` — unchanged: literal/global assignment builders keep resolving globals; the parser chooses the compiled wrapper whenever a local or handler parameter shadows a global name.

## Tests asserting this spec

- `tests/wowless_xml_wrapper.rs` — comment termination, per-stage immediate evaluation, protected errors, per-handler args, scoped-environment inline bodies, method-precall redeclaration, failed-evaluation upvalue closing, fast-path parameter binding, fast-path earlier-local binding, fast-path protected wrap errors (Retail/Forever only).

## Known gaps (current cycle)

- [ ] Exact chunk name for the native wrapper is UNKNOWN (clean-room W13); separate wrapper chunks use the VM's default name.
- [ ] `inherit="prepend"/"append"` chained forms install the helper result as `__new`; chained *call-time* error reporting follows the existing path (wrap-time evaluation itself is protected by the helper).
- [ ] Whether native evaluation fires at *every* inheritance stage is INFERRED; the per-stage test pins the simulator contract.

## Out of scope

- W14 (`<Attributes>` → `OnAttributeChanged` at creation) and W15 (child/parent `OnLoad`/`OnShow` order): UNKNOWN per clean-room answers; not changed here.
- PTR and legacy wrapper semantics: not covered by W13 evidence; preserved verbatim.
