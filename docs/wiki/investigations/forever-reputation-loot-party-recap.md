# Forever reputation, loot, party portraits, and melee recap

Audit 47 used the original Forever 70707 Game UI, real host state mutations, and a manual simulator clock. R88h236 separately inspected the original image and stock UI; it did not run the original client.

## Content

| Route | Producer boundary and evidence limit |
|---|---|
| Watched reputation | **VERIFIED:** Camelot sends a displayed sort index, not a faction ID, and a layout pass does not update an already-visible bar. **INFERRED:** Notify `UPDATE_FACTION` after the effective watched ID changes. Native event timing is **UNKNOWN**. |
| Group Loot | **VERIFIED:** The selected Mainline UI separates timer paint, item lookup, roll cancellation, and the five-second Need-result animation. **INFERRED:** The simulator cancels the matching actionable record on expiry and rejects choices after its deadline. Native late-vote acceptance is **UNKNOWN**. |
| Party portraits | **VERIFIED:** On the selected non-raid frame, `UNIT_CONNECTION` reaches `UpdateArt`; a roster refresh reaches the online-status painter. **INFERRED:** Send a second notification on a changed Forever connection state. Native notification order is **UNKNOWN**. |
| Death Recap | **VERIFIED:** The Forever initializer declares swing ID `88163`; selected Mainline rows request the icon and tooltip via ordinary spell APIs. The separate 70707 spell tables identify `Attack` and icon `135274`. Native hover contents and returned art are **UNKNOWN**. |
| Totem carryover | **VERIFIED:** The tooltip's missing-primary-ID path adds no lines. The native duration object receives the stored rate, unlike the original swipe. Live `GetRemainingDuration()` remains **UNKNOWN**. |

**UNKNOWN:** R88h236 did not establish the lines, colors, or classification or class decisions for hostile NPC portrait hovers. No producer change uses those assumptions.

## Sources

- [Watched reputation](../../specs/modern-reputation-host-state.md), [Group Loot deadline](../../specs/group-loot-roll-deadline.md), [party connections](../../specs/party-connection.md), and [Death Recap](../../specs/death-recap-events.md) — selected sources and simulator contracts.
- [Totem tooltip](../../specs/tooltip-totem.md) and [totem expiry](../../specs/totem-expiry.md) — slot identity, swipe, and duration-object boundaries.
- [Original consumer tests](../../../tests/forever_visible_ui_15.rs) and [audit fixtures](../../../tests/fixtures/forever_fix_50) — two inputs per producer boundary.

## See Also

- [[consumer-selection-and-red-proof]] — original behavior versus observer controls.
