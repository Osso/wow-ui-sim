# Store and housing observation boundaries

VERIFIED (Retail 70783): the original Store microbutton, House Editor tooltip and neighborhood rename dialog read four getters that previously returned fixed Lua values. The three separate consumer tests reject those values and pass with host snapshots.

## Evidence boundaries

- VERIFIED (R88h161, Retail 70688 and Forever 70707 native): the new-product list and badge share a count. INFERRED: Retail 70783 shares it too. Card-seen state does not establish that a native new-product ID has been removed.
- VERIFIED (Retail 70783 documentation): storage totals exclude the separate placed population, and the displayed limit excludes the exempt part of the storage total. VERIFIED (Forever 70707 native): capacity comes from housing state, not a fixed number. UNKNOWN: update timing for placement or destruction. The model accepts one supplied snapshot and does not guess deltas.
- VERIFIED (Forever 70707 native): neighborhood name resolution uses current world context. VERIFIED (Retail 70783 UI): the rename dialog reads the current name on opening; proposal validation does not mark the rename complete. UNKNOWN: missing-context return and event order.

## Sources

- [Store notice contract](../../specs/catalog-shop-new-product-notices.md) — selected consumer and input.
- [Storage limit contract](../../specs/housing-storage-limit.md) — count snapshot.
- [Current neighborhood name contract](../../specs/housing-current-neighborhood-name.md) — location snapshot.
- R88h161 native evidence, limited to the stated builds; no live-session proof.

## See Also

- [[consumer-selection-and-red-proof]] — selection and independent RED boundaries.
- [[housing-spatial-presence]] — current location observation.
