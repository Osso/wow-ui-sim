# Named tooltip rows

Lua reads the text of a tooltip from its named FontStrings: `<tooltip>TextLeftN` and `<tooltip>TextRightN`. Every way to fill a tooltip writes them.

## Requirements

- [ ] `SetText`, `AddLine`, `AddDoubleLine` and each content setter (`SetInventoryItem`, `SetHyperlink`, `SetUnit`, trainer and craft setters) write each row to its FontStrings on Wrath, Mists, Era and Anniversary. This includes `ItemRefTooltip`.
- [ ] On every client a row side is shown only while it has text. On these four clients new content, `ClearLines` and `SetOwner` empty and hide the rows that have no data. **INFERRED** from the vendor templates, which declare each row `hidden="true"` (`FrameXML/GameTooltipTemplate.xml` on Wrath, `Blizzard_SharedXML/Classic/GameTooltipTemplate.xml` on the other three).
- [ ] On Forever, `SetText` writes the title to `TextLeft1`. Its other content already comes from `AddLine`. A row is shown only while it has text, and `ClearLines` hides the active rows. Inactive rows keep their text ([ClearLines on Forever](tooltip-owner-lifecycle.md)).
- [ ] A row has one source of text and color: its FontString. `SetText` and `SetTextColor` on `TextLeftN` or `TextRightN` change the drawn tooltip on every client. `AppendText` and `CopyTooltip` read the same source, and the size reads it at the next layout, for example at `Show` ([layout timing](tooltip-layout-timing.md)). On the five clients other than Retail and PTR the window also measures it in each frame.
- [ ] `SetTextColor` changes only the letters without a color escape. The alpha of the row color applies to all its letters. **INFERRED** from the FontString rule ([colour markup](colour-markup.md)).
- [ ] `AddLine` and `AddDoubleLine` write the row color but do not make it the FontString's own. A later `SetFontObject` with another object that has a color replaces it, except when `SetTextColor` was called on that FontString before. The next `AddLine` that fills the row writes its color again. **VERIFIED** on Retail, PTR, Forever and Mists (clean room answer 336), **INFERRED** on the other clients.
- [ ] The tooltip data holds the content that a setter gives to a row. It is written to the FontString one time and is read again only while a row has no FontString. `GetLeftLine` and `GetRightLine` do not write the row.
- [ ] A row without right text empties the right FontString that an earlier row left. The empty FontString is not secret.
- [ ] The FontStrings of a row are created together, left and right, also for a row without right text. Before the last pair is used, the next pair is created, one pair at a time. A new pair is hidden. `ClearLines` keeps the pairs and uses them again. The rows of a tooltip without a name are named `GameTooltipTextLeftN` and `GameTooltipTextRightN`; the globals of `GameTooltip` stay. **VERIFIED** on Retail and Forever (clean room answer 700), **INFERRED** on the other clients. Which global wins in the client when the names collide is **UNKNOWN**.
- [ ] A row side that Lua hides draws no letters on every client. On each client but Wrath the layout reads the shown flag of the FontString, not its visibility through the parents (clean room answer 336: **VERIFIED** on Retail, PTR, Forever and Mists, **INFERRED** on Era and Anniversary, **UNKNOWN** on Wrath, which keeps the hidden rows in its size):
  - Only a row with a shown left FontString adds height and line spacing.
  - In a row without wrap a hidden side adds no width, and a hidden left side adds no row offset. The space between the columns counts only while both sides are shown.
  - In a wrapped row the left text adds its width also when it is hidden. A row with right text never wraps.
- [ ] `AppendText` writes only the text of the row. The color and the alpha of its FontString stay. **VERIFIED** on Retail (clean room answer 238), **INFERRED** on the other clients.
- [ ] `CopyTooltip` takes what the source shows now. The target keeps its own FontStrings.
- [ ] The frame stack tooltip writes its rows as the other content does.
- [ ] A changed row draws its tooltip again; a tooltip without a change keeps its cached quads.

## Evidence

- **VERIFIED** (simulator builds of 2026-12-23, before this change): on Mists, Era and Anniversary `GameTooltipTextLeft1:GetText()` was nil after `SetText`, `SetInventoryItem`, `SetHyperlink` and `SetUnit`, `TextLeft2` kept the text of an earlier `AddLine`, and the `ItemRefTooltip` rows were nil. On Forever only the `SetText` title was nil.
- Vendor readers: `TooltipUtil.lua:70`, `Blizzard_PTRFeedback_Tooltips.lua:159`, `UnitFrame.lua:460`, `QuestMapFrame.lua` (width of `TextLeft1`).

## Limits

- Clean room answer 391: in the client, `AddLine` gives no row to a tooltip that has no row FontStrings at all. Here it creates the first pair.
- Whether `Hide` on a row starts a layout is **UNKNOWN**; here its effect comes at the next layout.
- On Forever, `SetText` without `ClearLines` leaves the text of the later rows in their FontStrings.
- The tooltip painter draws the rows at their FontString anchors ([layout timing](tooltip-layout-timing.md)). Wrath does not anchor them; the painter places its rows.

## Code and tests

- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/rows.rs`; `tests/tooltip_named_rows.rs`; `tests/tooltip_row_source.rs`; `tests/tooltip_added_row_font.rs`.
- `TooltipData::row` in `crates/sim-base/src/lua_api/tooltip.rs`; pixel tests in `crates/sim-gui/src/iced_app/issue89_render_tests.rs`.
