# Scrapping queue observations

VERIFIED: Retail, PTR and Forever `ScrappingMachineUIDocumentation.lua:25–38,60–66,119–123` declare the pending location, availability Boolean and synchronous change event. Retail `Blizzard_ScrappingMachineUI.toc` selects the original panel and slot code. The pane uses slot indices starting at zero and refreshes its rows and Scrap button on the change event.

INFERRED: `A_Admin.SetPendingScrapItem(index, itemLocation)` identifies an owned item for one UI slot. Nil clears that slot. Reusing the same item moves its queue entry. Unavailable items are not visible, and validation removes stale entries. Close and remove-all clear the queue. A change commits state before notifying the panel. A missing slot returns no values. This observation does not execute a scrap or decide native eligibility.

UNKNOWN: Native queue ownership, original server validation, and whether every invalid index uses the same return path.
