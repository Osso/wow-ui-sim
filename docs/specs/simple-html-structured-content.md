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
- [ ] A link has one hit rectangle for each line it is on, not the whole paragraph rectangle. It covers the glyphs where the block draws them, with its justification and inline icons; in a block with icons it is as high as the line.
- [ ] Hyperlinks are enabled by default. `SetHyperlinksEnabled(false)` stops all three scripts (**VERIFIED** Retail; **INFERRED** other clients).
- [ ] The XML attribute `hyperlinksEnabled` of any frame and `SetHyperlinksEnabled` set one frame flag, which `GetHyperlinksEnabled` reads. Frames other than SimpleHTML start with it off (**UNKNOWN** natively).
- [ ] Script arguments: `OnHyperlinkEnter(self, link, text, region, left, top, width, height)`, `OnHyperlinkClick(self, link, text, button, region, left, top, width, height)`, `OnHyperlinkLeave(self)`. `link` is the link data and `text` the full marked-up link. **VERIFIED** (answer 194, Retail and Mists); other clients **INFERRED**. **INFERRED:** `text` includes a color and `|r` that enclose the link directly.
- [ ] A left-button press and release within a link clicks it; the pointer enters and leaves it (**INFERRED** order: enter, click, leave). Blank and header clicks, disabled links and replaced content do not click stale targets.
- [ ] `region` is the FontString of the text block (P, H1, H2, H3) that holds the link, a child of the SimpleHTML frame and in its `GetRegions()`. The links of one block share it. **VERIFIED** (answer 196, Retail and Mists); other clients **INFERRED**.
- [ ] `left` and `top` are offsets from the TOPLEFT of `region`: right is positive, below the top is negative. `top` is the TOP edge of the link, although stock `InlineHyperlinkFrame_OnEnter` names it `bottom`; the bottom edge is `top - height`. The values are in the units of the FontString's effective scale. **VERIFIED** (answer 196, Retail and Mists); other clients **INFERRED**.
- [ ] A move from one line of a wrapped link to the next runs `OnHyperlinkLeave` and then `OnHyperlinkEnter`. **UNKNOWN** natively.
- [ ] Execute original cached Wrath ItemTextFrame ITEM_TEXT_READY content producer and Retail GlueDialog SimpleHTML callback in isolated dependency fixtures. URL sink is capture-only, never an OS launch.

## How it works

- [Widget architecture](../widget-system.md)
- [Rendering](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/simple_html.rs` and `simple_html/`: structured content and layout.
- `src/lua_api/frame/methods/text_attribute_event/text/`: styles and measurement.
- `src/iced_app/quad_builders.rs`, `simple_html_render.rs`, `simple_html_input.rs`, `mouse.rs`: presentation/input.

## Tests asserting this spec

- `src/iced_app/simple_html_tests.rs`: original cached consumer regions/functions; emitted geometry and pointer-to-callback assertions; script arguments of a raw `|H` link on enter, click and leave; the tooltip anchor of the unchanged stock `InlineHyperlinkFrame_OnEnter`, and one region for the two links of a block.
- `crates/sim-gui/src/iced_app/simple_html_render_tests.rs`: `|c` colors of the emitted glyphs; inline icons and the link after one.
- `src/lua_api/globals/template/direct_tests.rs`: XML `hyperlinksEnabled`.
- `tests/simple_html.rs`: hyperlink markup from raw text and from `<a href>`; existing public text/style/width contracts remain preservation tests.
- `tests/blizzard_ui/blizzard_accountsaveui/behavior_update_sizing.rs`: original glue widget text height and the locked/unlocked panel height.

## Known gaps (current cycle)

- [x] Both profile fixtures reached missing-heading-color RED before producer; Retail callback/geometry and Wrath content geometry became GREEN. XML font roles resolve the actual created frame name, not an invented `__frame_ID` global; pointer fixtures use an anchored ancestor.
- [ ] An inline icon is not a click target, also when it is inside a link.
- [ ] The simulator makes the FontString of a block when a hyperlink script first names it, so `GetRegions()` does not list the other blocks or any block before that. The client lists all block FontStrings (**INFERRED** Mists, **UNKNOWN** Retail).
- [ ] The block FontString has no text, because the frame draws the text: `GetText()` on it is not modeled. **UNKNOWN** whether a region that a script keeps stays valid after `SetText`.
- [ ] Only SimpleHTML frames have hyperlink input: links in native MessageFrame lines, chat lines and FontString children of a frame run no script.
- [ ] Only the left button clicks a link. The parent propagation of hyperlinks is not modeled (**UNKNOWN** combinations).
- [ ] A build without `gui` measures a block with icons from its text only.
- [ ] Full glue/game startup and routing, other-profile/native/asset acceptance remain unproved. Final verifier gates remain separate from these bounded builds/tests.

## Out of scope

General HTML/CSS, tables/images, external resources, browser behavior, URL launching, full glue boot, other profiles and native equivalence. Unknown tags supply no layout semantics; malformed HTML behavior is not a compatibility promise.
