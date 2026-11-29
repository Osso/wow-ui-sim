Retail and Forever addon queries expose actual selected TOC metadata and the existing startup initialization failure registry. The choice of version for a multi-interface TOC is a best guess, not native-verified.

## What it must do

- [ ] `C_AddOns.DoesAddOnHaveLoadError` follows the initialization result attributed to that addon, not unrelated addon failures.
- [ ] `C_AddOns.GetAddOnInterfaceVersion` reads the TOC Interface field. If multiple versions are supplied, select the highest declared version not exceeding the active interface; return zero when no compatible version is supplied (best-guess absence policy).

## Sources

VERIFIED declarations: Retail and Forever `Blizzard_APIDocumentationGenerated/AddOnsDocumentation.lua`:47,134. No calls in the pinned original consumer cache were found outside the declarations. INFERRED behavior from the TOC loader's selected metadata and initialization failure attribution; R88h answer files contain no matching native semantics.

Warcraft Wiki: https://warcraft.wiki.gg/wiki/API_C_AddOns.GetAddOnInterfaceVersion (compatible TOC version) and https://warcraft.wiki.gg/wiki/API_C_AddOns.DoesAddOnHaveLoadError (initialization error predicate).

## Implementation inventory

- `src/c_api/c_addons.rs`: state lookups and version selection.
- `src/lua_api/env_lifecycle.rs`: existing initialization failure registry and owner attribution.

## Tests asserting this spec

- `addon_metadata_and_load_errors_follow_real_toc_loads`
- `addon_interface_version_prefers_highest_compatible_declaration`

## Out of scope

Native invalid-addon argument errors and exact multi-interface version precedence.
