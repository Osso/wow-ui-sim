# Addon Module Imports

`require` is a WoW Forever-only loader import: it returns the first value of an addon Lua file that has already completed, without re-executing a file or consulting a filesystem/package loader. Loader integration landed in `78cf08372`; targeted loader evidence is 10/10 before formatting, extraction, and final verification.

## Content

`src/loader/lua_file.rs` registers each TOC or XML Lua file before execution, then publishes its first return only after successful completion. Missing, self, forward, and failed files therefore have no completed value. Registry roots retain returned values, including `nil`, `false`, tables, and functions, across GC; separate stored prototype metadata retains disk-file caller identity for delayed closures. Dynamically compiled chunks remain dynamic even when their source text resembles an addon path. Forever publishes `require` as an alias of the declared Rust `import` callback. A Lua forwarding wrapper would replace the source module’s frame at a Lua-to-Lua tail call. Keeping the shared direct callable preserves caller attribution and the generated audit's alias identity. This is simulator policy, not evidence of native callable identity.

`crates/sim-addon-source/src/import.rs` resolves logical `Addon.Module` and leading-dot relative paths without file lookup. Disk-file cross-addon imports need a direct `## Dep:` or `## OptionalDeps:` target, compared ASCII-case-insensitively. Same-addon imports need no dependency. Dynamic callers may use absolute imports without that dependency check, but cannot make relative imports because they have no disk-file origin. The registry returns the documented errors for no completed module, cross-addon escape, and a missing direct dependency.

`src/lua_api/env_init/mod.rs` installs the completed-module bindings before secure-environment copying. `addon_modules::enabled()` uses ACTIVE to select PTR and Forever for both publication and TOC/XML completion tracking. Both receive `import`; only Forever replaces `require` with completed-module lookup. Non-Forever profiles still remove `require` from the insecure sandbox and retain their existing secure binding. This does not add Lua `package`, `dofile`, `loadfile`, or host filesystem behavior.

Native Forever was not run. Multiple returns, module-name normalization, duplicate modules, failed-load replacement, and registration annotations remain source-unspecified and are not native-conformance claims.

## Forever import binding — 2026-10-15

The completed-module registry and `require` already work. Vendor `Blizzard_GamepadSmartNavigation` orders `Utility.lua` before consumers `SmartNavigation.lua` and `Debug.lua`; Utility returns a table, while both consumers call `import('.Utility')`. Commit `012df1e45` adds a direct Rust `import` registration using the same backend, only under `client-wowforever` at the existing pre-secure-copy seam. Current runtime-code `c2bf42c4f`, built at `57f8e0b10`, has saved bounded compilation/execution; independent bounded reconciliation PASS. No stub, new loader, autoload, host-package fallback or changed `require` contract.

Reused completion, dependency, identity, grammar and error behavior is **simulator compatibility policy** justified by those vendor calls. Native `import=require` semantics, identity, grammar and error parity are UNKNOWN; native new-test authorship alone is not execution proof.

| Capability | Evidence / remaining gate |
| --- | --- |
| Completed Utility versus absent binding | Actual source `136748f0b` probe first obtains a table through `require('Blizzard_GamepadSmartNavigation.Utility')`, then fails `type(import) == 'function'`: `IMPORT_BINDING_RED: completed Utility table; import=nil`. Process exit0 is not assertion PASS. |
| Existing backend | Historical pre-binding controls remain historical; current groups are separately executed, not additive. |
| New import consumers and restrictions | Saved current loader/sandbox/registry/path execution; normal probe confirms completed Utility identity and callable vendor method returning nil. No gamepad-root completion claim. |
| Separate models/startup | Earlier source136 model/render/GPU evidence remains separate; current startup is captured but failing. |
| Binding acceptance | Independent bounded report accepted; native parity, cross-profile and broader acceptance remain open. |

[Central receipt](../../baselines/README.md#current-importevents-execution--2026-10-15) owns current evidence root, exact counts, binary inventories, probe markers, failing startup and accepted independent bounded report. Historical RED is retained under the earlier receipt linked there. The [separate enum follow-up](../../specs/forever-finite-constants.md#provider-and-experience-enums--source-checkpoint-2026-10-15) owns its pending gates; actual new gamepad root failures stay open. Baseline JSON copying remains main-owned.

## PTR original consumers — 2026-10-25

The [contract](../../specs/addon-module-imports.md#ptr-original-module-consumers) cites the pinned PTR TOC, original imports and original Utility return. PTR previously executed Utility without recording its return and did not install `import`. The repair reuses `ModuleRegistry` rather than creating another model or patching SmartNavigation. Unsupported profiles keep an absent registry; no filesystem fallback is added.

`tests/ptr_module_import.rs` discovers the game-screen addon and loads its original dependency closure. It compares both consumers' captured Utility table with the completed absolute import and the table captured inside original `FindButtonGroups`, checks identity after GC, and calls original `RefreshButtonGroups` before and after removing a real child button (two entries become one). A missing absolute lookup rejects an unconditional table-return producer. The negative fixture retains byte-identical original source but leaves its on-disk Utility outside the TOC; its original first-line import must reject it. A fresh environment then loads Utility before the same original consumer and must succeed, rejecting an unconditional NoModule-error producer. Each selector independently rejects constants/no-ops.

| Capability | Executed proof / limit |
|---|---|
| Original PTR imports and Utility behavior | Both exact GREEN selectors pass; byte-identical producer-only RED selectors fail at original SmartNavigation.lua:1 / Debug.lua:1. |
| PTR / Forever binding policy | Both environments' import and existing require surfaces pass their exact sandbox selectors. |
| Forever preservation | All fourteen existing loader-boundary cases pass on the private supplied 70532 source copy. |
| Seven-profile compilation | All-target checks pass with zero warnings on Retail, PTR, Forever, Wrath, Mists, Era and Anniversary. Unsupported-profile runtime absence selectors were not run. |

Stock at frozen master `8b9e4b62e` changes from **270 keys / 376 occurrences to 260 / 366** on PTR; Forever stays byte-exact **26 / 26**. The six added raw PTR keys replace existing failures, not new defects: the voice-transcription event pair has changed counter-derived anonymous names, while the CompactArenaFrame ClearBlockedAuras and FriendRequestsListTemplates pairs gain a CreateFrame-hook stack entry. Original SmartNavigation.lua:133 / :204 now installs that hook after its import succeeds. Full old/new keys and all six individual emitter/predecessor dispositions remain in the lane handoff; raw maps were not normalized. This is not clean startup.

Original runtime and PTR/Forever/Retail all-target proof is from `de3754ea8^` (`610cc8e91`). `de3754ea8` removes only the internal WowLuaAppData re-export cfg: its old predicate was already true on those three profiles, so nothing they compile changes. The four classic normal-library scopes have fresh zero-warning checks. The later oracle-only test change reruns just the two changed PTR selectors on RED and GREEN; no producer changes or other runtime reruns are included.

C_GamePad publication and event registration are separate gaps, not part of this loader repair. Native import grammar/error parity remains unknown.

## Sources

- [Addon module imports spec](../../specs/addon-module-imports.md) — contract and explicit proof limits.
- [Forever require contract](/tmp/wowforever-require-contract.json) — Warcraft Wiki revision 6879760 capture.
- `78cf08372` — loader completion and profile-exposure integration.
- [Module registry](../../../crates/sim-addon-source/src/registry.rs), [resolver](../../../crates/sim-addon-source/src/import.rs) and [Lua adapter](../../../src/lua_api/addon_modules.rs) — runtime mechanics.

## See Also

- [[addon-loading]] — TOC/XML file execution.
- [[client-profiles]] — profile-specific publication.
