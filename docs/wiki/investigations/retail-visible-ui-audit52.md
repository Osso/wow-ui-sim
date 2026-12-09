# Retail audit 52: owned item tooltips and action buttons

VERIFIED: Original Retail hover and drag routes reproduced four producer defects using two concrete inputs each. INFERRED: the corrected producer routes reuse simulator state; the exact native behavior is not verified.

## Selected consumers

| Control | Retail selected source | Producer boundary |
|---|---|---|
| Character and comparison | `Blizzard_UIPanels_Game_Mainline.toc:5–6,20–21,37–38`; `Mainline/PaperDollFrame.lua:1761–1769`; `Mainline/ContainerFrame.lua:1555–1556`; `Blizzard_SharedXMLGame.toc:8–11`; `Tooltip/TooltipComparisonManager.lua:208–254` | `GetInventoryItem`, `GetItemComparisonInfo`, `GetItemByGUID`. Use the equipped owned identity and the existing upgraded level model. |
| Send Mail | `Blizzard_MailFrame.toc:5–9`; `MailFrame.xml:219–232`; `MailFrame.lua:1165–1179` | `GetSendMailItem` reads the identity on the draft-held item. |
| Bag action | `Blizzard_UIPanels_Game_Mainline.toc:37–38`; `Mainline/ContainerFrame.lua:1633–1638`; `Blizzard_ActionBar.toc:38–42`; `Shared/ActionButton.lua:1382–1386,1516–1519` | `PlaceAction` uses the existing collection item action and source bag restoration; `GetAction` uses the item tooltip. |
| Item macro | `Blizzard_ActionBar.toc:38–42`; `Shared/ActionButton.lua:1070–1086,1524–1527,1656–1659` | `GetAction` resolves explicit spell name then item name and keeps macro metadata. |

VERIFIED: `TooltipInfoDocumentation.lua:27,389,423,944` declares the corresponding action, inventory, item GUID and mail readers. The comparison manager prefers the GUID field when present. Its precise native GUID/link encoding is UNKNOWN; the owned comparison token is simulator-specific and resolves the existing identity, not a second inventory record. Native mail eligibility, cursor swap/event ordering, macro ambiguity and NPC tooltip presentation remain UNKNOWN.

## Sources

- [Audit contract](../../specs/retail-visible-ui-52.md)
- [Original consumer selection](consumer-selection-and-red-proof.md)
- `tests/ui_fix_71.rs`

## See Also

- [[consumer-selection-and-red-proof]]
