# Tooltip layout timing

For an owned tooltip with content, adding a line or double line and changing
custom word-wrap width, custom line spacing, shrink-to-fit, or minimum width
must not synchronously resize it. A subsequent `Show` sizes its current content.
`SetPadding` synchronously lays out the current content. Repeated `Show` also
performs layout. No drawn frame sizes a tooltip, so the text of a row that
changes through its FontString waits for the next `Show`: **VERIFIED** on Retail, PTR
and Forever (clean room answer 340), **INFERRED** on Mists, Era, Anniversary and Wrath.
On all clients but Wrath, `Show` instead performs tooltip hiding when
there is no owner, or when there are no rows and allow-empty is disabled.
This clears content and ownership without resizing. An owned, allowed-empty
`Show` can size empty content. The original `ProcessInfo` consumer follows
these rules even when its supplied `lines` table is empty. Native evidence: WM63-L4 and WM63-L23, Retail 12.1.5.70688.

**VERIFIED (Mists, Forever, clean room answer 343), INFERRED (Era, Anniversary):** the same
rule. Only the owner and the number of text rows count. A shown tooltip runs `OnHide` one time
and no `OnShow`; a hidden one runs neither. `SetAllowShowWithNoLines(true)` (Retail, PTR, Forever)
permits zero rows, not a missing owner; `ClearLines` and `SetOwner` end it (**VERIFIED** on
Forever, **INFERRED** on Retail and PTR). Wrath shows a tooltip without rows or owner.

**VERIFIED (R88h200, Retail 70688 and Forever 70707):** A successful `SetText`
adds the row and calls `Show` internally. `Show` sizes content synchronously
when the tooltip has an owner. No later tick or explicit Lua `Show` call is
needed for the original Black Market Time Left hover.

These timing rules do not establish native font metrics, markup widths, or
money and status-bar heights. The simulator's font sizes and line-height
multiplier are estimates, not native measurements. GUI builds use glyph-backed
measurement at these triggers; builds without GUI use an estimator. Geometry
and most text-anchor placement are outside this timing slice. For the first
line without attachments, Retail/PTR layout assigns TOP and LEFT points: the
first TOP is `-10 - top` from the tooltip; subsequent TOP points follow the
preceding indexed left line with the configured spacing. A hidden left line with a
known frame is omitted from the height sum; spacing is added only after a
nonzero accumulated height. Hidden lines still remain the indexed anchor
reference (WM72). LEFT is `10 + left` from the tooltip. Shown right lines anchor RIGHT to the same left line's LEFT
by the content width. A hidden right line retains its previous points until
shown (WM72). Hidden columns do not contribute text width. An unforced,
unwrapped two-column row reserves 38.4 in
width selection (WM72). A nonempty right text disables a double line's
requested wrap; an empty right text leaves the requested flag unchanged (WM72).
On all clients, `AddLine` and `AddDoubleLine` without text on both sides append
no row; only a string or a number is text, and a space is text. VERIFIED on
Forever, Retail and PTR (clean room answer 245), INFERRED on Wrath, Mists, Era
and Anniversary.
The renderer follows these matching anchors for
attachment-free rows. Attachment offsets, forced-width layout, and manually
reanchored rows outside those point pairs remain outside this slice. Ordinary
`GetPoint` publication is inferred, not observed. On all clients but Wrath, outer width
and height add 20.48 plus their explicit sides after content sizing. Padding
sides are right, bottom, left, top; omitted left and top preserve their prior
values. This arithmetic follows WM63-L23 (Retail 12.1.5.70688) and clean room answer 337
(outer width VERIFIED on Forever and Mists). Render and periodic
update do not recalculate Retail/PTR content size; they resolve stored geometry.
WM63-L4 line 27 verifies that the native periodic-update override does not call
the content-sizing routine. WM63 is evidence for Retail 70688 only. Forever has the same rule:
only `Show`, `SetPadding` and `AppendText` size a tooltip (**VERIFIED**, clean room answer 340).

Forever, Mists, Era and Anniversary use the same row geometry: the row anchors, the width that a
wrapped left FontString gets, the measured row heights and the outer size. INFERRED there: the
10 units before the first row, the spacing of 2, the outer height, the four padding sides, and
all of it on Era and Anniversary. The timing of Mists, Era and Anniversary is different here: a content change stores an
estimated size at once, `Show` and `SetPadding` lay out with glyphs, and the window does so again
before it draws. Whether these clients wait for `Show` too is **UNKNOWN**. Wrath keeps its own sizes ([wrath](wrath-tooltip-attachment.md)).

## Custom line spacing

Inter-row spacing has an effective default of 2 layout units. With no explicit
override, `GetCustomLineSpacing` publishes no values; it does not publish the
effective default. The override is stored state of the receiving tooltip, and
an explicit set publishes its exact value, including `0`: a fresh tooltip
publishes nothing, `SetCustomLineSpacing(0)` reads back `0`, and
`SetCustomLineSpacing(5)` reads back `5`. Layout uses the stored override when
present and 2 otherwise. The original `GameTooltip_InsertFrame` consumer
(`Blizzard_SharedXML/SharedTooltipTemplates.lua:200`) evaluates
`GetCustomLineSpacing() or 2`, so absent values select 2 while an explicit 0
remains 0 (zero is truthy in Lua) and reserves rows with no gap.
Native evidence: WM63-L23 line 40, Retail 12.1.5.70688. This publication
contract applies to Retail and PTR only; WM63 does not cover the other
profiles, which keep publishing the numeric 0 that their baselines already
accept. WM63 does not state whether `ClearLines` or `SetOwner` resets the
override, so the simulator makes no such claim.

## Owner argument admission

Retail/PTR `SetOwner` rejects missing, nil and other non-table owner arguments
before clearing or changing existing state. The native internal null-owner
path used by `Hide` is not a public `SetOwner(nil)` operation (WM95).
The original `GameTooltip_SetDefaultAnchor` consumer retains the existing
owned tooltip when its caller supplies an invalid parent.

## AppendText

On Retail, PTR and Forever, `AppendText` appends to the first left FontString's current
text, including direct FontString edits. It does not select the last row or
add a row. It updates pooled text and stored line presentation, then sizes
synchronously. With no active rows it validates the argument but does not
insert text or invoke layout. Strings and numbers are accepted; other types
raise the usage error. Text concatenation stops at embedded NUL bytes.
Evidence: WM95, Retail 12.1.5.70688. Existing ownerless layout returns without
sizing. The method returns no value (**VERIFIED**, clean room answer 238). **INFERRED**
from the same answer: a secret argument does not make line 1 secret, and a line 1 that is
already secret stays secret. On Forever the first left
row, no new row, and neither text nor sizing without rows are **VERIFIED** (clean room
answer 661, 21); the argument types and the byte limit are **INFERRED** from Retail. The
older clients append to the last data line (**UNKNOWN**).

`emulate_append_text_utf8_cap` is the single **EMULATED** byte-limit seam.
Native truncates at 255 payload bytes, which can split a UTF-8 character.
The simulator stores Rust strings and retains the largest complete-character
prefix at or below 255 bytes. ASCII and a multibyte boundary crossing have
behavioral tests through the original loaded tooltip processing flow.
The backpack consumer is preservation coverage; the two-row `ProcessInfo`
consumer rejects a last-row or DTO-only implementation.

- **INFERRED (Retail/PTR, category hover):** `SetText` must register the first line FontString before the next `AddLine` and sizing trigger. Sequential layout can then anchor the blank line below the title and the original `GameTooltip_AddStatusBar` can attach to it. Existing row spacing applies; exact native gap is UNKNOWN. The Forever Camelot achievement entry point redirects to Legacy Challenges, not the Retail category summary.

- **INFERRED (Retail/PTR, Black Market Time Left):** Nonempty `SetText` on an owned tooltip supplies positive dimensions without a separate `Show` call. The original Time Left hover displays the supplied duration; exact native sizing timing is UNKNOWN.
