# SimpleHTML structured content (H1)

Integration checkpoint (2026-10-16): Retail/Wrath original-consumer RED → GREEN, existing SimpleHTML preservation and separate startup observations recorded in [bounded proof](../baselines/approved-batch-2026-10-16.md). No native-parity claim.

Bounded simulator contract for paragraph/header geometry and HTML anchor callbacks. Sources live in `src/lua_api/simple_html/`, text API methods and GUI emission/input. Approval: H1, 2026-10-16. This is not native-parity evidence.

## What it must do

- [ ] Lay out p/h1/h2/h3 as separate ordered blocks, honoring their configured font sizes/colors and line spacing; retain plain-text GetText behavior separately from document presentation.
- [ ] Render and measure the same wrapping/block geometry; GetContentHeight includes all blocks and changes with resolved width.
- [ ] A block paints its `|c` colors with the function FontStrings use. A span continues across `<a>` and `<br/>` in its block and ends at `|r`. **UNKNOWN:** a span that crosses a block boundary; the next block starts with its own color.
- [ ] A block with `|T`/`|A` escapes is measured, wrapped, justified and drawn by the function FontStrings use; its icons take room in the line and scale with the frame. A block that holds only an icon keeps its height. Link regions stay on the link text. User: the Mists spell book `What's Changed` entries (`WhatHasChangedEntryTemplate`) with the `WHC_*` strings.
- [ ] For original AccountSave XML with `resizeToFitContents="true"`, the SimpleHTML height follows the measured text and its resolved width. Changing only the panel height must not change that content height.
- [ ] Raw `|Htype:data|h[text]|h` in the text is a hyperlink, without `<a href>`; `SetHyperlinkFormat` does not gate it. **VERIFIED** (answer 194, Retail and Mists); other clients **INFERRED**.
- [ ] `<a href>` becomes hyperlink markup by the hyperlink format, default `|H%s|h%s|h`: the target, then the label. **VERIFIED** (answer 194, Retail and Mists): the default and that the format converts anchors only; other clients **INFERRED**.
- [ ] A link has one hit rectangle for each line it is on, not the whole paragraph rectangle.
- [ ] Hyperlinks are enabled by default. `SetHyperlinksEnabled(false)` stops all three scripts (**VERIFIED** Retail; **INFERRED** other clients).
- [ ] Script arguments: `OnHyperlinkEnter(self, link, text, region, left, top, width, height)`, `OnHyperlinkClick(self, link, text, button, region, left, top, width, height)`, `OnHyperlinkLeave(self)`. `link` is the link data and `text` the full marked-up link. **VERIFIED** (answer 194, Retail and Mists); other clients **INFERRED**. **INFERRED:** `text` includes a color and `|r` that enclose the link directly.
- [ ] A left-button press and release within a link clicks it; the pointer enters and leaves it (**INFERRED** order: enter, click, leave). Blank and header clicks, disabled links and replaced content do not click stale targets.
- [ ] The rectangle is in the frame's UI coordinates from the bottom left of the screen, as `GetLeft` and `GetTop`. **INFERRED**; **UNKNOWN** whether the client gives offsets from the region.
- [ ] Execute original cached Wrath ItemTextFrame ITEM_TEXT_READY content producer and Retail GlueDialog SimpleHTML callback in isolated dependency fixtures. URL sink is capture-only, never an OS launch.

## How it works

- [Widget architecture](../widget-system.md)
- [Rendering](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/simple_html.rs` and `simple_html/`: structured content and layout.
- `src/lua_api/frame/methods/text_attribute_event/text/`: styles and measurement.
- `src/iced_app/quad_builders.rs`, `simple_html_render.rs`, `mouse.rs`: presentation/input.

## Tests asserting this spec

- `src/iced_app/simple_html_tests.rs`: original cached consumer regions/functions; emitted geometry and pointer-to-callback assertions; script arguments of a raw `|H` link on enter, click and leave.
- `crates/sim-gui/src/iced_app/simple_html_render_tests.rs`: `|c` colors of the emitted glyphs; inline icons and the link after one.
- `tests/simple_html.rs`: hyperlink markup from raw text and from `<a href>`; existing public text/style/width contracts remain preservation tests.
- `tests/blizzard_ui/blizzard_accountsaveui/behavior_update_sizing.rs`: original glue widget text height and the locked/unlocked panel height.

## Known gaps (current cycle)

- [x] Both profile fixtures reached missing-heading-color RED before producer; Retail callback/geometry and Wrath content geometry became GREEN. XML font roles resolve the actual created frame name, not an invented `__frame_ID` global; pointer fixtures use an anchored ancestor.
- [ ] An inline icon is not a click target, also when it is inside a link.
- [ ] `region` is nil: the simulator makes no FontString for a SimpleHTML block. Vendor handlers anchor their tooltip to it.
- [ ] Only the left button clicks a link. The parent propagation of hyperlinks is not modeled (**UNKNOWN** combinations).
- [ ] A build without `gui` measures a block with icons from its text only.
- [ ] Full glue/game startup and routing, other-profile/native/asset acceptance remain unproved. Final verifier gates remain separate from these bounded builds/tests.

## Out of scope

General HTML/CSS, tables/images, external resources, browser behavior, URL launching, full glue boot, other profiles and native equivalence. Unknown tags supply no layout semantics; malformed HTML behavior is not a compatibility promise.
