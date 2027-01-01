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

#### Names read by vendor bodies (all profiles)

A name that a vendor inline body reads must be a parameter, or the body gets
nil. The names are INFERRED from the vendor use; native names are unconfirmed.
Paths are relative to the client's `blizzard-ui` cache.

| Handler | Parameters | Vendor proof |
| --- | --- | --- |
| `OnKeyDown` | `self, key` | retail `Blizzard_GlueXML/Mainline/RealmList.xml:349`, `Blizzard_FrameXML/DestinyFrame.xml:151` |
| `OnKeyUp` | `self, key` | mists `Blizzard_GlueXML/MovieFrame.xml:38` |
| `OnDragStart` | `self, button` | retail `Blizzard_MailFrame/MailFrame.xml:222` |
| `OnReceiveDrag` | `self, button` | mists `Blizzard_ReforgingUI/Classic/Blizzard_ReforgingUI.xml:358` |
| `PostClick` | `self, button, down` | mists `Blizzard_ActionBar/Classic/MultiCastActionBarFrame.xml:46` |
| `OnAttributeChanged` | `self, name, value` | wrath `FrameXML/ActionBarFrame.xml:10` |
| `OnColorSelect` | `self, r, g, b` | mists `Blizzard_FrameXML/Classic/ColorPickerFrame.xml:158` |
| `OnButtonUpdate` | `self, action` | retail `Blizzard_HelpFrame/HelpFrame.xml:27` |
| `OnExternalLink` | `self, url` | retail `Blizzard_HelpFrame/HelpFrame.xml:20` |
| `OnInputLanguageChanged` | `self, language` | wrath `FrameXML/ChatFrame.xml:167` |
| `OnTooltipAddMoney` | `self, cost, maxcost` | wrath `FrameXML/GameTooltipTemplate.xml:249` |
| `OnError` | `self, msg` | retail `Blizzard_HelpFrame/HelpFrame.xml:32` |
| `OnDressModel` | `self, itemModifiedAppearanceID, invSlot, removed` | retail `Blizzard_UIPanels_Game/Mainline/DressUpFrames.xml:163` |

`OnCooldownDone` and `OnAnimStarted` declare `self` alone, without `...`
(**VERIFIED**, clean-room answer 173, Retail 12.1.5.70688 and Mists 5.5.4.70631;
**INFERRED** on the other clients). A body that reads `...` gets no values.
Gap: Lua 5.1 rejects such a body at compile time; rilua compiles it.

No vendor inline body reads these names; they are INFERRED from the Lua function
that the tag calls: `OnMinMaxChanged` `self, min, max`; `OnRequestNewSize`
`self, width, height`; `OnMovieShowSubtitle` `self, text`; `OnUiMapChanged`
`self, uiMapID`; `OnGamePadButtonDown`/`Up` `self, button`. The names are UNKNOWN
for `OnCharComposition`, `OnPanFinished`,
`OnMovieFinished`, `OnMovieHideSubtitle`, `OnTooltipSetAchievement` and
`OnTooltipSetEquipmentSet`: their bodies get `self, ...`.

`method="..."` and `function="..."` handlers, including empty ones, are not
affected: they bind a Lua function, which declares its own names.

- [ ] Each handler in the table that XML installs gives its body the listed names, on frames from XML and from templates.
- [ ] A template body that passes a handler name to a call (`RealmList_OnKeyDown(key)`, `SetItemRef(link, text, button)`) passes the argument, not the global of the same name.

### Installed script tags (all profiles)
- [ ] One table (`crates/sim-xml/src/types_support.rs`) holds each tag with its parameters. The parser and both XML installers (generated chunk, template fast path) read it, so a parsed tag cannot be dropped.
- [ ] Exception: PTR does not install `<OnUiMapChanged>`; the Fog of War pin repair replaces it there.
- [ ] Owner types: `OnButtonUpdate`, `OnError`, `OnExternalLink` on Browser and Checkout; `OnRequestNewSize` on Checkout; `OnMovieFinished` on MovieFrame, `OnMovieShowSubtitle` and `OnMovieHideSubtitle` on the Wrath MovieFrame only (removed in 10.2.0); `OnMinMaxChanged` on Slider and StatusBar. Other types: [script-support.md](script-support.md).
- [ ] A script tag outside the client schema gives the load warning `Unrecognized XML: <tag>`. The two subtitle tags are part of the Wrath schema (vendor `UI.xsd`).
- [ ] `SetColorRGB` and `SetColorHSV` run `OnColorSelect` when the color changes (`SetColorHSV`: INFERRED from the gamepad paths of the Mainline `ColorPickerFrame.lua`).
- [ ] An installed handler does not imply an event source. The simulator does not fire `OnAnimStarted`, `OnButtonUpdate`, `OnCooldownDone`, `OnDressModel`, `OnError`, `OnExternalLink`, `OnRequestNewSize`, the gamepad buttons or the subtitle tags. It fires `OnMinMaxChanged` for Slider and StatusBar.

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
- [ ] `src/lua_api/globals/loader_script_bindings.rs` — protected compile+call in the caller's environment. The three helpers of the generated chunks (evaluate, accept a script, set a script binding) are held in the registry, never published as globals; host chunks receive them as local arguments from Rust (`xml_helper_values`), so addon, secure, and scoped environments need no private global and never resolve `debug` in their fenv. Evaluation uses the protected call that closes failed-call upvalues before error reporting.
- `src/loader/helpers.rs` — native wrapper text, per-handler params, immediate-evaluation emission; `method` wins over `function` when both are declared (a redeclared `method="Ping" function=""` keeps the method binding on slow and fast paths).
- `crates/sim-frames/src/lua_api/globals/create_frame/template_chain/parser.rs` — a single assignment whose right-hand side is a bare handler-parameter name routes to the compiled inline wrapper instead of the fast-literal/global table; only assignments already recognized by the fast parser qualify. A line break after `=` continues the assignment. `event = ...; self.seen = event` uses the modified parameter in the same handler.
- `crates/sim-frames/src/lua_api/globals/create_frame/template_chain/builders.rs` — shared template wrapper construction; non-fast script bodies use the protected generated evaluator.
- `crates/sim-frames/src/lua_api/globals/create_frame/template_chain/assignment_builders.rs` — unchanged: literal/global assignment builders keep resolving globals; the parser chooses the compiled wrapper whenever a local or handler parameter shadows a global name.

## Tests asserting this spec

- `tests/xml_handler_tags.rs` — every table tag installed with its argument names, color change notification, original `ColorPickerFrame`.
- `tests/wowless_lua_warnings.rs` — script tag outside the schema warns.
- `tests/wowless_xml_wrapper.rs` — comment termination, per-stage immediate evaluation, protected errors, per-handler args, scoped-environment inline bodies, method-precall redeclaration, failed-evaluation upvalue closing, fast-path parameter binding, fast-path earlier-local binding, fast-path protected wrap errors (Retail/Forever only).

## Known gaps (current cycle)

- [ ] Exact chunk name for the native wrapper is UNKNOWN (clean-room W13); separate wrapper chunks use the VM's default name.
- [ ] `inherit="prepend"/"append"` chained forms install the helper result as `__new`; chained *call-time* error reporting follows the existing path (wrap-time evaluation itself is protected by the helper).
- [ ] Whether native evaluation fires at *every* inheritance stage is INFERRED; the per-stage test pins the simulator contract.

## Out of scope

- W14 (`<Attributes>` → `OnAttributeChanged` at creation) and W15 (child/parent `OnLoad`/`OnShow` order): UNKNOWN per clean-room answers; not changed here.
- PTR and legacy wrapper semantics: not covered by W13 evidence; preserved verbatim.
