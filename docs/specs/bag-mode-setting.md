# Combined bag mode

VERIFIED: Retail, PTR and Forever `ContainerDocumentation.lua:754` declares `USE_COMBINED_BAGS_CHANGED`; the original container manager consumes its boolean payload.

INFERRED: successful `combinedBags` boolean transitions publish that event after `CVAR_UPDATE`; repeated values do not publish another transition. The original settings checkbox must select the combined or separate container mode. Native event ordering is UNKNOWN.

VERIFIED: Forever's selected `Camelot/ControlsOverrides.lua` explicitly moves the control to Preset; `Blizzard_SettingsDefinitions_Shared/Preset.lua:94–96` registers the original checkbox. The same transition event drives the Forever container manager.
