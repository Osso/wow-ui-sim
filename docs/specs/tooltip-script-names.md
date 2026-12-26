# Tooltip script names

The `OnTooltip*` script names of each client, used by XML `<Scripts>`, `SetScript`, `HookScript`, `GetScript` and `HasScript`. Source: `src/xml/tooltip_scripts.rs`.

## What it must do

### Names per client

| Clients | Names | Evidence |
|---|---|---|
| Retail | `Cleared`, `SetDefaultAnchor`, `SetFramestack` | VERIFIED, 12.1.5.70688 |
| PTR, Forever | as Retail | INFERRED; their `UI.xsd` also declares removed names, as Retail's does, and no vendor script uses one |
| Mists | all ten: the Retail three, `AddMoney`, `SetAchievement`, `SetEquipmentSet`, `SetItem`, `SetQuest`, `SetSpell`, `SetUnit` | VERIFIED, 5.5.4.70631 |
| Era, Anniversary | as Mists | INFERRED; their `UI.xsd` declares all ten |
| Wrath | eight: no `SetFramestack`, no `SetEquipmentSet` | INFERRED; 3.3.5a `FrameXML/UI.xsd` declares neither and no 3.3.5a source installs them |

- [ ] A GameTooltip reports, installs and hooks exactly these names. `GetScript` returns nil for the other names (native result UNVERIFIED).
- [ ] An unsupported name raises the same Lua error as any other unknown script name.

### XML `<Scripts>`

- [ ] A name the client has, on an object that does not take it, warns `%s: Unknown script element %s` (Retail, PTR, Forever) or `Frame %s: Unknown script element %s` (other clients). Sibling scripts install. VERIFIED for Retail and Mists formats; the other clients are INFERRED. The first `%s` is the object name, or the object type when it has none (UNKNOWN natively).
- [ ] A name the client lacks is dropped without that warning.
- [ ] The loader helper for a refused script is not a global.

### Dispatch

- [ ] Mists: `OnTooltipSetAchievement` and `OnTooltipSetEquipmentSet` run after their setters put lines ([classic-tooltip-setters.md](classic-tooltip-setters.md)). INFERRED.
- [ ] Retail, PTR, Forever: `OnTooltipCleared` fires only when the tooltip had lines, with no argument after the tooltip. VERIFIED for Retail; PTR and Forever INFERRED.
- [x] `OnTooltipSetFramestack` passes one argument after the tooltip: the highlighted frame.
- `OnTooltipSetDefaultAnchor`: native dispatch is UNKNOWN. Vendor XML registers it; no vendor consumer of a dispatch is known. The simulator does not fire it.

## Implementation inventory

- `src/xml/tooltip_scripts.rs`: names per client, from the generated `has_script_type`.
- `src/lua_api/frame/methods/text_attribute_event/events.rs`: script methods and XML object-type check.
- `src/loader/helpers.rs`, `src/lua_api/globals/create_frame/template_chain.rs`: XML installation.
- `src/lua_api/frame/methods/widgets/tooltip/line_data.rs`: `OnTooltipCleared` dispatch.

## Tests asserting this spec

- `tests/tooltip_script_names.rs`
- `tests/tooltip_basic.rs`
- `tests/xml_handler_tags.rs`

## Known gaps (current cycle)

- [ ] Native lookup ignores case (VERIFIED, Retail and Mists). The simulator compares exact case and takes only the `OnTooltipSetFrameStack` alias, whose handler is stored under that spelling and does not receive the `OnTooltipSetFramestack` dispatch.

## Out of scope

- The XML object-type warning for script names other than `OnTooltip*`: the simulator's support table is incomplete for them.
