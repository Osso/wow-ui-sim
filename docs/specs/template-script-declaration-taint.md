# Template-script declaration taint

Generated XML template scripts retain the declaration's security origin when a different addon constructs the frame. See [XML template system](../xml-template-system.md) for template application.

## What it must do

- [ ] Trusted XML method-only and fallback handlers remain trusted when a tainted addon creates the frame, except in combat lockdown; see [script taint source](script-taint-source.md).
- [ ] Addon XML method-only and fallback handlers remain tainted when clean code creates the frame.
- [ ] A tainted addon method override remains tainted under a trusted XML handler.
- [ ] Applying XML template scripts restores the constructor's caller taint.
- [ ] Runtime `OnLoad` dispatch isolates the constructor's taint while retaining each handler's declaration taint, so deferred callbacks created by trusted initializers remain trusted and addon-created callbacks remain tainted.
- [ ] Declaration origin uses the same existing loader classification as compiled addon chunks, including internal Blizzard folder names without AllowLoad metadata.

## How it works

- [XML template system](../xml-template-system.md)
- [[taint-system]] in the [wiki](../wiki/systems/taint-system.md)

## Implementation inventory

- `src/toc/mod.rs` — shared existing addon-code classification policy.
- `src/loader/xml_frame/preparation.rs` — records XML declaration origin when registering a template.
- `src/xml/template.rs` — stores the origin alongside a registered template.
- `src/lua_api/globals/create_frame/template_chain.rs` — applies the whole template under that origin.
- `src/lua_api/globals/create_frame/template_chain/runtime.rs` — invokes `OnLoad` across the native callback boundary and restores constructor taint.

## Tests asserting this spec

- `tests/xml_templates/registry.rs` — trusted, addon-defined, and overridden method/fallback behavior.

## Known gaps (current cycle)

- [ ] Grouped regression GREEN and full startup replay await the sole Cargo build owner.

## Out of scope

HookScript factories, other callback boundaries, vendor Lua, and changes to the loader's existing trust policy.
