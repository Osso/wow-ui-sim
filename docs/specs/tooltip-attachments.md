# Tooltip texture and atlas attachments

`GameTooltip:AddTexture` and `AddAtlas` attach images to the last existing text row and reserve layout space for them. This contract is **VERIFIED for Retail 12.1.5 / 70688** by WM63 S8L and WM84. The implementation shares the path with PTR, but PTR shares the argument flow, limit and default size (**VERIFIED**, clean room answer 337); its anchors and reservations are **INFERRED**. Forever uses the Retail code (**VERIFIED**, answer 337). Mists, Era and Anniversary have [their own rules](#mists-era-and-anniversary); Wrath has [its own contract](wrath-tooltip-attachment.md). Source: `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/attachments.rs`, with layout in `src/iced_app/tooltip.rs` and `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/sizing.rs`. This supersedes the U1 policy in [tooltip-path-separator](tooltip-path-separator.md).

## What it must do

### Attachment

- [x] Attach a file ID, path or atlas to the last existing row. Do not create a row; an empty tooltip accepts nothing.
- [x] Accept at most 30 attachments for the whole tooltip. ClearLines and SetText release them.
- [x] SetOwner and Hide also release attachments. Direct full-UI cases establish one visible attachment before each transition and none afterward.
- [x] Anchor each attachment independently to the selected left or right text of that row. Equal settings overlay; there is no horizontal or vertical sequence.
- [x] Apply the anchor ordinals: LeftTop moves left by the right margin; RightCenter moves right by the left margin; All spans the selected text with two points and no horizontal offset. `verticalOffset` raises the attachment.
- [x] LeftCenter, LeftBottom, RightTop and RightBottom placement: each ordinal's texture point, text point, horizontal offset and vertical displacement, checked with resolved bottom edges.
- [x] Read settings with defaults width 12, height 12, offset 0, margins left 0, right 8, top 0, bottom 0. Margins stay fractional and negative without clamping.
- [x] Anchor and region truncate toward zero; out-of-range values keep 0. Tint and desaturation clamp to 0 through 1. A zero dimension uses the resolved texture or atlas extent.

### Reservation

- [x] Sum four horizontal groups: outward left, inward from left, inward from right, outward right. Outward groups take the first candidate, then the maximum. Inward groups start at zero and share one first-eligible selection, so a negative first inward candidate is kept.
- [x] Width selection and wrapped width use the row inset plus that sum. The left text anchor adds the inset and the outward-left group. The right text anchor subtracts the inset and both outward groups.
- [x] Top and bottom overflow are the per-row maxima of the WM84 candidates, each at least zero. Row height adds both to the measured left text. A row's TOP anchor subtracts its top overflow and the preceding indexed row's bottom overflow.

### When a row moves

Clean room answer 340: **VERIFIED** on Retail and Forever, **INFERRED** on PTR.

- [ ] A layout places the left text only of rows that no earlier layout has placed. It calculates widths, heights and right texts for each row.
- [ ] `AddTexture` or `AddAtlas` that attaches an image runs no layout and moves no text. The next layout places each row again. A call at the limit of 30 images changes nothing.
- [ ] `ClearLines`, `SetPadding`, `ClearPadding`, `SetCustomLineSpacing`, `SetCustomWordWrapMinWidth`, `AddFontStrings`, a new row FontString, and an `AddLine` or `AddDoubleLine` with another left offset than the last one of that row index have the same effect. `SetMinimumWidth` and `SetShrinkToFitWrapped` do not. `ClearPadding` runs no layout.
- [ ] The space left of a text is that of its widest left image, not the sum. An image at the right side of a text adds width and does not move the text.

### Mists, Era and Anniversary

Clean room answer 337: **VERIFIED** on Mists, **INFERRED** on Era and Anniversary, whose stock template has the same textures.

- [ ] `AddTexture(file [, minx, maxx, miny, maxy])` attaches to the last row. A tooltip with no row or one row takes no image and gives no error. No call makes a row.
- [ ] The images are `<tooltip>Texture1` to `Texture10` of the template, with the size from the XML. More calls attach nothing.
- [ ] When the first coordinate is given, all four are necessary; if not, the call raises its usage error.
- [ ] The TOPRIGHT of the image is at the TOPLEFT of the left text, 5.12 units to the left. The text moves right by the image width and 5.12.
- [ ] `AddTexture` moves the row at once: its TOPLEFT is at the BOTTOMLEFT of the left text above, x = the image width and 5.12, y = -2. The tooltip gets wider only at the next layout, which does not move the row again. `ClearLines` sets that x to 0. Answer 340: **VERIFIED** on Mists, **INFERRED** on Era and Anniversary.
- [ ] That x is 0 when the last image before this one is on the row above, so image rows one below the other have one left edge. A second image on a row below an image row adds the offset again. `AddTexture` also puts the next left row of the template, if there is one, at x = -(the image width and 5.12), so it returns to the margin. Answer 391: **VERIFIED** on Mists, **INFERRED** on Era and Anniversary; Wrath: [the same rule](wrath-tooltip-attachment.md).
- [ ] `ClearLines` puts the row below an image row at y = 0, not -2. The next layout here sets -2 again; what the client shows then is **UNKNOWN**.
- [ ] A row without wrap gets wider by that amount. A wrapped text gets narrower and the tooltip width does not change. An image does not change a height.
- [ ] There is no `AddAtlas`.

### Row inset

- [x] On each client but Wrath, store each row's inset as its explicit argument plus the current tooltip-wide extra inset: `AddLine` argument 7, `AddDoubleLine` argument 11, and `SetText` contributes explicit inset zero. Construction and `ClearLines` set the extra inset to zero. No nonzero writer is established, so nonzero values remain UNKNOWN; attachments do not change the inset.

## How it works

- [Rendering pipeline](../rendering-pipeline.md): attachments are pooled child Texture regions drawn by the generic texture path.
- [Tooltip layout timing](tooltip-layout-timing.md)

## Implementation inventory

- `crates/sim-base/src/lua_api/tooltip.rs`: attachment record, width groups, overflow, row inset and the extra-inset seam.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/attachments.rs`: settings parsing, texture pool, anchors and release.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/template_textures.rs`: `AddTexture` of Mists, Era and Anniversary.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/line_data.rs`: explicit inset arguments; ClearLines reset.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/sizing.rs`: row anchors and the estimated size on content changes before the glyph measurement.
- `src/iced_app/tooltip.rs`: measured width, wrap width, overflow and row heights; assigned wrap width for drawing.
- `src/lua_api/frame/methods/text_attribute_event/text.rs`, `owner.rs`, `content.rs`: release attachments when rows are replaced.

## Tests asserting this spec

- `tests/tooltip_attachments_lane.rs`: original `TooltipDataRules` post-callbacks (horizontal groups, anchors, overflow), line offsets forwarded by `SharedTooltipTemplates`, the `ItemRefTooltip` close-button spacer, overflow, fractional margins, All, shared inward selection and the cap. Optional Retail `tooltip_attachments_r88n5_preserved_on_loaded_game_tooltip` checks empty-row no-op, last-row selection, and multiple texture/atlas attachments on the profile-selected global `GameTooltip`.
- `tests/tooltip_residual_prefork.rs`: original `GameTooltip:AddTexture` cases prove SetOwner and Hide each release a previously visible attachment.
- `tests/tooltip_texture_rows.rs`: the seven anchor ordinals with their resolved bottom edges, the setting defaults and conversions (truncation, out-of-range fallback, tint and desaturation clamps, explicit texture coordinates, zero-dimension atlas extent), and the original `TooltipDataRules.AzeriteEssenceSlot` essence-plus-border row (two attachments, outward-left maximum, bottom overflow).
- `tests/tooltip_separator_u1.rs`: original `SocialUIUtil.AddSeparatorToTooltip` All divider and its rendered quad.
- `tests/tooltip_text.rs`, `tests/tooltip_texture_secrecy.rs`: no appended rows.
- `tests/tooltip_stock_rows.rs`: stock money and progress frames, and the title of `ItemRefTooltip`.
- `tests/tooltip_template_textures.rs`: Mists, Era and Anniversary with the stock template.

## Known gaps (current cycle)

- [x] RED (7/7 failing) and GREEN (7/7 passing) on Retail; GREEN 7/7 on PTR.
- [x] `tooltip_texture_rows` 3/3 on Retail and PTR; `tooltip_` filter 572 Retail, 575 PTR, 317 Mists and 379 Forever (test-threads=1), all passing; Retail lib 2228 passing. SetOwner and Hide release now have direct full-UI coverage.

## Out of scope

- UNKNOWN natively, kept as named seams: any writer of a nonzero tooltip-wide extra inset; draw order between attachments and text (simulator default texture layer); renderer clipping (none applied); placement against a missing right text object (not drawn); the integer-error path for anchor or region values outside the signed 32-bit range; atlas and explicit texture-coordinate composition (texture `SetTexCoord` semantics); CopyTooltip attachment behavior (copies carry none).
- Money and status-bar rows, non-finite geometry and live-client verification.
