# FontString line spacing

`FontString:SetSpacing` stores per-`FontString` line spacing; `GetSpacing` returns that stored value. At `d6d7a9078`, the default-feature simulator path applies it between shaped lines in regular and segmented rendering and in `GetStringHeight`/auto-height measurement. At `4ccf92ee0` and `2c0dcb53f`, initial construction and explicit `SetFontObject` assignment snapshot an explicitly defined FontObject spacing value and refresh auto text height. This is source-backed simulator behavior, not native-verified behavior.

## What it must do

- [x] Nonzero spacing moves the second glyph baseline by one spacing unit while leaving the first unchanged; zero spacing retains the existing output.
- [ ] A FontString stores 0 for a negative spacing from `SetSpacing`, from its XML attribute and from its Font object, without an error. The Font object keeps the negative value (**VERIFIED** Mists and Retail, answer 277 (a); **INFERRED** the other clients). A negative XML `spacing` on a Font object is **UNKNOWN** and stays as given.
- [x] `GetStringHeight` and auto text height add spacing only between lines; single-line height stays unchanged.
- [x] Explicit newlines and wrapped lines use the same spacing policy; text scale does not scale the spacing (answer 213).
- [x] `GetNumLines` counts layout lines rather than treating spacing as extra lines, including without an attached font system.
- [x] Rendering and text-height/line-count measurement wrap at the local resolved span when opposing horizontal anchors constrain the FontString, even if its stored width was automatically measured from text. A single-anchor text-derived width remains unconstrained. `GetLineHeight` uses the same simulator line metric as `GetStringHeight` so consumer max-line budgets fit complete lines. INFERRED from the original SpellBookItem, CommunitiesListEntry and MountJournal XML/Lua consumers; exact native glyph and line-height metrics remain unknown.
- [ ] A text in exactly its own width keeps all words on one line at every UI scale: `GetNumLines`, `IsTruncated`, the drawn glyphs, inline icons and the block heights of SimpleHTML use the one limit of `wrap_limit` (`src/render/indented_wrap.rs`): the width rounded up to a whole pixel of the face ([letter steps](fontstring-letter-steps.md)), plus 0.01 against rounding errors. A wider text wraps.
- [ ] A change of the UI scale or the screen size measures the auto height of every anchored wrapped text and the auto width of every FontString again (`tests/wrap_display_change.rs`).
- [x] Segmented, colored FontString text applies spacing when wrapping to another line.
- [x] The regular glyph-layout cache keys spacing, stores spaced line coordinates and total height, and receives spacing scaled by the FontString effective scale.
- [x] Initial FontString construction with an explicitly spaced FontObject copies that spacing into the FontString snapshot.
- [x] Explicit `SetFontObject` assignment copies explicitly defined FontObject spacing and refreshes auto text height.
- [x] The FontString's later local `SetSpacing` remains independent and does not mutate the FontObject.

## XML attributes

The client `UI.xsd` (PTR, Wrath, Classic) declares `spacing` on `<Font>` and `spacing` and `indented` on `<FontString>`, with defaults 0 and false. `<Font>` has no `indented` attribute.

- [ ] `<Font spacing>` sets the spacing of the font object, also of the roman member of a `<FontFamily>`. A font that inherits gets the spacing of its parent; its own attribute replaces it.
- [ ] `<FontString spacing indented>` configures the FontString as `SetSpacing` and `SetIndentedWordWrap` do, also from a virtual FontString template, for XML FontStrings and `CreateFontString`.
- [ ] **INFERRED:** a named attribute ends inheritance of that property, as the setter does: a later `SetFontObject` does not replace it.

## Indented word wrap

`SetIndentedWordWrap` and XML `indented` are stored and returned. Proof: static analysis of the client binaries, **VERIFIED** for Mists, **INFERRED** for Retail and for the other clients; no in-client run.

- [ ] The indent is 15 screen pixels. Font height, text scale and frame scale do not multiply it. In the local units of a FontString it is 15 / (screen pixels per effective UI unit), and a change of scale or screen size measures again.
- [ ] Every line after the first line of one layout is indented by the same amount, also after `\n` and `|n` (`|n` **INFERRED** on Retail). The indent does not add up line by line.
- [ ] Those lines wrap 15 pixels narrower, so `GetStringHeight` and `GetNumLines` can grow. `GetStringWidth` and `GetWrappedWidth` do not add the indent.
- [ ] A changed flag from `SetIndentedWordWrap` or a linked Font rebuilds the drawing only: the stored size and the rectangle stay ([rectangle queries](rectangle-geometry-queries.md), item 47). The next measurement uses the flag, so XML `indented` applies before the XML text.
- [ ] LEFT: the line starts 15 pixels in. CENTER: no offset, only the narrower wrap. RIGHT: `x = right-aligned x - indent`, that is `x = width - line width - indent`. A line that fills the narrower width `width - indent` therefore starts at 0 and ends 15 pixels before the right edge.
- [ ] A message frame applies this to each message on its own; the first line of a message is not indented.
- [ ] A text without the flag is shaped once, as before.

Stock users of the flag: chat windows (through the chat font object), Communities chat, GM chat, the WoW Token tutorial, the Retail adventures combat log, and the Wrath `ChatFrame.xml` FontString. No quest objective text sets it.

Not indented: SimpleHTML, EditBox, FontStrings that are drawn from colored text segments (tooltip lines set with segments), and the estimate used when no font system is attached. Native behaviour of these cases is **UNKNOWN**.

`src/render/indented_wrap.rs` holds the unit, the line start and the line breaks; measurement (`src/render/font.rs`), glyph layout (`crates/sim-gui/src/render/glyph.rs`) and inline-icon layout (`crates/sim-gui/src/render/glyph/inline_emit.rs`) use it. Tests: `tests/indented_word_wrap.rs`, `crates/sim-gui/src/render/glyph/tests.rs`, `crates/sim-gui/src/iced_app/message_frame_render_tests.rs`.

## How it works

See [rendering pipeline](../rendering-pipeline.md) and [Lua API](../lua-api.md). Empty string metrics and the separate automatic rectangle floor are covered by [item 45, including native addresses](rectangle-geometry-queries.md#fontstring-automatic-extent-item-45).

## Implementation inventory

- `crates/sim-base/src/widget/frame.rs` — per-frame spacing state.
- `src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs` — reads explicit FontObject spacing into the construction/assignment snapshot and detects changes.
- `src/lua_api/frame/methods/widgets/editbox.rs` — setter, getter, auto-height refresh.
- `src/lua_api/frame/methods/text_attribute_event/text.rs` — FontString height and line-count queries.
- `src/render/font.rs` — shaped height and line-count metrics.
- `crates/sim-gui/src/render/glyph.rs`, `crates/sim-gui/src/render/glyph/text_emit.rs` — cached glyph layout, line coordinates and rendered height.
- `src/iced_app/quad_builders.rs` — regular text passes `text_line_spacing * effective_scale` to glyph emission; segmented colored placement adds that same scaled spacing on a new layout line.
- `src/iced_app/message_frame_render.rs` — deliberately passes `0.0` for message measurement and emission; this FontString change does not establish MessageFrame spacing.

## Source-lane proof

At `d6d7a9078`, default-feature targeted source tests were RED 0/2 for renderer glyph placement and RED 0/3 for integration height/auto-height behavior. Final targeted GREEN is **2/2 library tests** and **4/4 integration tests**; the fourth integration case covers line count without an attached font system. Logs: `/tmp/font-spacing-{lib,integration}-{red,green-current}.log`; full ledger: `/tmp/cross-version-font-spacing-proof.md`.

At `4ccf92ee0` and `2c0dcb53f`, the grouped default-feature `spacing_roundtrip` batch is GREEN **12/12**: construction and explicit assignment snapshot tests pass alongside ten existing spacing controls. The first implementation left `SetFontObject` auto text height stale; `2c0dcb53f` fixes that refresh. Actual logs: `/tmp/font-object-spacing-green-final-{build,}.log`; ledger: `/tmp/cross-version-font-object-spacing-proof.md`. Independent verification, including the readability refactor `00c4edb01`, passes 16 focused font cases plus format/check; `/tmp/cross-version-anchor-font-proof.md` records exact commands and scope.

Independent verification of the earlier renderer/measurement scope reused the six exact-source spacing tests and passed four additional measurement/glyph controls, format, and default-feature check without warnings. See `/tmp/cross-version-text-animation-proof.md`. No native-client, full-profile, broad-suite, or GUI-parity claim follows from these counts.

## Tests asserting this spec

- `src/iced_app/quad_builders_tests.rs` — regular nonempty glyph placement and segmented colored wrap.
- `src/loader/tests/xml_text_region_defaults.rs` — XML `spacing` and `indented` on font objects, FontStrings and templates.
- `tests/spacing_roundtrip.rs` — Lua height, auto-height, wrapping, text scale, count, getter, and explicit FontObject spacing snapshot.

## Untested / out of scope

Exact native spacing units, EditBox and SimpleHTML rendering, tooltip/message-frame spacing semantics, later live `FontObject` mutation, FontObject graph propagation, precedence of local spacing set before a later `SetFontObject`, and full GUI visual parity are not established. `SetSpacing` is shared in the method registration path, but the documented/rendered proof here is bounded to `FontString`; it does not assign this behavior to `MessageFrame`.
