# Forever bank cleanup

VERIFIED: Camelot 70707 `ContainerDocumentation.lua:558–565` declares `SortBank(bankType)`; `Mainline/BankFrameTemplates.lua:1813–1818` uses it from the cleanup confirmation.

VERIFIED (R88h159): Retail 70783 `ContainerDocumentation.lua:558–565` also declares `SortBank(bankType)`; `Blizzard_UIPanels_Game/Mainline/BankFrame.lua:1637–1643,1687–1697` calls it from the original button and confirmation. The measured native `SortBankBags` helper initiates a request, not a demonstrated inventory mutation (Retail 70688 and Forever 70707).

INFERRED (Retail and Forever): For the accessible selected fixed-tab bank type, queue a sort request, then apply the existing stable per-bag item ID sort to purchased tabs on a later tick. Preserve instances, stack counts, and item metadata without merging stacks. Notify changed bags with `BAG_UPDATE`, followed by `BAG_UPDATE_DELAYED`. Native completion timing, order, cross-tab moves, merging and notification cadence remain UNKNOWN.
