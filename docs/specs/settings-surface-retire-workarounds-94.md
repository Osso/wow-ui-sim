# Settings surface defaults retirement (retire-workarounds-94)

## What it must do

- [x] On Retail and Forever, the temporary Settings bootstrap no longer fabricates: `Settings.GetOrCreateSettingsGroup`, the noop `SettingsPanel.AccessibilityFontPreview`/`QuestTextPreview` frames, the hardcoded audio output-driver initializer, or the seeded category constants `Settings.INTERFACE_CATEGORY_ID`/`Settings.AUDIO_CATEGORY_ID` (values 1/2) with their `_categories` entries.
- [x] On every other profile (PTR, Mists, Wrath, Era, Anniversary, WowForever excluded), publication stays exactly equal to base.
- [x] Full-load behavior is unchanged: the original `Blizzard_Settings_Shared` definitions own registration, category IDs, previews, and the audio dropdown on Retail and Forever.

## Evidence and labels

- VERIFIED (pinned caches): Retail `Blizzard_Settings_Shared/Blizzard_Settings.lua:640` and Forever `:662` define `Settings.GetOrCreateSettingsGroup`; `Blizzard_Settings_Shared/Mainline/QuestTextPreview.xml:3` and `TextSizePreview.xml:3` create the preview frames parented to `SettingsPanel` on both profiles; `Blizzard_SettingsDefinitions_Shared/Audio.lua:418` registers the real `Sound_OutputDriverIndex` dropdown with live `GetOptions`; `Blizzard_SettingsDefinitions_Frame/Interface.lua:12` and `Audio.lua:401` assign `Settings.INTERFACE_CATEGORY_ID`/`AUDIO_CATEGORY_ID` from `category:GetID()` after `RegisterVerticalLayoutCategory`.
- VERIFIED (pinned caches): native category IDs come from `CreateCounter()` in `SettingsCategoryMixin:Init` (`Blizzard_Category.lua:5-9`); `Settings.GetCategory(name)` (`Blizzard_Settings.lua:197` Retail / `:198` Forever) delegates to `SettingsPanel:GetCategory`, which matches by `category:GetID() == categoryID` (`Blizzard_CategoryList.lua:268-283`).
- VERIFIED (simulator source at base): the bootstrap runs before addon loads and again post-load; on full Retail/Forever loads the real definitions replace the stub surface, so the retired fabrications are observable only on partial loads (fresh `WowLuaEnv`, isolated addon loads). The seeded constants 1/2 and the hardcoded `Silent Output Device` initializer are fabricated values with no native source.
- VERIFIED (pinned caches, clean-room derivation): no `_categories`/`_layouts` hits exist in Retail/Forever Settings caches; native layout store is `SettingsPanel.categoryLayouts` (`Blizzard_SettingsPanel.lua:51,737-738` Retail; `:51,775` Forever). `Settings.GetOrCreateSettingsGroup` returns zero values (`Blizzard_Settings.lua:640-643` Retail / `:662-665` Forever). Callback handle is `{Unregister}` only (`CallbackRegistry.lua:144-158`); `PingSoundsInitializer` is written by `AudioOverrides.lua:26` (Retail) / `:30` (Forever Mainline) and read via `AddMirroredInitializer` (`PingSystem.lua:38`, nil-tolerated at `Blizzard_SettingsLayouts.lua:38-46`). `InterfaceOptions_AddCategory` has zero hits across 3,647 Retail and 4,138 Forever Lua/XML cache files (bounded absence). `EditModeAccountSettingsMixin = {}` at `EditModeManager.lua:1822` (Retail) / `:1918` (Forever).
- VERIFIED (clean-room, Retail 12.1.0): `Settings.INTERFACE_CATEGORY_ID` was assigned at runtime from the allocated category ID (7 in that run), not a compile-time constant. UNKNOWN: `AUDIO_CATEGORY_ID` value stability and native numeric IDs across logins.
- UNKNOWN: native `SetOnValueChangedCallback` callback argument arity beyond shipped Lua; `CreateCounter` sharing between the secure category copy and the plain mixin; pre-load `EditModeAccountSettingsMixin` state. This lane asserts none of those and keeps those items (see Kept list).

## Implementation inventory

- `src/lua_api/workarounds/temporary/settings_surface_defaults.rs`: `modelProfile` gate (Retail|WowForever, passed as `"model"`) for the group factory, previews, fabricated audio initializer, and seeded category constants/entries; `get_fallback_category` returns nil for nil input. Partial-load fallbacks (`GetCategory`, canvas registration, `OpenToCategory`, panel tree) unchanged on all profiles.
- `tests/settings_retire_workarounds_94.rs`: new selectors (fresh-env absence on Retail/Forever = RED at base; PTR preservation passes at base).

## Tests asserting this spec

- `tests/settings_retire_workarounds_94.rs::model_profiles_fabricate_no_group_factory_or_seeded_categories` and `::model_profiles_fabricate_no_seeded_category_state_or_audio_initializer` (Retail/Forever): fresh env has nil `GetOrCreateSettingsGroup`, nil seeded category-ID constants, no `_categories[1]`/`[2]` entries, nil noop previews, and no fabricated `Silent Output Device` initializer reachable through the fallback audio layout.
- `tests/settings_retire_workarounds_94.rs::ptr_publication_stays_equal_to_base` (PTR): group factory is a function, seeded constants are 1/2, previews and fabricated initializer remain (preservation; passes at base).
- Existing selectors verified green at head: `tests/test_showuipanel_lod.rs::audio_settings_register_seeded_output_device_dropdown_options` and `::settings_open_to_interface_category_opens_settings_panel`, `tests/legacy_sound_driver_catalog.rs`, `tests/voice_audio_devices.rs::original_voice_dropdowns_read_supplied_devices` (Retail+Forever), `tests/editmode_glue_owners.rs::edit_mode_raid_warning_defaults_select_original_consumers`, `tests/settings_bootstrap_boundaries.rs`, `settings_loaded_notification::settings_registrar_notifies_after_both_startup_events` (prefork, direct), the in-file unit test `installs_minimal_settings_categories_and_scopes_the_legacy_group_factory` (Retail), stock `wow-sim lua-errors` returns `[]`, and Mists/Wrath `cargo check --lib --tests` with 0 warnings. The API-surface audits (`documented_api_surface_matches_allowlist`, `forever_documented_api_surface_matches_allowlist`) cannot run under the slot srcmount bind (missing `data/secure-publication/*.csv` / `src/lua_api/workarounds/temporary` paths; same failure at base, cf. lane retire-workarounds-93 evidence) and Forever `prefork_full_ui` does not compile at head (missing `quest_scenario` module); neither is caused by this change.

## Kept in the temporary file (explicitly out of this subset)

- `Settings` stub table (`__is_wow_namespace`) and `SetOnValueChangedCallback` noop with `Disconnect` handle (native handle shape UNKNOWN).
- `PingSoundsInitializer` placeholder and the `__wow_prepare_temporary_global_assignment`/`SettingsRegistrar` hook (reader contract UNKNOWN).
- `EditModeAccountSettingsMixin = {}` creation (native assignment is `= {}` in `EditModeManager.lua` on both profiles; pre-load state UNKNOWN).
- `SettingsPanel` creation and `Container`/`SettingsList`/`ScrollBox`/`Header.Title` tree; `_categories` store and `GetCategory` fallback; `_layouts` with `GetLayout`/`GetCurrentCategory` fallback.
- `RegisterCanvasLayoutCategory`/`RegisterCanvasLayoutSubcategory`/`RegisterAddOnCategory` fallbacks and `Settings.OpenToCategory` fallback (partial-load surface; full-load native owners win by rawget guards).
- `InterfaceOptions_AddCategory` global (native existence UNKNOWN).
- `__wow_settings_surface_panel` / `__wow_ping_sounds_registrar_guard` markers.
