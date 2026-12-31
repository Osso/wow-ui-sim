# Message frame inline colors

The shared glyph renderer applies hexadecimal WoW color escapes to visible glyphs. The original Forever and Retail Guild Bank logs use these escapes (`Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:750–805`). **VERIFIED (original consumer):** `Blizzard_SharedXML/ScrollingMessageFrame.lua:630–656` sets marked-up text on pooled `FontString` lines. A fix to the native-style MessageFrame draw path alone does not color these lines.

## What it must do

- [ ] Preserve literal `|cAARRGGBB` colors through shaping and wrapping. The original item and money logs must show actor and age colors; the withdrawal verb must have its separate color.
- [ ] **INFERRED (R88h145):** `|r` closes an inline color span. The underlying line color and all existing line/frame fade controls remain separate; stored messages and their color IDs do not change. The inline alpha multiplies the base paint alpha in the simulator; native alpha order is **UNKNOWN**.
- [ ] Hyperlinks and grammar escapes preserve their visible text; paint spans do not add width or change line alignment.
- [ ] Text with `|T`/`|A` icons keeps its colors: a span reaches across icons, nested spans close one at a time, and each wrapped or broken line keeps the color in force. A color change inside a word does not split the word. **INFERRED:** the span does not tint the icon.
- [ ] A native `MessageFrame` or `ScrollingMessageFrame` draws `|T`/`|A` icons with the function FontStrings use: the icon takes room in the line, a tall icon raises the line and moves older messages up, wrapped messages are measured as they are drawn, and the icon fades with its message. Chat raid icons on Wrath are such a user.
- [ ] The `<FontString>` element of a `MessageFrame` or `ScrollingMessageFrame` (own or template) configures the font of the message lines: font object (`inherits`, `font`) or font file (`font` with `<FontHeight>`; a file without a height does not apply), height, `justifyH`/`justifyV`, `spacing`, `<Shadow>`, `indented` and color. It makes no region. **VERIFIED** (answer 194, Retail and Mists `MessageFrame`). Users: `UIErrorsFrame` (`ErrorFont`, `CENTER`; all clients), the Wrath `ChatFrameTemplate` and `GuildBankMessageFrame` (`ChatFontNormal`, `LEFT`). **INFERRED:** `ScrollingMessageFrame`, and Era, Anniversary, Wrath and Forever.
- [ ] The element's color is the frame's `GetTextColor` value only. `AddMessage` without a color draws opaque white. **VERIFIED** (answer 194, Retail and Mists); other clients **INFERRED**.
- [ ] A native message frame is `CENTER`/`MIDDLE` by default, and a font object with a defined justification supplies it. **VERIFIED** (answer 194, Retail and Mists); other clients **INFERRED**.
- [ ] `SetJustifyH` on a message frame ends the inheritance of both justifications, also when the value does not change; a later `SetFontObject` does not restore it. **VERIFIED** (answer 194, Retail and Mists). **INFERRED:** `SetJustifyV` and a justification named in XML end it too; `ScrollingMessageFrame` and other clients. The Lua `ScrollingMessageFrameMixin` on a plain frame is not covered (**UNKNOWN**).
- [ ] A native message frame follows its insert mode. `BOTTOM` (default): the newest message is at the bottom edge and older ones are above it. `TOP` (`UIErrorsFrame`): the newest message is at the top edge and older ones are below it. A scroll offset hides the newest messages, and a full frame drops the oldest ones. VERIFIED for the Lua frame (`ScrollingMessageFrame.lua:592-601`, Retail); **INFERRED** for native frames.
- [ ] A native message frame draws each line with the frame's justification, text and icons alike, and with the frame's shadow color and offset. A frame without a shadow draws none.
- [ ] A native message frame draws and measures its font size, line spacing, icons and shadow offset at its effective scale, as a FontString does.

## Known gaps

- [ ] Text with `|T`/`|A` icons ignores the alpha gradient (`SetAlphaGradient`), glyphs and icons. The vendor callers are `QuestInfoDescriptionText` with server quest text; whether that text holds icons is **UNKNOWN**.
- [ ] Indented word wrap is stored and returned, but the renderer does not indent wrapped lines, in message frames or FontStrings.
- [ ] An ordinary XML `FontString` does not apply its `indented` or `spacing` attribute.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-render/src/wow_markup.rs` — visible text and color changes from one markup scan.
- `crates/sim-gui/src/render/glyph/text_emit.rs` — cached shaping and colored glyph emission.
- `crates/sim-render/src/inline_markup.rs`, `crates/sim-gui/src/render/glyph/inline_emit.rs` — text with icons.
- `crates/sim-gui/src/iced_app/quad_builders.rs` — shared text paint for original scrolling-message FontStrings.
- `crates/sim-gui/src/iced_app/message_frame_render.rs` — the same paint and icon layout for native-style message frames.
- `src/loader/own_text.rs` — the `<FontString>` element of a message frame.

## Tests asserting this spec

- `tests/guild_bank_message_colors.rs` — original Guild Bank item and money logs with distinct actions and actors.
- `crates/sim-gui/src/iced_app/message_frame_render_tests.rs` — icons in native message frames: line height, wrapping, fading; justification, shadow, scale and insert mode.
- `src/loader/tests/xml_text_region_defaults.rs` — the `<FontString>` element of a message frame; inherited and explicit justification.

## Out of scope

Named color lookup ([colour markup](colour-markup.md)), and native pixel equivalence.
