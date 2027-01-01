# Tooltip script names

The `OnTooltip*` script names of each client, used by XML `<Scripts>`, `SetScript`, `HookScript`, `GetScript` and `HasScript`. Lookup and errors: [script-support.md](script-support.md).

## What it must do

### Names per client

| Clients | Names | Evidence |
|---|---|---|
| Retail | `Cleared`, `SetDefaultAnchor`, `SetFramestack` | VERIFIED, 12.1.5.70688 |
| PTR, Forever | as Retail | INFERRED; their `UI.xsd` also declares removed names, as Retail's does, and no vendor script uses one |
| Mists | all ten: the Retail three, `AddMoney`, `SetAchievement`, `SetEquipmentSet`, `SetItem`, `SetQuest`, `SetSpell`, `SetUnit` | VERIFIED, 5.5.4.70631 |
| Era, Anniversary | as Mists | INFERRED; their `UI.xsd` declares all ten |
| Wrath | eight: no `SetFramestack`, no `SetEquipmentSet` | INFERRED; 3.3.5a `FrameXML/UI.xsd` declares neither and no 3.3.5a source installs them |

- [ ] A GameTooltip reports, installs and hooks exactly these names. Other names follow [script-support.md](script-support.md).

### XML `<Scripts>`

- [ ] A name the client has, on an object that does not take it, warns `%s: Unknown script element %s` (Retail, PTR, Forever) or `Frame %s: Unknown script element %s` (other clients). Sibling scripts install. VERIFIED for Retail and Mists formats; the other clients are INFERRED. The first `%s` is the object name, or the object type when it has none (UNKNOWN natively).
- [ ] A name the client lacks is dropped without that warning.
- [ ] The loader helper for a refused script is not a global.

### Dispatch

- [ ] Mists: `OnTooltipSetAchievement` and `OnTooltipSetEquipmentSet` run after their setters put lines ([classic-tooltip-setters.md](classic-tooltip-setters.md)). INFERRED.
- [ ] All clients: `OnTooltipCleared` fires only when the tooltip had lines, with no argument after the tooltip; only `SetOwner` on Wrath always fires it. VERIFIED for Retail, Mists and Forever; the others INFERRED.
- [x] `OnTooltipSetFramestack` passes one argument after the tooltip: the highlighted frame.
- `OnTooltipSetDefaultAnchor`: native dispatch is UNKNOWN. Vendor XML registers it; no vendor consumer of a dispatch is known. The simulator does not fire it.

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/events/script_support.rs`: names per client and XML object-type check.
- `src/loader/helpers.rs`, `src/lua_api/globals/create_frame/template_chain.rs`: XML installation.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/line_data.rs`: `OnTooltipCleared` dispatch.

## Tests asserting this spec

- `tests/tooltip_script_names.rs`
- `tests/tooltip_basic.rs`
- `tests/xml_handler_tags.rs`
