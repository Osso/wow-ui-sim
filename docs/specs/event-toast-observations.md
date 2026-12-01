# Event toast observations

Both pins declare the three methods in `UIEventToastManagerDocumentation.lua:11,27,37`. Both Mainline FrameXML TOCs select `EventToastManager.lua` and its XML. The original main frame responds to `DISPLAY_EVENT_TOASTS` at `:154–159` and advances after dismissal at `:327–370`. `Blizzard_UIPanels_Game/Mainline/ItemRefHandlers.lua:53–57` dispatches level-up chat links to the side display (`EventToastManager.lua:414–452`).

## What it must do

- [ ] `A_Admin.SetEventToastSnapshot` supplies two independent inputs: `queue` in presentation order and `levels` keyed by level, with `EventToastInfo` rows. It replaces both observations and does not dispatch the display event.
- [ ] **INFERRED (R88h146):** `GetNextToastToDisplay` reads the current queued row without advancing, and returns zero values when empty. `RemoveCurrentToast` consumes one row and returns no values. The simulator preserves the supplied order; this is not a native FIFO claim.
- [ ] **INFERRED (R88h146):** `GetLevelUpDisplayToastsFromLevel` returns the supplied ordered list for that level, or one empty list when unsupplied. It does not read or remove queued notifications. The original level-link panel indexes this result without a nil check.

## Implementation inventory

- `src/c_api/event_toasts.rs` — host input validation, pending queue and independent level lookup.

## Tests asserting this spec

- `tests/api_gaps_47_consumers.rs` — display two notices through the original event and animation, then test two level links through original chat link routing.

## Out of scope

Native queue priority, list generation from player progress, and native miss arity where R88h146 did not resolve it.
