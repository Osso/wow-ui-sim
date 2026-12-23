# Compact Raid layout mode replay

The original Retail compact raid container consumes roster row indices and persisted Edit Mode settings. It cannot lay out raid members until its mode and sort callbacks are initialized.

## Root cause

VERIFIED (Retail audit 5): `UnitInRaid` returned a Boolean while `UnitFrameUtil.lua:199–202` passed that return to `GetRaidRosterInfo`. Retail `UnitDocumentation.lua:1609–1623` declares a nullable numeric index. The simulator now uses its existing roster order (local player followed by modeled peers); the native ordering policy remains INFERRED. Numeric roster indices, name, GUID and core vitals use the same modeled raid alias order.

VERIFIED (simulator diagnostic after correcting indices): when the original roster event executed, `CompactRaidFrameContainer:GetGroupMode()` was nil and the container remained 1×1 although the persisted RaidGroupDisplayType and SortPlayersBy settings were present. The host's compact frame replay mirrored base settings but did not execute the original `EditModeUnitFrameSystemMixin:UpdateSystemSettingRaidGroupDisplayType` and `UpdateSystemSettingSortPlayersBy` callbacks. Calling these callbacks with the same supplied setting values produced a 98×234 raid container. The host now replays those original handlers after the base value copy; it does not modify Blizzard scripts.

## Sources

- `Blizzard_CompactRaidFrameContainer.lua:161–186` — readiness gate.
- `Blizzard_EditMode/Shared/EditModeSystemTemplates.lua:1511–1536` — original group mode and sort callbacks.
- The host Edit Mode replay was deleted on 2026-12-23; see [the startup layout contract](../../specs/edit-mode-initial-anchors.md).
- [Original consumer tests](../../../tests/retail_visible_ui_5.rs).

## See Also

- [[frame-position-baseline-drift]] — compact frame geometry evidence.
