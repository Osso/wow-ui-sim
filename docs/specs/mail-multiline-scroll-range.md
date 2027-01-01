# Multiline mail scroll extent

The original Send Mail body uses a multiline EditBox inside a scroll child. The ScrollFrame must include the actual text extent when it computes the available range.

## What it must do

- [ ] Apply the EditBox `multiLine` declaration before lifecycle scripts. The original Send Mail EditBox is multiline without a Lua setter.
- [ ] Measure wrapped and explicit lines with the same shaping used for the caret and text. The editable extent is at least its supplied layout height and can grow with the text; it must shrink when the draft becomes shorter.
- [ ] After a draft change, the original cursor handler receives the current range and can scroll the last line into the viewport without changing Blizzard Lua or XML. **VERIFIED (simulator replay):** if this callback runs before the new range is published, the original handler consumes its pending update at the old limit and does not retry.

## How it works

- [ScrollFrame offsets](scrollframe-offsets.md)
- Forever `Blizzard_MailFrame.toc:7–8` selects `MailFrame.xml:513–577`; Retail 70783 selects the equivalent view at `MailFrame.xml:494–541`. These views share `Blizzard_SharedXML/Shared/InputBox/InputBoxTemplates.lua:21–95`.

## Implementation inventory

- `crates/sim-xml/src/types.rs` and `crates/sim-frames/src/lua_api/globals/template/direct/editbox.rs` carry the XML `multiLine` value into the editor.
- `src/render/editbox_layout.rs` measures shaped multiline content.
- `src/lua_api/editbox_update.rs` publishes an intrinsic extent and invalidates scroll and layout caches.
- `src/layout.rs` uses the larger of the declared height and the intrinsic extent for the EditBox.

## Tests asserting this spec

- `tests/mail_multiline_scroll_range.rs` verifies two draft lengths in the original Forever and Retail Send Mail consumers.

## Out of scope

- Native editor padding beyond its supplied insets, native callback timing, and standalone non-scrolling EditBoxes.
