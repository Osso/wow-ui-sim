# Addon Loading

The addon loading pipeline discovers addon directories, parses TOC files, loads Lua and XML files in declared order, applies templates, fires startup events, and initializes SavedVariables.

## XML identity and startup callbacks

**VERIFIED (Retail 70688 and Forever 70707):** anonymous XML regions have no global name. `$parent` uses the nearest named ancestor or `Top`. The loader must not use the substitution string to find the owner. The generated layer chunk returns widget tables. Rust uses their native backing IDs, not the mutable Lua dispatch token in `[0]`. Direct button and font paths retain the declared owner across `OnLoad`. See [anonymous regions](../../specs/anonymous-xml-regions.md) and [frame bindings](../../specs/anonymous-xml-frames.md).

**VERIFIED (Retail cache):** `Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua` captures `C_Macro.SetMacroExecuteLineCallback`, clears it, and uses the captured function at `PLAYER_ENTERING_WORLD`. The [surface audit](../../specs/api-surface-audit.md) checks this entry before loading addons. See [macro lines](../../specs/macro-line-callback.md) and [protected calls](../../specs/securecall-errors.md).

**VERIFIED (Retail 70688 and Forever 70707):** only eleven events support plain callback registration. `MINIMAP_PING` alone passes the unit callback name gate. Use [ordinary callbacks](../../specs/global-event-callbacks.md) for eligible event names, not as a substitute for `Frame:RegisterEvent` in event-producer tests.

## Fast XML script groups

`template_chain.rs` collects `OnLoad` and `OnUpdate` in the base group. The actor-only group adds `OnAnimFinished`, `OnModelCleared`, `OnModelLoaded`, and `OnModelLoading`; actor validation accepts all six. Putting a shared handler in both installation groups chains the instance function twice (for example, `child,child,base` for `inherit="append"`). The generated Lua slow path already installs one binding per handler.

## Inline XML script compile reports

**VERIFIED (clean-room items 8 and 24, Retail 70688 / Forever 70707):** Both inline `<Script>` and `<Script file>` report compilation errors during XML load, before invocation. An inline failure produces one normal error report; the XML status call does not report it again. `report_inline_compile_error` in `src/loader/xml_file.rs` reports the inline error and returns the diagnostic. The file path reports through `compile_from_source` before invoking a loaded chunk.

**WOWLESS-ONLY / UNKNOWN:** The pinned `Wowless/asynctests.lua` load-error case expects no deferred Lua error for this inline body. The simulator does not enqueue a deferred `LUA_WARNING` here; `tests/wowless_lua_warnings.rs` uses an external script compile failure as a positive control. The findings do not establish native `LUA_WARNING` event delivery count, `C_AddOns.LoadAddOn` return or throw, the final error sink, or caller taint.

## AnimationGroup warning location

**VERIFIED (clean-room item 27, Retail 70688 / Forever 70707):** `enableSourceLocationLookup` defaults to `1` and is archived. Native warning formatting reads the source ID and the active region-load line, then stores the resulting text before `LUA_WARNING` dispatch. A later CVar write does not change queued text. For a frame's nested `AnimationGroup`, the warning uses the region cursor, not the group element's line (region loaders `0x140538280` / `0x14054b150`; formatters `0x140596430` / `0x1405aa3a0`).

**VERIFIED (clean-room items 27g and 27h):** the shared Region store uses the line of a registered Frame tag or a loaded layered `Texture`, `MaskTexture`, `FontString`, `Line`, or [`VectorGraphics`](xml-template-system.md#layered-vectorgraphics), with or without a `name`. Inline children leave this line set when they return. Each `<Anchor>` and each admitted Frame handler writes its own line, not the wrapper's line. Unknown handlers do not write; handlers rejected for the object or for invalid Lua still write first. AnimationGroup and Animation do not write the cursor.

**VERIFIED (clean-room items 27h and 27i):** the XML dispatcher starts with the root element's line. Nested XML and external Lua loads save and restore the caller's file ID and line; external Lua starts at line 1. Each compiled top-level child writes its own line before dispatch; wholly unknown raw tags do not. A standalone top-level `AnimationGroup` emits no invalid-looping warning, even with a preceding include or script; only the nested `Animations` route under a Frame writes that warning using the active region cursor. The simulator keeps the looping-warning cursor in a pass local to each XML file. **UNKNOWN:** dynamic type registration routes. Other warning paths and profiles are not covered by this model.

## Blizzard UI cache & per-profile setup

The `wow-sim` unit-test executable never auto-syncs missing or stale UI sources, including reload child processes. It reports the expected Retail/PTR pin and requires explicit cache preparation. The regression starts the original reload consumer in child processes with isolated stale and missing `XDG_CACHE_HOME` trees, then checks rejection and unchanged cache bytes. This prevents the 2026-11-12 incident in which concurrent unit tests from different pins rewrote the shared Retail cache. Normal user-facing startup still syncs. See the [cache-isolation contract](../../specs/casc-loading.md#unit-test-startup-cache-isolation). Profile cache directories are not yet pin-versioned.

The Blizzard UI source isn't checked into this repo. Runtime loading reads the active profile from a user-cache tree:

```
~/.cache/wow-ui-sim/blizzard-ui/retail/AddOns
~/.cache/wow-ui-sim/blizzard-ui/ptr/AddOns
~/.cache/wow-ui-sim/blizzard-ui/wrath/AddOns
~/.cache/wow-ui-sim/blizzard-ui/mists/AddOns
~/.cache/wow-ui-sim/blizzard-ui/era/AddOns
~/.cache/wow-ui-sim/blizzard-ui/anniversary/AddOns
```

The active profile (selected by the `client-*` cargo feature; see [[client-profiles]]) is the only one the loader reads from at runtime. Multiple profile caches can coexist on disk so a developer can flip features without replacing another profile's files.

`wow-cli casc sync-blizzard-ui` populates the active profile cache from the matching committed manifest in `data/blizzard-ui-files/<profile>.txt`. It writes `.wow-ui-sim-blizzard-ui-complete` plus `.wow-ui-sim-blizzard-ui-provenance` after the manifest is synced. For non-pinned products, provenance records the requested `.product.db` product's version, active build key, optional install key, profile, and compiled manifest hash; a mismatch removes only the active profile cache before extraction, so rebuilt patch syncs refresh automatically. `.build.info` is not an authority or fallback for this selection. CASC-backed manifests use the active product (`wow` for retail); pinned PTR 12.1.5 uses `wowxptr` CDN ranges, not local `wowt`. Wrath uses the separate route below. Retail `retail.txt` mirrors the complete Gethe `live` AddOns tree, including `Classic/` and `Mainline/` family variants. That source completeness does not make both variants load: retail TOC `[Family]` substitution selects `Mainline`, and profile-aware TOC/game-type filtering governs addon discovery.

`scripts/setup-blizzard-ui.sh` and `scripts/setup-blizzard-ui.ps1` are compatibility wrappers around the same sync command. Their optional profile argument is accepted for old workflows, but the Cargo feature still selects the active profile.

```bash
wow-cli casc sync-blizzard-ui
./scripts/setup-blizzard-ui.sh
./scripts/init-worktree.sh
```

`scripts/init-worktree.sh` is the bootstrap for a fresh worktree: it syncs the active profile cache so startup, benchmarks, and tests can find Blizzard addon sources. Without the completed cache, or when required profile files are missing from an otherwise completed cache, normal non-test startup re-runs the sync/reports the stale `~/.cache/wow-ui-sim/blizzard-ui/<profile>/AddOns` tree instead of falling back to repo-local symlinks.

Wrath uses the separate pinned source route described in [client profiles](client-profiles.md#runtime-cache), not CASC UI-source extraction. Asset CASC selection is unchanged.

For CASC-backed profiles, there is no repo-source fallback. Missing manifest entries fail the sync so the CASC/listfile/install problem stays visible. If active-product CASC metadata resolves a file but the local streaming install lacks the archive chunk, sync may fetch that missing authoritative chunk from Blizzard CDN by encoding key; this is still CASC-backed, not a source mirror.

## Addon Discovery and TOC Parsing

`find_toc_file()` (`src/loader/mod.rs`) prefers `{AddonName}<suffix>.toc` (suffix is profile-dependent: `_Mainline` retail, `_Wrath` wrath, `_Mists` mists, `_Vanilla` era + anniversary) over `{AddonName}.toc` over the first `.toc` whose name doesn't carry another profile's suffix. The suffix table and exclude list live in `active_profile_toc_suffix()` / `other_profile_toc_suffixes()`. See [[client-profiles]].

`TocFile` fields: `addon_dir`, `name`, `metadata: TocMetadata` (an exact-key `HashMap<String, String>` plus a case-insensitive key index for `GetAddOnMetadata`, see [metadata lookup](../../specs/addon-metadata-lookup.md); Interface version, Title, Dependencies, RequiredDeps, OptionalDeps, LoadManagers, LoadFirst, UseSecureEnvironment, LoadWith, LoadOnDemand, SavedVariables, SavedVariablesPerCharacter), `files: Vec<PathBuf>` for TOC-order addon loading, and `file_is_bootstrap: Vec<bool>` marking inline `[Bootstrap]` entries without moving them.

TOC parsing strips `#` comments, applies the [modeled text-locale rule](../../addon-loading-pipeline.md#toc-file-parsing) (see [locale/BOM investigation](../investigations/integrated-source-and-factory-proof-2026-10-09.md#toc-locale-selection-and-bom-metadata--later-runtime-green-pending) for source-only repairs and pending GREEN proof), and skips `[AllowLoadGameType]` lines unless any inline gametype matches the active profile's allow-list (retail: mainline/standard; wrath: wrath/wrath_classic/classic; mists: mists/mists_classic/classic; era: vanilla/classic_era/classic; anniversary: vanilla/classic_anniversary/classic; Forever: camelot/mainline). Inline game types may be comma- or whitespace-delimited, so `[AllowLoadGameType vanilla tbc mainline]` admits the current retail `mainline` file. It substitutes `[Family]` for the profile's family-subdir (Mainline for retail/PTR/Forever; Classic for wrath/mists/era/anniversary), substitutes `[Game]` for the active profile's game subdir (Forever: Camelot), and normalizes backslashes. Path resolution is case-insensitive for Windows/macOS compatibility. See [[client-profiles]] for the full profile-aware tables.

**VERIFIED (simulator selection logic and pinned TOCs):** Forever's active game types are `camelot` and `mainline` (`src/toc/mod.rs`), but its pinned `Blizzard_EncounterJournal.toc` allows only `standard, classic`; `TocFile::is_game_type_restricted()` therefore excludes the addon before its `[Family]` entries can select `Mainline/Blizzard_EncounterJournal.lua`. Retail selects `Blizzard_EncounterJournal_Mainline.toc`, whose `AllowLoadGameType: mainline` matches Retail's active types. An inline `mainline` annotation is eligible on Forever, but it does not override a rejected addon-level TOC.

### Session TOC locale and cache

VERIFIED (source only): `SimState::set_toc_locale(TocLocale::new("ptBR", "EU"))` sets the loader input before discovery by creating a `TocCache` with that pair. The default is `enUS`/`US`. The cache passes its locale to the TOC parser and shares successful parses by path, including reads during the secure dependency pass. ReloadUI replaces the parsed cache but copies the locale input into the new cache.

VERIFIED (source only): XML `<Script file>` and `<Include file>` use the same cache input for `[AllowLoadTextLocale ...]` as TOC file entries. The gate uses configured text locale, not the regional directory; XML does not expand TOC path variables. See the [regional locale contract](../../specs/toc-regional-text-locale.md) for mappings and profile limits.

### Screen-qualified dependency declarations

VERIFIED (native R13, Retail 12.1.5.70688; the screen-mismatch result and `Both` mask are also verified on Forever 1.60.1.70707 and PTR 12.1.7.70668): an unannotated required dependency whose target is restricted to the other screen fails with `DEP_WRONG_ACTIVE_INTERFACE`. Loading that target directly on the wrong screen fails with `WRONG_ACTIVE_INTERFACE`. A `Both` target passes its own screen check and remains required; other dependency checks still apply.

VERIFIED (native R13, Retail 70688): a trailing `[AllowLoad glue]`, `[AllowLoad game]`, or `[AllowLoad both]` is a condition on the whole TOC header line. The client checks it before dispatching the directive or splitting dependency names. A rejected line contributes no dependencies; an accepted line has the bracket removed. Values are exact and case-insensitive: an unknown value or `glue game` has an empty mask and rejects the line. Names split only on ASCII spaces and commas. Use separate lines for different conditions. The line condition does not change the target addon's own `AllowLoad` mask. Forever's complete bracket grammar is partial evidence; PTR's is unknown.

VERIFIED (native R13, Retail 70688): `GetAddOnInfo` and `IsAddOnLoadable` skip active-screen checks. INFERRED: when other checks pass, these queries can report an addon loadable while `LoadAddOn` rejects its required dependency. Optional dependencies are not recursively validated, and their load failures are ignored. VERIFIED (R13, Retail 70688): in insecure TOC mode, `AllowLoad` is ignored and the addon keeps the Game default. INFERRED (R64 Q1): ordinary third-party AddOns use that parser mode. The simulator therefore retains Game-only selection for non-builtin addons; explicit Glue/Both headers do not enable Glue discovery. The former `GameLazy`/`GlueLazy` discovery expectation is superseded; see the [screen contract](../../specs/addon-load-phases.md#screen-selection).

The simulator stores dependency declarations by header line. `TocFile::dependencies_for_screen` and `optional_deps_for_screen` filter whole lines before returning names; runtime loading maps the two wrong-screen errors above, and startup discovery uses the same line filter. It checks the required dependency chain before startup files run. Query APIs retain their separate screen-agnostic loadability path.

`[Bootstrap]` never reorders files within an eager TOC: `Before.lua → Bootstrap.lua [Bootstrap] → Normal.lua` stays literal. Under the cumulative `retail-12-1-0` startup path (retail 12.1 and PTR), eligible Blizzard LoadOnDemand TOCs with annotated files enter the same dependency-ordered startup stream as `BootstrapOnly` nodes; this is not a global pre-pass. They execute only their annotated entries and return to not-loaded state. The first later full load skips already-executed bootstrap files; later full loads remain idempotent. Classic profiles retain their existing startup selection. Bootstrap files referenced by an active profile's manifest or TOC must be represented in that profile's required-entry set so stale completed caches are rejected when the file is missing. Retail and PTR both require `Blizzard_CooldownBroadcaster_Bootstrap.lua` for the current 12.1 manifest; stale PTR-only filtering previously let retail accept an incomplete cache.

### Bootstrap-only dependency boundary

Startup first closes hard dependencies for eager full roots, then inserts bootstrap-only nodes. It must not close dependencies again after that insertion: doing so promoted a bootstrap-only `Blizzard_BarbershopUI` owner’s `RequiredDep: Blizzard_CharacterCustomize` from LoD to `Full`, loading the actual stray `CharCustomizeFrame` producer during startup. Commit `003128db2` removes that second closure. Eager full-root dependencies still load at startup; an explicit later full owner load still loads its dependencies before the owner’s remaining files. The synthetic lifecycle regression was RED before the change and GREEN after it (`/tmp/bootstrap-startup-red-20260925.log`, `/tmp/bootstrap-startup-green-003128db2.log`). This is a bounded simulator/source model, not native-proven dependency semantics; GUI and final checks remain pending.

### Retail Encounter Journal publisher

Retail's `Blizzard_EncounterJournal_Mainline.toc` marks the addon LoD and its bootstrap entry `[Bootstrap]`. That file defines `CanShowEncounterJournal`, consumed by `EJMicroButtonMixin:OnClick` at `MainMenuBarMicroButtons.lua:1635`. Restricting bootstrap startup to `retail-12-1-5` left this retail 12.1 global nil while `KeybindFrames_InQuickKeybindMode` already existed. The actual click reproduced the nil call and left the journal closed (`/tmp/pi-retail-micro-menu-red.*`). Promoting the existing gate to `retail-12-1-0` loads the publisher rather than shimming the query. The process-level [micro-menu test](../../../tests/micro_menu.rs) now uses normal startup and requires an error-free open/close sequence; GREEN is pending a build slot.

## Load Flow (`src/loader/addon.rs`)

VERIFIED (cache-count regression and ReloadUI lifecycle tests): each UI session parses a TOC file once. `toc::TocCache` on `SimState` shares `Rc<TocFile>` between discovery, enable state, registration, startup loading and `C_AddOns` runtime loads, and ReloadUI starts a new cache ([contract](../../specs/toc-session-cache.md)).

During startup, discovery loads non-LoadOnDemand roots plus explicit LoadOnDemand startup roots and their hard dependencies. The cumulative `retail-12-1-0` epoch additionally places eligible Blizzard LoD TOCs with `[Bootstrap]` entries into that ordered stream as bootstrap-only nodes. Full startup roots run complete TOCs; bootstrap-only nodes run only annotations and do not receive full-load `ADDON_LOADED` delivery. The first later `C_AddOns.LoadAddOn` runs remaining files; later calls are idempotent. Other LoD addons remain metadata-only until explicitly loaded.

`AddonContext` holds `name`, private Lua `table`, and `addon_root`. Per-file process:
1. Check local overlay at `./Interface/AddOns/{addon}/{file}` first, fall back to addon root
2. `.lua` → `load_lua_file()`: strip BOM, transform path to `@Interface/AddOns/...` for debugstack, execute with `(addonName, addonTable)` varargs
3. `.xml` → `load_xml_file()`: parse with quick_xml, dispatch elements (Script/Include → load file; Font/FontFamily → create font object; ScopedModifier → recurse; frames → `create_frame_from_xml()`). XML Script/Include file attributes use the TOC text-locale filter and trailing-annotation stripping before path resolution; selected enUS references execute in order, while non-enUS references are skipped. The temporary-addon [regression](../../../src/loader/tests/xml_basics_extra.rs) covers both Lua Script and nested XML Include.
4. After each `.lua` file: install the inferred `ModelSceneControlButtonMixin.OnLoad` no-op if absent and guard `PetActionBarMixin.Update` when the action-button list is empty. `PerksModelSceneControlButtonMixin.OnLoad` is supplied by the Perks Lua provider before its XML consumer.

`LoadResult` includes per-addon timing breakdown: `io_time`, `xml_parse_time`, `lua_exec_time`, `saved_vars_time`.

### Wrath file-load diagnostics

The [Wrath diagnostic contract](../../specs/xml-load-diagnostics.md) supersedes the earlier X2 Lua-handler assumption. `xml_file.rs` classifies typed open/parse errors at discovery and passes an explicit warning vector through recursive traversal; missing external Lua IO is recorded before continuation. `addon.rs` owns that vector and avoids duplicate propagated XML warnings. The original first-child-error return remains internal; lowercase Include shares Wrath continuation, and external Script inline bodies still run. Genuine Lua compile/runtime/OnLoad errors retain their existing handler paths.

Native 12340 calls these STATUS_ERROR entries. Simulator retains exact texts in existing `LoadResult.warnings` / `LoadDiagnostics.warnings` strings and uses existing emission unchanged: no new severity metadata or logging path. `file_diagnostics.rs` derives backslash virtual paths lexically relative to the addon root (INFERRED mapping), including collapsed parent components; FrameXML uses `Interface\\FrameXML`. Optional context headings and FrameXML.log writing are excluded. Original-consumer RED→GREEN, Wrath67 and Retail61 bounded cases pass; stock receipts live in the owning spec. Retail's existing pathless parse-error report is deliberately preserved. FrameXML alone does not publish ScriptErrorsFrame, so its unchanged DebugTools TOC is explicitly loaded in that test. Other profiles retain simulator routing; native modern Retail behavior is UNKNOWN.

### Opted-in addon namespace access — bounded runtime proof

`d91ac3476` retains the actual shared second chunk argument before file execution in [addon loading](../../../src/loader/addon.rs). [c_addons_local_table.rs](../../../src/c_api/c_addons_local_table.rs) roots namespace records in the VM registry, not SimState, and gates `C_AddOns.GetAddOnLocalTable` on loaded state, TOC opt-in and actual Blizzard-code classification. The query authenticates the original selector and rejects insecure Blizzard access without loading a target or manufacturing a table. [Addon-local-table spec](../../specs/addon-local-table.md) owns identity/lifetime/access policies and native unknowns. All six pre-fix tests reached missing registration; later GC/security assertions were unreached. Sealed Retail `e3978fd48196` now passes all six, exit0, reaching namespace identity, mutation, GC retention and security boundaries; disabled-loader3 and namespace-freeze1 controls also pass. Numeric selectors, unload and native behavior remain unknown; [shared four-producer evidence boundary](lua-api.md#current-pet-hover-and-follower-instance-models--bounded-runtime-proof) separates earlier animation/role proof.

### Idempotent Loaded-Addon Loads

`load_addon_internal()` checks the `SimState` addon record before executing files. If the same addon is already marked loaded, the call returns an empty `LoadResult` without re-running Lua/XML files or post-load patches. This preserves mutable registries created by earlier files, including `StaticPopupDialogs`, and prevents repeated dependency encounters from replacing state. The separate loading transaction still handles in-progress re-entry: an addon is not marked loaded until its files and post-load work complete.

Retail 12.1 removes public `GetInventorySlotInfo`, while current `Blizzard_TransmogShared` uses `C_PaperDollInfo.GetInventorySlotInfo` directly. It has no loader-scoped legacy-global exception. See [[transmog-inventory-slot-scope]] for the retired stale-source workaround.

## Secure Dependency Replay and Library Allowlist

**VERIFIED (simulator source):** secure dependency resolution visits optional dependencies before required dependencies, then loads the consumer's files. Ordinary and secure loaded states are separate. An unmarked dependency with no ordinary loaded state receives an ordinary request before its secure request; a prior ordinary load does not satisfy the secure state. TOC file filters and explicit per-file environment overrides still apply. Evidence: pr46-49-decomp-answers.md, sections R88t.t1.

**VERIFIED (native Retail 12.1.5.70688, R88t.t1):** `AllowLoad: Both` permits Glue and game phases but does not select an environment. Secure mode is inherited by dependencies without their own secure directive. Dependencies load before the current addon's files, and an already-loaded mode can return success without re-running that mode's files. The initial once-per-default-file-path claim is **INFERRED**, not a native guarantee. Evidence: pr46-49-decomp-answers.md, sections R88t.t1.

**VERIFIED (native Retail 12.1.5.70688, R88t.t1):** the secure request is not conditional on success of the earlier ordinary request. **VERIFIED (simulator source):** the loader now attempts the secure request before it propagates an ordinary request error. **UNTESTED in the simulator:** no evidence-backed input makes only the ordinary request fail; a Lua file diagnostic is not proof of a failed load request. Evidence: pr46-49-decomp-answers.md, sections R88t.t1.

**VERIFIED (native Retail 12.1.5.70688, R88t.t3):** direct dependency orchestration resolves names and requests modes without copying ordinary globals into secureenv. This does not settle transitive copying through every called function or script; that behavior remains **UNKNOWN**. The per-member R88y flag census, verified-only manifest, and explicit library/global routes are recorded in the [taint-system dual-environment section](taint-system.md#dual-lua-environment). The simulator reruns that manifest after screen-specific registrars; this does not add a blanket `_G` copy. Evidence: pr46-49-decomp-answers.md, sections R88t.t3, R88y.

A separate compatibility path, `maybe_replay_blizzard_lua_in_secure_env()`, replays selected shared libraries after ordinary loads when the addon is not itself secure-loaded. **VERIFIED (simulator source):** the legacy allowlist is `Blizzard_SharedXMLBase`, `Blizzard_PrintHandler` (see [print](../../specs/print-function.md)), `Blizzard_SharedXML`, `Blizzard_FrameXMLUtil`, `Blizzard_CombatLogBase`, `Blizzard_CatalogShopSharedTemplates`, `Blizzard_CatalogShopSharedUtil`, `Blizzard_AsyncRequest`, `Blizzard_GameTooltip`, and `Blizzard_RaidWarning`; Mists/Era/Anniversary skip `Blizzard_CombatLogBase` because those files require public FrameXML masks. PTR, Mists, Era and Anniversary also replay `Blizzard_SharedXMLGame`: **VERIFIED (vendor source):** the Classic `Blizzard_PrivateAurasUI.lua:386` reads `CompactRaidGroupTypeEnum`, which that addon defines, in the secure environment. Mists, Era and Anniversary also replay `Blizzard_FrameXMLBase`: **VERIFIED (vendor source):** the Classic `Blizzard_StoreUI.toc` declares it, and `StoreFrame_HasFreeBagSlots` reads its `NUM_BAG_SLOTS` in the secure environment. The same clients replay `Blizzard_GlueParent` and get the frame `GlueParent` in the secure environment, because the store calls `GlueParent_AddModalFrame` on the glue screens (native order INFERRED). Forever extends replay membership by walking the TOC dependency closure of enabled secure addons; this replaces the former `Blizzard_SharedXMLGame` exception and has no per-addon branch. **INFERRED (R88cj pending):** TOC dependency closure is the general selector for those replay libraries; native parity is not yet established. This remains an explicit compatibility route, not generic mirroring of `_G`. **VERIFIED (simulator source, decision A):** Retail 12.1.5 skips this replay and uses the R88g.1 secure-dependency pass instead. PTR and other non-Forever profiles retain their prior replay selection; replayed files and generated secure XML chunks run with `fenv = __secureenv`, not the Retail-only lt-635e replay proxy.

**VERIFIED (Retail simulator test, fallback cleared):** secure execution of `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua` provides the original `TooltipDataProcessor`; dependency-owned `CopyTable` and `GetFrameMetatable` are also present. R88i.1 verifies the native name/handler pair-list route for `GetFrameMetatable`, with no per-name flag. See [the taint system](taint-system.md#dual-lua-environment) for the base-name and registration evidence. Evidence: pr46-49-decomp-answers.md, sections R88g.1, R88i.1, R88i.2.

**VERIFIED (Retail and Forever simulator, 2026-11-20):** secure XML mixin resolution reads `__secureenv` while a `UseSecureEnvironment` addon loads. The selected Retail `PrivateAuraMixin:OnEnter` test passes after loading all addon TOC metadata before startup; Forever now replays the tooltip handler through the secure addon's TOC dependency closure. Both original OnEnter tests pass with distinct aura IDs 301 and 302, and both stock `--no-addons --no-saved-vars lua-errors` runs return `[]`. **VERIFIED (simulator source):** during `SecureDependency`, XML files from an already ordinary-loaded dependency are skipped as a class, while its Lua files still load; this replaces the `RaidWarning.xml` name/path condition and prevents duplicate XML frame creation. **INFERRED (R88cd):** native secure-addon XML mixins resolve in the active secure environment, consistent with the secure-only getter used by the untainted Blizzard consumer. **INFERRED (R88cj pending):** Forever's dependency-derived replay rule matches native selection; native evidence is pending.

`Blizzard_FrameXMLUtil` is replayed because secure `Blizzard_AuraContainer` resolves `AuraUtil.DefaultAuraCompare` and `AuraUtil.UnitFrameDebuffComparator`. Public-only loading left `__secureenv` with stale `AuraUtil`, aborting TargetFrame aura initialization before `FocusFrame` creation. **VERIFIED (TOC metadata):** secure `Blizzard_PrivateAurasUI` declares `Blizzard_RaidWarning` and `Blizzard_SharedXMLGame` dependencies; Forever's closure walk includes their transitive providers without naming those addons in the rule. Secure dependency passes skip XML for dependencies already loaded ordinarily, but retain their Lua helpers. Coverage includes `loader::tests::lua_loading::blizzard_frame_xml_util_replays_aura_comparators_into_secure_environment`, `loader::tests::lua_loading::blizzard_lua_files_follow_profile_secure_replay_policy`, `tests/blizzard_combat_log_processor_loads.rs::blizzard_combat_log_base_replays_util_into_secure_environment`, `tests/blizzard_catalog_shop_shared_util_loads.rs::blizzard_catalog_shop_shared_util_replays_helpers_into_secure_environment`, and the selected private-aura consumer tests.

## Blizzard Addon Load Order

Retail and PTR Blizzard startup discovery is root-and-closure based. Eligible non-LoadOnDemand built-in directories are roots after screen/profile filtering. Built-in means `Blizzard_*` or a top-level folder in the active `data/blizzard-ui-files/<profile>.txt` manifest (`blizzard_ui_sync::is_builtin_addon_folder`), mirroring the client's interface-data addon list (`ui-toc-list.txt` includes `Deprecated_PaperDoll` and `middleclass`); the same predicate keeps those addons untainted and `SECURE`. The candidate pool also contains eligible LoadOnDemand built-in TOCs and eligible non-built-in TOCs; discovery retains the transitive `## Dependencies:` and `LoadManagers` closure plus explicit LoD startup roots, then topologically sorts it. `Blizzard_Game` depends on `Blizzard_TimeManager`, `Blizzard_CooldownBroadcaster`, `Blizzard_BoostTutorial`, and `Blizzard_CombatLog`; CombatLog's declared `Blizzard_CombatLogBase` and `Blizzard_CombatLogProcessor` dependencies load before it, publishing `CombatLog_LoadUI` before `PLAYER_LOGIN`. `Blizzard_MacroUI` and `Blizzard_TrainerUI` are standalone Game-only LoD roots, publishing `MacroFrame_LoadUI` and `ClassTrainerFrame_LoadUI` while retaining their LoD metadata and glue-screen exclusion. `Blizzard_AchievementUI` is another standalone Game-only LoD root: its complete TOC publishes `AchievementFrame_LoadUI` before `AlertFrame` handles `ACHIEVEMENT_EARNED`, restoring the real achievement-toast queue path while retaining its LoD metadata and glue-screen exclusion. `Blizzard_Transmog` is also an explicit Game-only LoD root; its complete TOC publishes `Transmog_LoadUI` from `Blizzard_Transmog_Bootstrap.lua` and registers the Transmogrifier interaction without introducing a bootstrap-only pass. `Blizzard_RaidUI` is an LoD startup root that depends on `Blizzard_RaidFrame`, so RaidFrame loads first and RaidUI is ready before startup events. An LoD key in the implicit startup-dependency map is selected as a root. Thus retail `Blizzard_TutorialManager` pulls `middleclass` before itself, and `Deprecated_PaperDoll` loads at Game startup, publishing 12.1.0's `GetInventorySlotInfo = C_PaperDollInfo.GetInventorySlotInfo` alias when `loadDeprecationFallbacks` is set. `[Bootstrap]` marks an inline TOC entry only: it neither selects every LoD addon nor reorders files. VERIFIED (R64, Retail 12.1.5.70688): phase one selects `LoadFirst` or `UseSecureEnvironment`; phase two selects the remaining non-insecure packaged UI addons and starts only after phase one returns. VERIFIED (R64, Retail and Forever 1.60.1.70707): phase selection uses addon flags, not names or a fixed foundational list. VERIFIED (R64, Retail and Forever): `LoadManagers` names are tried before the declaring startup addon, and optional dependencies precede required dependencies; optional failures do not stop the parent. VERIFIED (PTR 12.1.7.70668): native startup performs three passes and checks phase flags separately from the active Glue/Game load mask. UNKNOWN: the mapping of PTR phase and demand fields to cached TOC directives, live-list membership, and sort direction. INFERRED (cached TOCs): the simulator models `Blizzard_CharacterCreate` as a PTR Login phase-two Glue root and loads its required LoadOnDemand dependency chain before its files, without asserting order relative to `Blizzard_PTRFeedbackGlue`. SIMULATOR: no synthetic `LoadFirst` promotion remains. VERIFIED (R64c, Retail 12.1.5.70688; Forever 1.60.1.70707): `LoadWith` declarations use the same parse/resolve/submit chain; resolution does not filter by enabled state, phase, origin, or `INSECURE`. VERIFIED (R64b, Retail): the target fires `ADDON_LOADED` before submitting followers, preserves the resolved vector order, continues after a failed follower, and keeps its result based on its own load. VERIFIED (R64c, Retail): the generic refusal order and reason codes are recorded in the [phase contract](../../specs/addon-load-phases.md); the simulator models only the available missing, screen, enabled, and dependency checks. VERIFIED (PTR 12.1.7.70668): the generic loader visits the target's child list after its files, and the resolver has no enable, phase, origin, or `INSECURE` check. INFERRED: the simulator applies this resolver model to registered `LoadWith` declarations with duplicate suppression. UNKNOWN: declaration parsing may not feed the native resolver. PTR tests seed the child list directly and do not assert parser linkage or duplicate suppression; other unverified profiles retain their prior follower path. Native behavior on other classic profiles also remains UNKNOWN.

SIMULATOR POLICY: packaged Blizzard declarations register in private state before startup without changing public `C_AddOns` enumeration; user declarations register at the existing third-party step. Registration changes invalidate the index. Retail and Forever preserve declaration registration order and submit disabled followers to the generic request path, where refusal returns `DISABLED`; later followers still run. PTR uses the inferred child-list path; Mists, Era, Anniversary, and Wrath keep the previous dispatch path. INFERRED: a registered phase-three user addon may load early inside another target's follower loop; tests do not assert this. UNKNOWN: whether a LoadOnDemand target gets another startup request, and the caller and observable of the internal mode-one request. See the [phase contract](../../specs/addon-load-phases.md). Older docs referred to a 27-addon hardcoded retail list; current runtime loading is discovery-based.

### Panel-fixture closure boundary

`tests/common/panel_fixtures.rs::load_panel_addons` uses the same Game-screen discovery and ordered-load path as the Blizzard closure harness, with all `PANEL_ADDONS` entries retained as roots. Before any TOC loads, it asserts that discovery included every root; it does not add custom-directory behavior or remove roots. Commit `298e5d9f3` extracted the harness's ordered loop so the fixture can load the full declared dependency closure. The direct regression leaves its initial Lua errors intact while checking the Narration publisher used by SharedXML slider initialization. At docs-only `5b6105b44`, scoped verification passed format, check, integration compilation, 25 `targeting_verbs::` cases, two fixture consumers, and one Spellbook consumer: 28 distinct top-level tests. The exact regression also independently passed; prefork children are excluded from the count. This proves the modeled dependency closure and no `SetNarrationValueFormatter` error in that regression—not clean fixture startup, all-UI behavior, or native-client semantics.

`64039bc63` adds retail-only `Blizzard_AuraContainer` as an implicit fixture publisher while retaining every existing root. It is not a runtime/startup or secure-replay change; the new regression requires private utility publication only in `__secureenv`. The earlier 28-test proof remains evidence for its prior closure scope. The bounded aura proof passes 31 distinct top-level tests (26 targeting, two panel, one Spellbook, two exact security controls); one panel case remains ignored and prefork children are not additional tests. All five full execution logs have zero Lua-error and panic lines; format, reused valid source-unchanged check, grouped integration compilation, and changed-file readability pass. This excludes whole cross-version, native-client, replay-equivalence, GPU, and all-errors-fixed claims. See [the pipeline’s panel-fixture closure](../../addon-loading-pipeline.md#panel-fixture-dependency-closure) for the exact RED and source boundary.

SIMULATOR: third-party addons load after the Blizzard startup pass. Under `retail-12-1-0`, eligible enabled third-party LoadOnDemand addons execute only `[Bootstrap]` entries at their ordinary startup position. Classic selection is unchanged. Non-LoadOnDemand third-party addons execute `[Bootstrap]` inline with normal files. This simulator batch order does not establish that user AddOns are native phase three.

The non-retail profiles discover different addon sets:

- **Wrath** ships its UI as a flat `Interface/FrameXML/` tree alongside `Interface/AddOns/`, with no `Blizzard_FrameXML` addon. The loader detects this via `client_profile::blizzard_ui_framexml_toc()` (Some → wrath layout, None → addon layout) and synthesizes a virtual `FrameXML` addon that loads before the regular `Blizzard_*` discovery pass. Wrath ships 24 `Blizzard_*` addons + the synthetic FrameXML.
- **Mists** ships ~112 `Blizzard_*` addons (most retail addons exist with `_Mists.toc` variants).
- **Era / Anniversary** ship the vanilla multi-flavor addon set (Era uses ~35 `Blizzard_*_Vanilla.toc` variants; Anniversary uses the same vanilla TOCs against a 2.5.5 build).

Counts above are the discovered set after filtering by `is_allowed_game_type` and `default_enabled`; the on-disk addon directory may carry many more `_Cata.toc` / `_TBC.toc` / etc. variants the active profile skips.

## Third-Party Addon Enable State

Third-party addon state starts from the real character `WTF/Account/{account}/{realm}/{character}/AddOns.txt` when WTF import is enabled. When the `ServerSnapshot` addon has written `ServerSnapshotDB`, the captured `characters[...].addons.entries[*].enabled` values overlay the file state before third-party addon loading. This is the preferred live-client source because the AddOn List UI can expose per-character/dependency state that is not reliably represented by `AddOns.txt` rows alone.

The simulator-local `~/.local/share/wow-sim/AddOns.txt` remains a compatibility overlay after the real WTF file. Avoid treating it as the primary source for real-client state; it is a simulator UI save artifact, not a live-client snapshot.

The effective state pass is dependency-aware. Required dependencies can be enabled for explicitly enabled addons, but addons whose required dependency is explicitly disabled are disabled even when the dependent addon's own TOC default is enabled. This prevents data-shard addons such as RaiderIO DB modules from loading without their required base addon.

Third-party addon metadata is registered in `C_AddOns` for the full discovered, dependency-sorted addon list before any eager third-party Lua executes. The loader then runs only enabled, non-`LoadOnDemand` addons in order. This matches addons that inspect TOC metadata during file load: for example, `!BugGrabber` scans `C_AddOns.GetNumAddOns()` and `GetAddOnMetadata(i, "X-BugGrabber-Display")` before `BugSack` Lua runs, so `BugSack` must already be visible as an enabled addon with its display metadata even though its files load later.

## XML Element Handlers

| Category | Elements |
|----------|----------|
| File refs | Script, Include (case-insensitive variants) |
| Frames | Frame, Button, CheckButton, EditBox, ScrollFrame, Slider, StatusBar, GameTooltip, Model, ModelScene, MessageFrame, Minimap |
| Regions | Texture, FontString |
| Containers | ScopedModifier |
| Fonts | Font, FontFamily |

Frame creation generates and executes a Lua string: `CreateFrame(...)` + configuration calls + `SetScript(...)`. Template application runs automatically when `inherits` is specified.

## SavedVariables (`src/saved_variables.rs`)

WTF account and character imports are read-only. Ordinary launches load them
before simulator Lua storage. An explicit `--session-wtf-path` instead restores
the session's saved account and character scopes first, importing only missing
scopes. Invalid selected input remains an error rather than selecting another
source as recovery. `SavedVariablesManager` tracks registered variables per addon,
loads before Lua execution, and restores saved scopes during ReloadUI. GUI close,
Ctrl-Q and Lua Quit use the fallible
[session finalizer](../../specs/session-finalization.md) after shutdown callbacks.
Failed declared inputs and uninitialized owners are protected; dropping the GUI
does not save. See the [SavedVariables contract](../../specs/saved-variables.md)
and [runtime inputs](../../runtime-inputs.md).

## Startup Sequence

1. Create `WowLuaEnv`, set paths, configure SavedVariables, import account `bindings-cache.wtf`, and import `ServerSnapshotDB` action bars/keybindings when present
2. Load Blizzard non-LoD roots, explicit LoD startup roots, and their dependencies in order; every selected addon loads its full TOC, with no bootstrap-only pass
3. Load enabled third-party startup addons alphabetically/dependency-sorted, overlaying `ServerSnapshotDB` addon states when present; third-party LoD addons remain unloaded unless explicitly requested
4. Apply post-load workarounds, including idempotent reconciliation of replacement `_G.SettingsPanel`/`Settings` surfaces before later category registration/opening (plus UpdateMicroButtons and WorldMapFrame scroll initialization)
5. Fire startup events; order and GUI-versus-headless timing are owned by [Startup Event Sequence](../../event-system.md#startup-event-sequence). The GUI starts first and advances startup from app updates after canvas observation; headless commands (dump frame tree, screenshot) fire the sequence before running.

## Error Handling

`LoadError` wraps Io, Toc, Xml, Lua variants. Recoverable loader/XML/Lua failures accumulate in `LoadResult.warnings`; typed nil-symbol observations and missing `C_*` requirements use separate fields. Path resolution tries four strategies (case-sensitive/insensitive × relative-to-xml/addon-root) before failing.

### Missing C members (F0, 2026-10-20)

The [nil-member contract](../../specs/c-namespace-nil-members.md) removes arbitrary member fabrication from the shared bootstrap, housing initializer and three named namespace handlers. Classic profiles record missing-member diagnostics without memoizing a value. VERIFIED (W4, Retail 70688 and Forever 70707): `C_Timer`, `C_AddOns` and `C_UnitAuras` are plain native tables. INFERRED: Retail, PTR and Forever use ordinary lookup for `C_*` members without a diagnostic metatable. Housing merges explicit defaults without replacing namespace metatables. Explicit defaults, state and actions remain; follow-up M1–M5/T6 own exposed runtime gaps, not F0.

### Nil-Symbol Diagnostic Reconciliation

Implementation: [nil-symbol reports](../../../src/loader/addon/nil_symbol_reports.rs), [publication callbacks](../../../src/lua_api/globals/compat_overrides.rs), and [named-frame publication](../../../src/lua_api/globals/create_frame/helpers_shared.rs).

Nil-symbol diagnostics remain strict and typed. Direct syntactic regular-global misses become `NilSymbolObservation` values in `LoadResult.nil_symbol_observations`; missing `C_*` namespaces (and, on classic profiles, members) become `MissingRequirement` values in `LoadResult.missing_requirements`. Each value retains addon, source, line, and public/secure environment attribution and is deduplicated by environment and symbol kind. Loader tracing exposes both channels; `wow-sim`'s `WOW_SIM_DEBUG_NIL_GLOBALS` reporter retains the addon allowlist for these two channels, while printing actual failures for every addon. See [reporting semantics and pending runtime proof](../../addon-loading-pipeline.md) for the flag-off contract and bounded regression selectors. Normal startup health gates only actual failures in `LoadResult.warnings`; unsupported or unmodeled API requirements remain visible without placeholder implementations.

Explicit `_G.name` and `_G[name]` reads of missing regular globals are ordinary optional probes: they do not create a nil-symbol record or enter the `__wow_logged_nil_symbols` dedup cache. Explicit `_G` access does not relax `C_*` diagnostics. A non-`C_*` global read as nil is reconciled only when that same addon explicitly publishes the name later into the same environment through ordinary Lua assignment or a named XML frame, and the final value is non-nil. Public and secure publications use separate ledgers and final-table checks: secure Lua assignments and Rust secure frame exports record the stable addon index in the secure ledger, so a secure publication cannot resolve a public lookup or vice versa. A nested `C_AddOns.LoadAddOn` publication belongs to the nested addon and does not resolve the outer addon's observation. Globals later cleared remain observations. Both publication ledgers are cleaned up with the `LoadingAddonGuard` transaction lifecycle.

rilua tracks lookup origin in VM execution state. `debug.isglobalindex()` is a read-only query that returns true only while `_G.__index` handles a syntactic global load and false for explicit table reads or calls outside that lookup; the state restores correctly across nested lookups, errors, and coroutine swaps.

Generated lifecycle helpers avoid synthetic observations: precompiled OnLoad/OnShow dispatch snapshots and restores raw `_G.self`, while post-cleanup runtime-surface restoration reads raw `_G.C_StoreSecure` before merging the namespace. This keeps helper state restoration and simulator-owned namespace repair out of client nil-symbol attribution.

Nested runtime-addon loads finalize failures, nil observations, and missing requirements under the nested addon, then forward all three channels exactly once to the immediate parent `LoadResult`; forwarding is transitive for nested-nested loads and does not reprocess raw nil-access records. A top-level runtime `C_AddOns.LoadAddOn` has no parent result, so its typed diagnostics enter the SimState-owned runtime ledger instead. Startup and test collectors drain that ledger exactly once alongside handler errors. The publication recorder used by the global assignment hook is captured in a bootstrap-local upvalue and removed from `_G` before addon code runs, so addon Lua cannot forge publication-ledger entries; ordinary Lua assignments and named XML frame publications remain tracked.

## Sources

- [Wrath file diagnostic contract](../../specs/xml-load-diagnostics.md) and [file_diagnostics.rs](../../../src/loader/file_diagnostics.rs) — native channel/text policy, inferred virtual paths and bounded proof

- [addon-loading-pipeline.md](../../addon-loading-pipeline.md) — TOC parsing, load flow, XML handlers, SavedVariables, load order
- [addon-load-phases.md](../../specs/addon-load-phases.md) — verified phase, dependency, and LoadManagers contracts; inferred and unknown edges
- [addon_loading.rs](../../../src/bin/wow_sim/addon_loading.rs) — Blizzard eager load, third-party addon discovery, metadata pre-registration, enable-state application, and load loop
- [startup_addons.rs](../../../src/loader/startup_addons.rs) and [addon_order.rs](../../../src/loader/addon_order.rs) — screen-filtered startup dependencies, validation, and ordering
- [toc/mod.rs](../../../src/toc/mod.rs) and [sim-toc](../../../crates/sim-toc/src/lib.rs) — TOC metadata, whole-line dependency conditions, normal file list, `[Bootstrap]` parsing, path resolution
- [TOC cache](../../../src/toc/cache.rs), [XML file loader](../../../src/loader/xml_file.rs), and [UI retirement](../../../src/lua_api/state/ui_reload.rs) — shared locale input and cache lifetime
- [runtime dependency tests](../../../tests/addon_runtime_dependencies.rs) and [C_AddOns tests](../../../src/c_api/c_addons_runtime_tests.rs) — runtime, startup, and query behavior
- [Addon-load-phases contract](../../specs/addon-load-phases.md) — checked-in R64 summary of verified, inferred, and unknown startup-order claims; native evidence remains in the external handoff record
- [loader/addon.rs](../../../src/loader/addon.rs) — dependency secure replay, the shared-library replay allowlist, normal file execution, load transactions, and warning finalization
- [c_addons.rs](../../../src/c_api/c_addons.rs), [c_addons_runtime.rs](../../../src/c_api/c_addons_runtime.rs), and [loader errors](../../../src/loader/error.rs) — screen-agnostic loadability queries, screen-checked runtime loads, native R13 failure reasons, and typed diagnostic retention
- [runtime.rs](../../../src/lua_api/state_types/runtime.rs) — typed diagnostic records and public/secure attribution fields
- [runtime surface bootstrap](../../../src/lua_api/env_init/runtime_surface_bootstrap.lua) — `_G.__index` diagnostic gate, nil-returning `C_*` diagnostic lookup, and raw namespace restoration
- [secure environment](../../../src/lua_api/globals/security/secure_env.rs) — separate secure environment and secure publication recording
- [precompiled lifecycle helpers](../../../src/loader/precompiled.rs) — raw `_G.self` receiver snapshot/restore
- [environment cleanup restore](../../../src/lua_api/workarounds/temporary/environment_cleanup_restore.rs) — post-cleanup namespace restoration regression proof
- [settings surface defaults](../../../src/lua_api/workarounds/temporary/settings_surface_defaults.rs) — post-load replacement SettingsPanel/Settings reconciliation
- [panel fixture](../../../tests/common/panel_fixtures.rs) and [Blizzard addon harness](../../../tests/common/blizzard_addon_harness.rs) — Game-screen panel-root closure discovery, pre-load root assertion, and shared ordered loading
- [panel publisher regressions](../../../tests/targeting_verbs.rs) — direct fixture evidence without clearing its initial Lua errors
- [startup warning tests](../../../tests/startup_warnings.rs) and [nil-symbol tests](../../../tests/addon_nil_symbol_report.rs) — zero-failure startup health, typed runtime diagnostic draining, attribution/deduplication, and direct-global versus explicit-`_G` behavior
- rilua commits `1a7c9de` and `3630419` — VM-scoped lookup-origin tracking and the read-only `debug.isglobalindex()` query
- [blizzard-ui-files](../../../data/blizzard-ui-files) — committed per-profile Blizzard UI cache manifests, including bootstrap files needed by each active profile cache
- [blizzard_ui_sync.rs](../../../src/blizzard_ui_sync.rs) and [profile_cache.rs](../../../src/blizzard_ui_sync/profile_cache.rs) — active-profile cache sync and profile-specific cache usability checks
- [secure replay tests](../../../tests/blizzard_combat_log_processor_loads.rs) and [CatalogShop replay tests](../../../tests/blizzard_catalog_shop_shared_util_loads.rs) — proof that selected Blizzard library globals are available in `__secureenv`
- [AccountStore popup regression](../../../tests/blizzard_ui/blizzard_accountstore/behavior_transaction_error.rs) — repeated StaticPopup loading must preserve the existing registry and popup definition

## See Also

- [[reload-ui]] — addon runtime retirement and reconstruction
- [[retail-secure-dependency-xml-replay]] — duplicate XML frame regression and proof
- [[client-profiles]] — cargo-feature selection, vendor pinning, profile-aware loader paths and gametypes
- [[xml-template-system]] — XML parsing and template registry populated during loading
- [[event-system]] — startup events fired after all addons load
- [[lua-api]] — WowLuaEnv that executes all Lua files
