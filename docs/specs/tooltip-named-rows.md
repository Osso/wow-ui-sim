# Named tooltip rows

Lua reads the text of a tooltip from its named FontStrings: `<tooltip>TextLeftN` and `<tooltip>TextRightN`. Every way to fill a tooltip writes them.

## Requirements

- [ ] `SetText`, `AddLine`, `AddDoubleLine` and each content setter (`SetInventoryItem`, `SetHyperlink`, `SetUnit`, trainer and craft setters) write each row to its FontStrings on Wrath, Mists, Era and Anniversary. This includes `ItemRefTooltip`.
- [ ] On these four clients a row is shown only while it has text. New content, `ClearLines` and `SetOwner` empty and hide the rows that have no data. **INFERRED** from the vendor templates, which declare each row `hidden="true"` (`FrameXML/GameTooltipTemplate.xml` on Wrath, `Blizzard_SharedXML/Classic/GameTooltipTemplate.xml` on the other three).
- [ ] On Forever, `SetText` writes the title to `TextLeft1`. Its other content already comes from `AddLine`. Inactive rows keep their text ([ClearLines on Forever](tooltip-owner-lifecycle.md)).
- [ ] The drawn tooltip does not change: the renderer draws the rows from the tooltip data and skips the row FontStrings.

## Clients that need no change

Retail and PTR fill the rows through the vendor `TooltipDataHandler.lua`, which calls `AddLine`; `SetText` already writes `TextLeft1` there ([layout timing](tooltip-layout-timing.md)).

## Evidence

- **VERIFIED** (simulator builds of 2026-12-23, before this change): on Mists, Era and Anniversary `GameTooltipTextLeft1:GetText()` was nil after `SetText`, `SetInventoryItem`, `SetHyperlink` and `SetUnit`, `TextLeft2` kept the text of an earlier `AddLine`, and the `ItemRefTooltip` rows were nil. On Forever only the `SetText` title was nil.
- Vendor readers: `TooltipUtil.lua:70`, `Blizzard_PTRFeedback_Tooltips.lua:159`, `UnitFrame.lua:460`, `QuestMapFrame.lua` (width of `TextLeft1`).

## Not done

- The frame stack tooltip does not write its named rows.

## Code and tests

- `src/lua_api/frame/methods/widgets/tooltip/rows.rs`; `tests/tooltip_named_rows.rs`.
