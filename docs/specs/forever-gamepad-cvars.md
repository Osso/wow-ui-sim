# Forever gamepad override CVars

Forever registers `GamepadPossessBarOverride` with default `"1"` and `GamepadStanceBarOverride` with default `"3"` in the native CVar store. Other profiles retain their existing registry.

## Evidence

VERIFIED (clean-room answer 648): build 1.60.1.70707, the build of the simulator, registers `GamepadPossessBarOverride` with 1. The wowless capture of 71427 has the same value. The user's chat screenshot of the older build 69913 (interface `16001`) shows `Possess 4 4` and `Stance 3 3` in current/default order; that possess value is not valid for 70707.

The unmodified possess initializer selects `SpecialPageTopBar` (value `1`, page `4`). An explicit write of `4` selects `Page1BottomBar` (page `1`).

Earlier source: Ketho/BlizzardInterfaceResources revision `659e8042049df854c114714f8ecd640823a1cd5c`, `Resources/CVars.lua`; README identifies Forever 1.60.1.69913. Capture: `/tmp/forever-wiki-research/`. The source marks these character-scoped, not account-scoped or secure. This change uses existing simulator persistence; it does not add multi-character storage or metadata APIs.

Reads are case-insensitive. Writes update current values without changing defaults and retain `CVAR_UPDATE`. Changed numeric values also emit the documented `GAMEPAD_POSSESS_BAR_OVERRIDE_CHANGED` or `GAMEPAD_STANCE_BAR_OVERRIDE_CHANGED` with old/new numeric arguments, as consumed by `GamepadOverrideBarMixin`. Non-numeric writes fail before mutation. Enum range/clamping behavior is not established by this capture.

Unmodified vendor initial positioning must resolve registered defaults to populated override mappings. Tests exercise initial anchor selection, changed anchor selection, defaults preserved after writes, event payloads, and profile publication. Agent-run native execution and full startup are outside this slice.
