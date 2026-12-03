# Forever bank cleanup

VERIFIED: Camelot 70707 `ContainerDocumentation.lua:558–565` declares `SortBank(bankType)`; `Mainline/BankFrameTemplates.lua:1813–1818` uses it from the cleanup confirmation.

INFERRED: For the accessible selected fixed-tab bank type, apply the existing stable per-bag item ID sort to purchased tabs. Preserve instances, stack counts, and item metadata, and notify changed bags with `BAG_UPDATE`, followed by `BAG_UPDATE_DELAYED`. Exact native ordering, cross-tab moves and merging are unknown.
