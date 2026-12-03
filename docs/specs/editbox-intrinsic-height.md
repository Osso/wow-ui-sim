# EditBox intrinsic height

A multiline EditBox with no explicit height measures its own text using its own font and constrained width.

## What it must do

- [ ] The original Calendar description editor shows text instead of a zero-height child; adding line breaks increases both text height and unconstrained EditBox height.
- [ ] A `Text` child does not replace the EditBox's own text during measurement. Buttons continue measuring the button text region.
- [ ] INFERRED: use the shared text measurement metrics for auto-sized multiline EditBoxes, without overriding explicit heights. Native exact line-height rounding is unknown.

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/text.rs` — intrinsic measurement and auto-sizing.

## Evidence

VERIFIED: Retail Calendar Mainline `Blizzard_Calendar.xml:844–878` uses the pinned `Blizzard_SharedXML/Shared/Scroll/ScrollTemplates.xml:21–43` multiline EditBox template. `ScrollTemplates.lua:216–220` refreshes the original scroll view on text changes.

## Tests asserting this spec

- `tests/blizzard_calendar_loads.rs`
