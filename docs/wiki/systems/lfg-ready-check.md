# LFG ready-check model

The Retail model holds an active flag, an ordered list of optional resolved battleground names, and the most recent local reply. This state is independent of the role check and ordinary battlefield queue.

## Original consumer

VERIFIED (Retail 70783): `Blizzard_GroupFinder_Mainline.toc:5–7,16–17` selects `Shared/LFGReadyCheck.lua` and `.xml`. XML lines 45–49 bind the original handlers; Lua lines 9–21 resolve the prompt text and show or hide it. The buttons in XML lines 23–42 submit the answer and then hide the frame. Forever `Blizzard_GroupFinder.toc:22–23,31–32` excludes Camelot from both ready-check XML branches.

VERIFIED (R88h155, Retail native 70688): the two booleans are independent and the name read resolves the first battleground entry. INFERRED: `A_Admin.SetLFGReadyCheck(active, battlegroundNamesJSON)` supplies those values (`[]` for no battlegrounds, `null` for an unresolved row). This input clears the previous response; the caller publishes the documented show or hide event separately. Completion records the submitted truth value without simulating server acknowledgment or clearing the observation.

## Sources

- [LFG ready checks](../../specs/lfg-ready-check.md)
- [Party host APIs](../../admin-api/party.md)

## See Also

- [[retail-visible-ui-audit6]] — role check troubleshooting, separate from the ready check.
