# Retail audit 52 owned item tooltips and action buttons

INFERRED simulator requirements from the original Retail consumers; native representation and transaction details remain UNKNOWN.

- An upgraded item in the Character frame and in a comparison from another eligible backpack item displays the current owned copy's level. See [equipment tooltip](tooltip-inventory-unit.md) and [comparison](tooltip-comparison.md).
- Send Mail attachment hover presents the attached owned copy's upgraded level. Attachment eligibility and draft cancellation are unchanged.
- Dragging an ordinary carried item to an action button binds the item's catalog ID, displays its icon and item tooltip, and preserves the owned stack. The legacy placement policy retains no item cursor after placement. Native occupied-slot swapping is UNKNOWN.
- An explicit item name in `#showtooltip` presents the item, while an explicit spell name continues to select the spell. See [macro tooltip](macro-action-showtooltip.md).

Original-consumer selectors: `tests/ui_fix_71.rs` and `tests/fixtures/ui_fix_71/`.

Implementation routes and selected consumer evidence: [Retail audit 52](../wiki/investigations/retail-visible-ui-audit52.md).
