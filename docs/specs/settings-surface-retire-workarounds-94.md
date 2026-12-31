# Settings globals

## What it must do

- [ ] No client has `Settings`, `SettingsPanel` or `SettingsRegistrar` before the stock settings add-ons load. Wrath has no such add-on, so it never has them.
- [ ] After a full start, the stock definitions own registration, category IDs, previews, the ping sounds initializer and the audio dropdown.
- [ ] An add-on category with a canvas frame shows and hides only as the stock settings panel does it.

## Evidence and labels

- VERIFIED (pinned caches): Retail `Blizzard_Settings_Shared/Blizzard_Settings.lua:640-643` and Forever `:662-665` define `Settings.GetOrCreateSettingsGroup`; `Blizzard_SettingsDefinitions_Shared/Mainline/QuestTextPreview.xml:3` and `TextSizePreview.xml:3` create the preview frames parented to `SettingsPanel` on both profiles, consumed by `Mainline/Text.lua:52-53` and `:92-93`; `Blizzard_SettingsDefinitions_Shared/Audio.lua:408-418` (Retail) / `:500-510` (Forever) register the real `Sound_OutputDriverIndex` dropdown with live `GetOptions`; `Blizzard_SettingsDefinitions_Frame/Interface.lua:12` and `Audio.lua:401` (Retail) / `:493` (Forever) assign `Settings.INTERFACE_CATEGORY_ID`/`AUDIO_CATEGORY_ID` from `category:GetID()` after `RegisterVerticalLayoutCategory`.
- VERIFIED (pinned caches): native category IDs come from `CreateCounter()` in `SettingsCategoryMixin:Init` (`Blizzard_Category.lua:5-9`); `Settings.GetCategory(name)` (`Blizzard_Settings.lua:197` Retail / `:198` Forever) delegates to `SettingsPanel:GetCategory`, which matches by `category:GetID() == categoryID` (`Blizzard_CategoryList.lua:268-283` Retail / `:285-300` Forever).
- VERIFIED (pinned caches, clean-room derivation): no `_categories`/`_layouts` hits exist in Retail/Forever Settings caches; native layout store is `SettingsPanel.categoryLayouts` (`Blizzard_SettingsPanel.lua:51,737-738` Retail; `:51,775` Forever). `Settings.GetOrCreateSettingsGroup` returns zero values (`Blizzard_Settings.lua:640-643` Retail / `:662-665` Forever). Callback handle is `{Unregister}` only (`CallbackRegistry.lua:144-158`); `PingSoundsInitializer` is written by `AudioOverrides.lua:26` (Retail) / `:30` (Forever Mainline) and read at `PingSystem.lua:38-39` (Retail and Forever). `Blizzard_SettingsLayouts.lua:38-46` tolerates a nil initializer in `AddMirroredInitializer`, but `PingSystem.lua:38-39` dereferences the result (`initializer:SetParentInitializer`) right away, so the consumer chain is not nil-safe. `InterfaceOptions_AddCategory` has zero hits across 3,647 Retail and 4,138 Forever Lua/XML cache files (bounded absence). `EditModeAccountSettingsMixin = {}` at `EditModeManager.lua:1822` (Retail) / `:1918` (Forever).
- VERIFIED (clean-room, Retail 12.1.0): `Settings.INTERFACE_CATEGORY_ID` was assigned at runtime from the allocated category ID (7 in that run), not a compile-time constant. UNKNOWN: `AUDIO_CATEGORY_ID` value stability and native numeric IDs across logins.

## Implementation inventory

- No simulator code: `Blizzard_Settings_Shared` and the `Blizzard_SettingsDefinitions_*` add-ons make the globals.

## Tests asserting this spec

- `tests/settings_retire_workarounds_94.rs::the_settings_globals_do_not_exist_before_the_stock_addon` (Retail/PTR/Forever).
- `tests/settings_retire_workarounds_94.rs::full_startup_shipped_category_ids_and_interface_selection` (Retail/Forever): after normal full startup, categories are found independently by their shipped labels (`INTERFACE_LABEL`/`AUDIO_LABEL`) through `SettingsPanel:GetCategoryList()`, `INTERFACE_CATEGORY_ID`/`AUDIO_CATEGORY_ID` must equal those categories' IDs, and `Settings.OpenToCategory` on the independently found Interface category selects it (panel visibility alone is not asserted as success). A stub publishing Controls' ID as `INTERFACE_CATEGORY_ID` fails the label-ID equality.
- `tests/settings_retire_workarounds_94.rs::full_startup_shipped_audio_dropdown_has_live_options` (Retail/Forever): the shipped Audio layout's `Sound_OutputDriverIndex` initializer exists; its live `GetOptions()` callback is re-called after changing the catalog through `A_Admin.SetLegacySoundDrivers` and must reflect each supplied catalog. A constant `Silent Output Device` stub fails the catalog-size assertion before any relabel comparison.
- `tests/settings_retire_workarounds_94.rs::full_startup_shipped_group_factory_returns_shipped_group` (Retail/Forever): shipped `GetOrCreateSettingsGroup` returns zero values (`select('#', …) == 0`, distinguishing zero returns from one explicit nil), keeps the shipped Groups.lua orders (System 3, Accessibility 2, Gameplay 1 in game), and creates a new group through the panel category list.
- `tests/settings_retire_workarounds_94.rs::full_startup_shipped_previews_are_xml_frames` (Retail/Forever): `SettingsPanel.AccessibilityFontPreview`/`QuestTextPreview` are real shipped XML frames: `GetObjectType() == "Frame"`, parent is `SettingsPanel`, and shipped children exist (`TitleText`/`BodyText` FontStrings, quest `Background` Texture per `QuestTextPreview.xml`/`TextSizePreview.xml`), plus shipped mixin identity and live Text.lua accessors. Plain tables carrying the mixins fail the frame/parent/child assertions.
- `tests/settings_retire_workarounds_94.rs::full_startup_shipped_ping_initializer_is_non_nil` (Retail/Forever): `Settings.PingSoundsInitializer` is the shipped `Sound_EnablePingSounds` initializer and is mirrored into the shipped PingSystem layout.
- `tests/settings_retire_workarounds_94.rs::full_startup_the_settings_panel_shows_one_addon_canvas` (Retail/PTR/Forever).
