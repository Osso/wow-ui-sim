# Script support

Which scripts an object takes, and what happens for the others. Evidence: clean-room answers 187, 251 and 254, wowless `uiobjects.yaml` (the revision is in `tools/gen_widget_methods.py`).

## What it must do

- [ ] An object takes the scripts of its native type and of the parents of that type. A plain Frame has no `OnClick`. VERIFIED for `OnClick`; the other rows come from wowless.
- [ ] Script names are compared without case. VERIFIED for Retail and Mists; INFERRED for the other clients except Wrath.
- [ ] `HasScript` returns false for a script of another type and for an unknown name, and raises no error. VERIFIED for Retail, Forever and Mists.
- [ ] Retail, PTR, Forever, script of another type: `SetScript` and `HookScript` raise `<owner>:<method>(): Cannot assign script handler for '<lower-case name>' (script type not supported by this object)`; a tainted call adds a new line and `Lua Taint: <source>`. `<owner>` is the object name, or the type name of an object without a name. `GetScript` returns no values. VERIFIED for Retail and Forever; PTR INFERRED.
- [ ] Retail, PTR, Forever, unknown name: the three methods raise an argument error with the usage text. The prefix `bad argument #2 to '?'` is INFERRED.
- [ ] Mists, Era, Anniversary, both cases: the three methods raise `<object or type name>:<method>(): Doesn't have a "<name>" script`. VERIFIED for Mists; Era and Anniversary INFERRED.
- [ ] XML `<Scripts>`: a tag of another type gives the warning of [tooltip-script-names.md](tooltip-script-names.md) and is not installed; the other tags are. VERIFIED for `<OnClick>` in a Frame. A name that the client lacks gives no such warning. The form of the warning for animations is INFERRED.
- [ ] XML frames, all clients: first the data of all nodes, templates before the element: `mixin`, `secureMixin`, `KeyValues`. Then the properties, scripts and child frames of each template, then those of the element. Thus `method="OnLoad"` of a template finds the `OnLoad` of the element's mixin, and the `OnLoad` of a template child can call it. VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 446; KeyValues after the mixin INFERRED on Mists). Era and Anniversary are an ASSUMPTION from Mists. Wrath gets the same behavior; its native order is UNKNOWN.
- [ ] `<Attributes>` and the input flags of the element come after its templates and their child frames, and before its own scripts: the `OnLoad` of a template child does not see them. They run no `OnAttributeChanged`. VERIFIED for Retail and Forever (clean-room answers 57 and 430; the place among the elements of one node on Retail INFERRED); an ASSUMPTION for the other clients. With `inherits="A, B"` the same holds between the templates: a child of A does not see the `<Attributes>`, the input flags and the scripts of B (**VERIFIED**, answers 57, 58 and 439), nor its frame strata and frame level (INFERRED from the strata test of the Wowless suite, `test.xml`: an inline script of each template reads the strata of this template). INFERRED: within one node they come after its size, anchors and visibility. Known difference: the properties that only some widget types have come from all templates before the first child frame.
- [ ] `method="X"` or `function="X"` in an XML script is looked up once, when the script is installed. `method` is a normal read of the object. `function` is a raw read of the environment of the XML, without `__index`. Only the XML of an add-on with `UseSecureEnvironment` looks into the secure environment, and there first; then into the ordinary globals (INFERRED). A template keeps the environment of its declaration, also when another add-on or a later `CreateFrame` uses it (INFERRED). The same holds for `mixin` and a `KeyValue` with `type="global"`. `method` wins when both are present. The script keeps the function: a later change of the field or global does not change the script. VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 446). Era and Anniversary are an ASSUMPTION from Mists. Wrath gets the same behavior; its native rule is UNKNOWN.
- [ ] When `X` does not exist at that moment, the script has no handler, also when a template gave one and with `inherit="prepend"` or `inherit="append"`. The other `intrinsicOrder` groups stay. The client warns `Frame <owner>: Unknown method X in element <tag>` or `Frame <owner>: Unknown function X in element <tag>`: a `LUA_WARNING`, not an error. VERIFIED for Retail, PTR, Forever and Mists. Era and Anniversary are an ASSUMPTION from Mists. Wrath gets the behavior without the text. UNKNOWN: the source position in front of the text (the simulator writes none), the label of an unnamed owner (the simulator writes the type), and the text on Wrath.
- [ ] Tags of one handler in one `<Scripts>` install in the order of the file: a plain tag replaces the handler before it, and a tag with `inherit` chains onto it. VERIFIED for `method`, `function` and inline text (clean-room 527).
- [ ] Wrath has no native list. It keeps a hand list, exact case and the text `invalid script handler '<name>'` (native text UNKNOWN).

## Implementation inventory

- `crates/sim-data-profile/src/native_widget.rs`: the native lists.
- `src/lua_api/frame/methods/text_attribute_event/events/script_support.rs`: lookup and errors.
- `src/lua_api/frame/methods/text_attribute_event/events/script_support/wrath.rs`: the Wrath hand list.

- `src/loader/xml_frame_codegen.rs`: the initializer of a generated chunk with the data of the element.
- `src/loader/helpers.rs`, `src/lua_api/globals/create_frame/template_chain.rs`: XML installation.

## Tests asserting this spec

- `tests/script_support.rs`
- `tests/tooltip_script_names.rs`
- `tests/xml_script_binding.rs`
- `crates/sim-data-profile/src/native_widget_tests.rs`
