# Forever Edit Mode default layout

For `client-wowforever`, `C_EditMode.GetEditModeDefaultLayout()` returns the named Modern preset (`0`). This is the initialized simulator profile default, grounded in the user-supplied build 1.60.1.69913 screenshot and the existing preset enum.

Saved layouts and active-layout selection are separate state. The gamepad interface style changes the default to the Gamepad preset (`2`): VERIFIED for `GetLayouts` (item 55), INFERRED for this function. See [the cache spec](edit-mode-cache-retire-workarounds-100.md). Other profiles retain their existing API surface.

The unchanged Camelot preset constants, Mainline preset layouts, and shared preset manager must resolve default system anchors using this value and return independent copies. No vendor behavior is patched.

PTR note (lane retire-workarounds-100, VERIFIED Q8): `GetEditModeDefaultLayout` also exists on PTR (12.1.7) ; the simulator uses the same rule there. It does not exist on Retail or Mists.
