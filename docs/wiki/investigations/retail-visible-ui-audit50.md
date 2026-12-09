# Retail audit 50 producer boundaries

Retail audit 50 found four separate failures in original UI controls. R88h243 distinguishes native evidence from the simulator's inferred outcomes.

## Content

| Original Retail route | Producer correction | Evidence boundary |
|---|---|---|
| Equipment Manager row hover | Share saved-instance availability between the row tuple and tooltip. Moving a copy to a bag retains it; a new copy of the template does not replace the saved instance. | **VERIFIED (R88h243):** the native getters share a count routine; the title includes lost items and empty slots cannot be lost. **INFERRED:** the complete state transition tuples are derived from the native branches, not from live transitions. |
| General chat ordinary set link | Resolve the decimal link field in the set reads. Notify the original Wardrobe when its class-specific set results change so it can select the new base row. | **VERIFIED (R88h243):** the original consumer passes the string to the native readers and uses the numeric base result for variant lookup. Locale strings for the reconstructed 5147 and 5125 links are from verified inputs; the links are not live captures. **INFERRED:** the class change notification uses the documented synchronous search-update event. |
| Adventure Guide Loot slot menu | Publish each resolved item's slot category; give the list count and indexed reads the same slot predicate. Missing metadata does not create an Other choice. | **VERIFIED (R88h243):** Head, Wrist, Trinket, Main Hand, Off Hand, and known non-equipment mappings. The All Slots sentinel bypasses the slot test. **UNKNOWN:** complete live menus and the native handling of unmeasured inventory types. |
| Mailbox single unpriced attachment click | Distinguish no bag space from an invalid or unavailable attachment, then report the refusal without taking the item. | **INFERRED:** the simulator selects the existing `ERR_INV_FULL` message. Native receipt events, error selection and the result of a live retry are **UNKNOWN**. |

## Sources

- [Equipment-set hover](../../specs/tooltip-equipment-set.md)
- [Ordinary Wardrobe links](../../specs/transmog-sets-filter-state.md#retail-ordinary-wardrobe-links)
- [Encounter Journal loot slots](../../specs/encounter-journal-loot-slots.md)
- [Mailbox claims](../../specs/mail-claim.md#retail-single-attachment)
- `tests/ui_fix_69.rs` — the original Retail consumer replays

## See Also

- [[retail-visible-ui-audit48]] — Retail equipment relocation
- [[retail-visible-ui-audit49]] — separate appearance and custom-set chat routes
- [[consumer-selection-and-red-proof]] — selected addon routes and behavioral proof
