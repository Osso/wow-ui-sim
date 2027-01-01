# Hyperlinks in frame text

Links in the text that a frame draws run `OnHyperlinkEnter`, `OnHyperlinkLeave` and `OnHyperlinkClick`: a FontString child of a frame (the stock chat lines), a line of a native MessageFrame and a block of a SimpleHTML frame. SimpleHTML layout is in [SimpleHTML structured content](simple-html-structured-content.md). Evidence is clean-room answers 194, 196 and 199; a label without a client name covers Retail, PTR and Mists, and other clients are **INFERRED**.

## What it must do

### Which frame

- [ ] A frame has links when `SetHyperlinksEnabled(true)` or the XML attribute `hyperlinksEnabled="true"` set its flag. The default is false for Frame, MessageFrame, Button and EditBox and true for SimpleHTML (**VERIFIED**). A script handler does not enable links, and `GetHyperlinksEnabled` reads only the frame's own flag (**VERIFIED**). The default of a native ScrollingMessageFrame is **UNKNOWN**; it has the MessageFrame value.
- [ ] A frame with `SetHyperlinkPropagateToParent(true)` gives its links to the receiver of its parent, also when its own flag is on. When the parent has no receiver, no frame gets them. Several levels work (**VERIFIED**). `self` is the receiver and `region` the FontString that holds the link.

### Pointer

- [ ] Links work on a frame without mouse input (**VERIFIED**). A press and release on a link do not reach a frame below; a click beside the link reaches it (**INFERRED**). A link gives no `OnEnter` or `OnLeave` to a frame without mouse motion (**INFERRED**).
- [ ] Clicks and motion are separate channels (**VERIFIED** Mists and PTR). A frame above the link that takes clicks covers it for clicks, one that takes motion covers it for hover, and one that takes only one of the two leaves the other to the link (**INFERRED**, answer 199a).
- [ ] While the pointer is on a link, frames below get no hover (**INFERRED**, simulator choice).
- [ ] A shown line with alpha 0 keeps its links; a hidden FontString has none (**INFERRED**). Text that a clipping ancestor cuts off has none (**VERIFIED** PTR and Mists, **INFERRED** Retail).
- [ ] A click is a release on the same link of the same region as the press, with the left or right button (**VERIFIED** match; any button is **INFERRED**). The focused EditBox keeps its focus, so that a shift-click can put the link in the chat line (**INFERRED**).

### Scripts

- [ ] `OnHyperlinkEnter(self, link, text, region, left, top, width, height)`, `OnHyperlinkClick(self, link, text, button, region, left, top, width, height)`, `OnHyperlinkLeave(self)` (**VERIFIED** Retail and Mists).
- [ ] `left` and `top` are offsets from the TOPLEFT of `region`, `top` negative downward, in the units of its effective scale. The rectangle is that of the line segment under the pointer and is not clipped (**VERIFIED**).
- [ ] `OUTLINE` and `THICKOUTLINE` do not move the rectangle: their offset moves only the drawn glyphs. The rectangle comes from the pen position and the line advance, which the larger outline cell does not change (**VERIFIED** Retail, answer 216; **INFERRED** Mists and the other clients). `THICKOUTLINE` makes it 1 pixel wider for each letter, because the [letter step](fontstring-letter-steps.md) is 1 pixel larger. An outline also adds room to the automatic width, so a centered text can start at another place.
- [ ] A move from one segment of a wrapped link to the next keeps the link: no `OnHyperlinkLeave` (**INFERRED** from the active link index, answer 199f).
- [ ] After a change of text, layout or visibility under a resting pointer, the next frame update tests the pointer again and runs `OnHyperlinkLeave` or `OnHyperlinkEnter` without a pointer move. A test without a move is **VERIFIED** for Mists; the timing is **INFERRED**. This test must not drop redraw marks: a region that the layout of the same tick moved is drawn at its new place.
- [ ] A line of a native MessageFrame has a FontString for its place counted from the newest line, made when a script first names it. It has no text (**UNKNOWN** natively).

## Not covered

- [ ] A link outside the rectangle of the frame that draws or owns it has no input.
- [ ] Rotation or scale animation of a region, and the pressed-button text offset, do not move its links.
- [ ] No links in: Button text without a child FontString, GameTooltip lines, EditBox text, FontStrings with color segments but no icon. The middle button reaches no link. An inline icon is not a target.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/hyperlink_tests.rs`: child FontString, propagation, MessageFrame line, covering frame, press on the same link.
- `crates/sim-frames/src/widget/hyperlinks.rs`: the receiver of propagating frames.
- `crates/sim-gui/src/iced_app/simple_html_tests.rs`: SimpleHTML.
