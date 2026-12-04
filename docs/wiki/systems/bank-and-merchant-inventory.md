# Bank and merchant inventory producers

VERIFIED: Forever's `Blizzard_UIPanels_Game.toc:110,118,137–141` selects the shared Mainline merchant, container and bank templates and the Camelot bank frame. The original price builder reads three purchase queries from the same slot; the original bank warning reads per-owned-item refund eligibility before its confirmation can invoke bulk deposit.

VERIFIED: the simulator resolves a purchase summary and its cost detail through the same live record. Cost names, links and icons are supplied independently of the recorded amount. Bank sort requests select a bank type and reuse the queued sort. Bulk sale and single-stack sale reuse one wallet/buyback mutation. These are simulator behaviors, not a measured native event order.

## Sources

- [Bank inventory compatibility](../../specs/bank-inventory-compatibility.md) — bank requests, verified slot offsets, and native evidence limits.
- [Bag purchase costs and merchant actions](../../specs/bag-purchase-and-merchant-actions.md) — inventory and merchant contracts.

## See Also

- [[consumer-selection-and-red-proof]] — profile-specific TOC selection.
