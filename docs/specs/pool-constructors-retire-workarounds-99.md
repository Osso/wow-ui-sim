# Pool constructors — retire workarounds 99

The simulator must not install fallback definitions of the pool constructors
or of `PartyMemberFramePool`. These names have no native definition: the
clean-room whole-image scans (Retail 70688, Forever 70707, PTR 12.1.7, Mists
5.5.4) found none of `CreateFramePool`, `CreateSecureFramePool`,
`CreateTexturePool`, `CreateFontStringPool`, `CreateFramePoolCollection`,
`CreateFrameFactory`, `CreateTemplateInfoCache`, `ObjectPoolMixin`, or
`PartyMemberFramePool` in any native binary, and no native pool primitive
exists — shipped Lua carries every pool semantic. The only definitions are
`Blizzard_SharedXMLBase/Pools.lua` and `FrameFactory.lua` in each
non-Wrath profile cache (identical files). Wrath native presence stays
UNKNOWN (no Wrath image available to the clean room), but the Wrath cache
ships no provider and no consumer, so the unconsumed Wrath-only fallbacks
were deleted too. formerly `src/lua_api/workarounds/temporary/pool_constructor_defaults.rs`
is deleted; see `docs/wiki/systems/ui-widget-manager-state.md` for the pool
provider model. Evidence is in the retire-workarounds-99 handoff (not tracked).

## What it must do

- [x] No pool-constructor fallback is installed at bootstrap on any profile:
  in a bare environment (before `Blizzard_SharedXMLBase` loads) `CreateFramePool`,
  `CreateTexturePool`, `CreateFontStringPool`, `CreateFramePoolCollection`,
  `CreateFrameFactory`, and `PartyMemberFramePool` are all absent
  (`utility_pools::bare_env_has_no_fallback_pool_constructors`; RED on PTR at
  base — `found: CreateFramePool,PartyMemberFramePool` — preservation on Retail,
  where the module was already compiled out).
- [x] After `Blizzard_SharedXMLBase` loads through its normal TOC path, the
  shipped constructors provide the pool lifecycle: reset on new acquire and on
  release, reuse of released objects, collection create/acquire/release by
  template, texture and font-string pools, and the frame factory
  (`utility_pools::cached_pool_constructors_preserve_original_behavior`,
  `utility_pools::retail_frame_factory_resets_new_objects_and_rejects_duplicate_release`,
  `pool_api` suite).
- [x] No global `PartyMemberFramePool` exists: party frames obtain their pool
  from shipped `PartyFrameMixin:OnLoad`, which creates
  `CreateFramePool("BUTTON", PartyFrame, "PartyMemberFrameTemplate", reset)`.
  Simulator startup only reads `PartyFrame.PartyMemberFramePool` after that
  shipped `OnLoad` path has run, and no-ops when it is absent.
- [x] Stock Retail/Forever startup (`wow-sim --no-addons --no-saved-vars lua-errors`)
  reports no errors with the fallbacks removed (the stock binary loads the
  shipped `Pools.lua`/`FrameFactory.lua` through the normal addon path).

## How it works

- [Pool provider ownership](../wiki/systems/ui-widget-manager-state.md)

## Implementation inventory

- `src/lua_api/workarounds/temporary/pool_constructor_defaults.rs` — deleted:
  held `CreateFramePool` + pool methods + `PartyMemberFramePool` seed (all
  non-Retail/Forever profiles) and the Wrath-only `CreateTexturePool`,
  `CreateFontStringPool`, `CreateFramePoolCollection`, `CreateFrameFactory`.
- `src/lua_api/workarounds/temporary/mod.rs` — module registration removed.
- `src/lua_api/workarounds/mod.rs` — `apply_bootstrap` call removed.
- `src/lua_api/workarounds/temporary/misc_global_frame_defaults.rs` —
  simulator-side GameMenu `buttonPool` seeding removed; the shipped
  `MainMenuFrameTemplates` pool owns `buttonPool` on the real GameMenuFrame.
- `tests/utility_pools.rs` — bare-env absence selector added; the two
  provider-backed lifecycle tests no longer run on Wrath (no provider there).

## Tests asserting this spec

- `tests/utility_pools.rs`
- `tests/pool_api.rs`
- `tests/misc_frame_provider_preservation.rs` (original GameMenu open/escape)
- `src/lua_api/workarounds/temporary/misc_global_frame_defaults.rs` unit tests

## Known gaps (current cycle)

- [ ] Wrath native presence of the pool constructors is UNKNOWN (clean room
  has no Wrath image). If a future Wrath consumer appears, it must be
  recorded here before any simulator surface is re-added.

## Out of scope

- Shipped `Pools.lua`/`FrameFactory.lua` semantics themselves (secure pools,
  proxies, collection keying) — owned by Blizzard Lua, not modelled here.
- `startup.rs` party-frame force-show: it reads the shipped pool after load
  and no-ops when absent; left unchanged.

## Rework 99b (stale test callers)

- [x] `tests/global_frames.rs::test_party_member_frame_pool_absent` (PTR,
  Wrath, Mists, Era, Anniversary) asserts the bare `PartyMemberFramePool`
  global is absent in a fresh env; the deleted seed is not restored.
- [x] `tests/pool_api.rs` provider-backed tests (frame/texture/object pools,
  collections, edge-pool collection cycles) are gated
  `not(feature = "client-wrath")`. Wrath fixture loads no SharedXMLBase
  provider and Wrath has no consumer. Independent bare-env line tests keep
  running on Wrath.
- [x] Checked fixtures that load pool consumers without the provider were
  corrected where the selected closure needed it: the Mists
  `tests/mists_reagent_quality_consumer.rs` fixture and the
  `Blizzard_Console` closure in `tests/startup_targeted_regressions/late.rs`
  (see Rework 99c and 99d). Wrath's cache ships no `Pools.lua` provider and no
  consumer; guarded simulator reads (`startup.rs`, `debug_helpers.rs`) no-op
  when absent. None restored an invented global. This bullet does not claim
  every other checked caller is provider-covered or warning-free; for example
  `tests/wowforever_stable_reads.rs` loads `Blizzard_StableUI` with only
  `Blizzard_HelpPlate`, and Forever had no bootstrap fallback before this
  lane.

## Rework 99c (Mists auction fixture order)

- [x] `tests/mists_reagent_quality_consumer.rs` loads `Blizzard_HelpPlate`
  with `Blizzard_SharedXMLBase` as an extra root, so the shipped
  `CreateFramePool` provider loads before the HelpPlate consumer; the test
  asserts that order and that `HelpPlate.Show` is callable. Before checking
  reagent quality, the test rejects load warnings and recorded Lua errors
  containing `HelpPlate` or `CreateFramePool`.
  Partial bare-environment fixtures that load a single addon directly (for
  example the Retail-only HelpPlate method-binding test in
  `src/loader/tests/runtime_template_misc.rs`) are not stock UI startup and
  are outside the full-UI startup guarantee above.

## Rework 99d (Console closure and fixture-order check)

- [x] `tests/startup_targeted_regressions/late.rs` loads the
  `Blizzard_Console` closure with `Blizzard_SharedXMLBase` as an extra root
  for `Blizzard_Console`, so the shipped `CreateFramePool` provider loads
  before `Blizzard_Console_AutoComplete.lua` calls it from the autocomplete
  frame's `OnLoad`. The test asserts that order, that the loaded
  `DeveloperConsoleAutoCompleteMixin.OnLoad` comes from that selected Lua
  file, that its autocomplete pool creates, releases and reuses a real entry
  frame, and that no `CreateFramePool` load warnings or Lua errors were
  recorded. The saved-variable seed assertion is unchanged. The closure test
  runs on the six non-Wrath profiles; Wrath has no `Blizzard_Console` addon.
- [x] Later checks found that the selected closures for
  `tests/blizzard_shared_map_data_providers_loads.rs`,
  `tests/native_defaults_ingame.rs` on PTR and `tests/click_targeting.rs`
  already load `Blizzard_SharedXMLBase` before the consumer, so their added
  99d overrides were removed. Full-UI/prefork cases, full screen-discovery
  sweeps, panel fixtures that preload SharedXMLBase, and Wrath (no provider
  and no consumer) remain unchanged.
