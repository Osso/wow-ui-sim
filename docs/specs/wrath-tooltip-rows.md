# Wrath tooltip rows

## What it must do

- [ ] After `SetText`, `AddLine` or a content setter (`SetInventoryItem`, `SetBagItem`, `SetHyperlink`, `SetUnit`...), `GameTooltipTextLeftN:GetText()` gives the text of row N. Add-ons read tooltips in this way.
- [ ] A row that has no data after a new content call or after `SetOwner` gives nil and is hidden.
- [ ] The drawn tooltip does not change: the text is not drawn twice.

VERIFIED before the fix (d2 program): the item name was drawn, and `GameTooltipTextLeft1:GetText()` was nil.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/tooltip/wrath.rs`: `sync_rows`, `clear_rows_after`
- `content.rs`, `line_data.rs` (`sync_tooltip_title`), `owner.rs`: callers

## Tests asserting this spec

- `tests/wrath_tooltip_rows.rs`
