# Camelot audit-9 original controls

These contracts apply to the selected Forever 1.60.1.70707 UI. The [audit investigation](../wiki/investigations/forever-visible-ui-audit9.md) records the producers and evidence limits.

## What it must do

### Inventory and layouts

- [x] Original merchant Buy and Buyback controls must debit the supplied copper price and transfer the selected quantity to the player. Buyback removes only the purchased row.
- [x] Original backpack and purchased character bank slots must move the entire stack on right-click and clear the source. INFERRED: the destination is the first vacant eligible slot in tab order.
- [x] Original Edit Mode Save must add and activate the new name without saving redundant preset rows. See [layout selection](edit-mode-layout-selection.md).
- [x] Confirming cancellation of a supplied active owned listing must remove that listing, not relabel it Sold. Locally posted items retain their existing escrow return. INFERRED: a supplied row without an escrow item has no local item or money settlement.

### HUD and spell tooltips

- [x] The original first ActionButton hover must show the title and description of each of the seven selected class starters. Fireball must use the 70707 direct and periodic fields without the unrelated Retail critical-strike text.
- [x] Applicable spell tooltip data must reserve the supplied wrap width before settling geometry. An explicit tooltip width option takes precedence. This simulator rule does not claim a native pixel width.
- [x] After each positive player aura deadline, the expired record must be absent before the original HUD receives `UNIT_AURA`. Auras with no deadline remain. The incremental payload and timing are INFERRED (R88h156).

### Social and quest controls

- [x] Original Quest Details must enable Share only for a shareable selected quest and a group, subject to the original session gate. The click submits the correct quest ID from the supplied log index. Host input `A_Admin.SetQuestShareFlags(questID, flags)` sets the record; bit 3 controls shareability. No receiver acceptance is implied.
- [x] Original Add Friend information must display the copy selected by Battle.net capability and keep Continue on-screen at the audited 1600 × 1200 viewport. On the entry screen, a Real ID request is disabled when the capability is off.
- [x] The original bare `/who` command must open the Who List and use the current area in the default query. Who Search must replace the displayed result set; non-matches show a zero count. INFERRED: the local fixture matches case-insensitive name substrings; native server matching is UNKNOWN.

## How it works

- [Audit-9 producers](../wiki/investigations/forever-visible-ui-audit9.md)

## Implementation inventory

- `merchant_purchases.rs`, `bank_access/item_moves.rs`, `c_edit_mode_cache.rs`: shared Retail and Forever models.
- `forever_starter_spells.rs`, `spell_description_resolver/`: pinned 70707 fields and shared effect calculation.
- `auras.rs`, `on_update.rs`: expiry and event publication.
- `c_quest_log/share.rs`, `c_battle_net.rs`, `xml_fontstring.rs`: quest flags, Battle.net input, and inherited FontString initialization.
- `who_routing.rs`, `friend_list.rs`, `zone_text.rs`, `auction_house/posting.rs`: request routing and owned views.

## Tests asserting this spec

- [`forever_visible_ui_9.rs`](../../tests/forever_visible_ui_9.rs) runs the original Blizzard consumers with distinct inputs and collection results.

## Known gaps (current cycle)

- [ ] Native aura acknowledgement ordering, auction settlement, server Who matching, and settled native tooltip pixels remain unknown (R88h156).

## Out of scope

Native invite delivery, mail timing, inventory placement parity, unrelated bank geometry, and third-party addons.
