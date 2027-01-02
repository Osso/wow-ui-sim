# Addon module imports

PTR and World of Warcraft: Forever have `import(moduleName)`: it returns the value of an already-finished addon Lua file. It is no filesystem or package loader. The rules are VERIFIED in the code of PTR 12.1.7.70668 and Forever 1.60.1.70707 (answer 375 d1-d9), unless a line says more. `import` is absent in the images of Retail 12.1.5.70688 and Mists 5.5.4.70631 (VERIFIED, same answer); Era, Anniversary and Wrath have no readable image. Implementation notes live in [addon module imports](../wiki/systems/addon-module-imports.md).

## What it must do

### Completed module values

- [x] Publish values only after successful execution at the actual TOC/XML Lua-file loading boundary; imports do not execute files.
- [x] Return one original completed file value, including `nil`, `false`, tables and functions, preserving identity through garbage collection.
- [x] Reject imports of missing, self, or unfinished files with `Invalid import: No module with that name exists`; a failed file gives the same error.
- [ ] Keep only the first return value of a file. No return value and `nil` give `nil` without an error; `false` stays `false`.

### Module paths and addon boundaries

- [ ] Load TOC files from the selected addon directory without an implicit repository-local replacement; physical source paths must remain consistent with the root used for module provenance.
- [ ] The module name of a file is the addon folder, the folders and the file name without its last extension, joined with dots. The case of ASCII letters has no effect. That the first part is the addon folder name is INFERRED.
- [ ] A file whose path leaves the addon folder (`../Other/File.lua`) runs, but it is no module.
- [ ] An addon name alone means its init file: `import("Foo")` finds `Foo/init.lua`.
- [x] Resolve absolute logical paths as `Addon.Module` components without filesystem lookup; preserve requested addon and module spelling in the resolved identity.
- [x] Resolve a leading-dot path from the caller file directory; each additional leading dot ascends one directory.
- [x] Reject a relative path without a caller-file origin with `Invalid import: Can't perform a relative import from a non-module`.
- [x] Reject a relative path that escapes its caller addon with `Invalid import: Relative imports may only be used within the same addon`.
- [x] A name of dots only refers to the addon root (its `init` module); above or below the root it fails with `Invalid import: Relative imports may only be used within the same addon` or `Invalid import: Relative imports without a trailing identifier may only refer to the addon root`.
- [x] A value that is not a string fails with `Usage: import(moduleName)`, an empty name with `Invalid import: Module name is empty`. Only the text before the first NUL counts, at most 0x30b bytes; other arguments are ignored.
- [x] Reject an empty part inside a name, path separators, and control characters with `Invalid import: No module with that name exists`: no file has such a name.

### Dependencies and dynamic callers

- [x] Permit a disk-file caller to import another addon only when its direct required or optional dependency matches the target addon case-insensitively; same-addon imports do not need a dependency.
- [x] Reject an undeclared cross-addon disk-file import with `Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported`.
- [x] INFERRED: this test comes before that of the rest of the name, so `import("Other..B")` of an undeclared addon gives the dependency error.
- [x] Exempt a caller that is no module (a dynamic chunk, a file outside its addon) from the cross-addon direct-dependency check for absolute paths.
- [x] Preserve registered file provenance for delayed nested closures; dynamically compiled chunks remain dynamic even with a spoofed addon filename.

### Environments

- [ ] `_G` and the secure environment have separate `import` functions and separate modules. A file belongs to the environment that it was loaded for.
- [ ] Neither function sees a module of the other environment. A file that is loaded for both has two separate values (INFERRED).
- [x] Reject unfinished, failed, missing and non-TOC modules and undeclared dependencies without autoload or host-package fallback.

These executed Forever requirements reuse simulator policy justified by vendor `import('.Utility')` after the TOC-loaded `Utility.lua` returns a table. Clean-room answer 37 gives the argument rules, dots-only names and error texts of native `import` (VERIFIED for Forever, INFERRED for PTR). Native `require` does not exist (answer 374).

The client also has `Internal error: Modules not yet initialized`. That state cannot occur here: the module state exists before `import` does. Open point, UNKNOWN: the file identity of a caller that uses the `import` of the other environment; the simulator keeps the identity of the file.

### PTR original module consumers

- [x] Expose `import` on PTR and track completed TOC/XML modules through the same `ModuleRegistry` used by Forever.
- [x] Resolve both original `Blizzard_GamepadSmartNavigation/SmartNavigation.lua:1` and `Debug.lua:1` imports to the original Utility table, preserving identity and callable behavior through garbage collection.
- [x] Reject an unresolved Utility dependency even when its file exists on disk; imports do not execute it.

PTR's pinned 12.1.7.70493 `Blizzard_GamepadSmartNavigation.toc:6` loads `Utility.lua` before both consumers (:8, :11). `Utility.lua:1` constructs a local table and :551 returns it. Both consumers begin with `local Utility = import(".Utility");`. `SmartNavigationMixin:RefreshButtonGroups` uses its captured table at `SmartNavigation.lua:1642`; `SmartNavigationDebug:OnUpdate` uses its captured iterators at `Debug.lua:88,92`. No generated APIDocumentation declaration or Lua definition for `import` was found in this pinned cache.

### Profile isolation

- [x] Publish `import` in both PTR and Forever environments.
- [ ] `require` is absent in both environments of each client except the secure one of Wrath, whose native list is UNKNOWN.
- [ ] Keep `import` absent on the five unsupported profiles. The gate and tests exist, but their runtime absence selectors were not executed in this cycle.

Pure resolver tests cover path/dependency requirements; actual-rilua unit tests cover registry/value/provenance requirements. Grouped integration tests exercise the real TOC/XML loader, delayed/coroutine imports, dynamic chunks, secure environments, addon varargs and existing peer-file taint behavior. Current original-consumer execution and seven-profile compilation are recorded in the [PTR checkpoint](../wiki/systems/addon-module-imports.md#ptr-original-consumers--2026-10-25); unsupported-profile runtime isolation remains unverified.

## How it works

- [Addon module imports](../wiki/systems/addon-module-imports.md)
- [Addon loading pipeline](../addon-loading-pipeline.md)
- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-addon-source/src/` — file identity, logical path and direct-dependency resolver, load attempts and prototype-identity caller provenance.
- `crates/sim-system/src/lua_api/addon_modules.rs` — completed values, GC roots, and PTR/Forever `import` installation seam; ACTIVE gates publication and completion tracking.
- `src/lua_api/env.rs` — per-VM module metadata; module values and source closures are rooted in the Lua registry.
- `src/lua_api/mod.rs` — declares `addon_modules`; internal VM context re-export used by `addon_modules` on every profile; it does not publish Lua globals.
- `src/loader/lua_file.rs` — registers compiled-file provenance and publishes the existing execution helper's first return only after success.
- `src/loader/addon.rs` — loads files from the selected TOC source rather than substituting a same-named repository-local file.
- `src/lua_api/env_init/mod.rs` — installs the import of `_G`, and that of the secure environment after its copy of `_G`.
- `src/client_profile.rs` — selects the distinct Forever profile and interface version.

## Tests asserting this spec

- `crates/sim-addon-source` (`cargo test -p sim-addon-source`) — file identity, superseded attempts, caller provenance and location, plus resolver tests for absolute/relative resolution, addon boundary rejection, direct dependency authorization, dynamic absolute exemption, malformed requests, and exact errors.
- `crates/sim-system/src/lua_api/addon_modules.rs` — actual-rilua tests for completed values/GC identity and stack restoration, load boundaries, delayed/escaped closures, direct dependencies, spoofed dynamic sources, nearest dynamic origins, failed loads/replacement, non-reexecution and VM isolation.

- `tests/ptr_module_import.rs` — original selected SmartNavigation/Debug closure, original Utility identity/GC and real button-group changes, missing absolute lookup, and on-disk non-TOC rejection followed by completed-file success in a fresh environment. Each selector rejects constant/no-op import producers independently.
- `tests/addon_import.rs` — current Forever loader-boundary tests, including TOC dependencies, XML files, values, failed/self/forward imports and caller provenance.
- `tests/forever_bug_capture.rs` — absolute local TOC loading followed by real error-capture consumers; requires the local BugGrabber/BugSack sources.
- `tests/sandbox_dangerous_globals.rs` — profile-specific global/secure-environment exposure and absence of host package loading.
- `tests/wowforever_profile.rs` — distinct profile identity, client paths, TOC routing and build information.
- `tests/wowless_loader_import.rs` — PTR and Forever optional dependencies, relative-import errors and caller origin through the real addon loader.

## Binding checkpoint — 2026-10-15

Source integrated at `012df1e45`: the binding adds only `import` registration to the existing backend, not a stub or new loader. Current runtime-code `c2bf42c4f`, built at `57f8e0b10`, has saved bounded import/control execution and a completed-table/vendor-method probe; independent bounded reconciliation PASS. [Central receipt](../baselines/README.md#current-importevents-execution--2026-10-15) owns counts, artifacts, failing startup and limits. [Owning wiki checkpoint](../wiki/systems/addon-module-imports.md#forever-import-binding--2026-10-15) separates historical RED from current execution; native parity remains unknown.

## Known gaps (current cycle)

- [x] Independent bounded import/control verification and normal vendor-method probe passed at the recorded source.
- [ ] Unsupported-profile runtime isolation and clean startup remain open. Seven-profile compilation passes, but it is not whole-client runtime acceptance.
- [ ] Native Forever execution is not part of this task; the Wiki contract and local behavioral fixtures do not establish undocumented native edge cases.

## Out of scope

No generic Lua package loader, filesystem lookup at import time, native-client conformance claim, or inferred behavior for multiple returns, module-name case normalization, duplicate module names, failed reload replacement, separate module environments, or TOC module-registration annotations. Those source semantics are unspecified and are not simulator guarantees.
