# Message frame inline colors

The shared glyph renderer applies hexadecimal WoW color escapes to visible glyphs. The original Forever and Retail Guild Bank logs use these escapes (`Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:750–805`). **VERIFIED (original consumer):** `Blizzard_SharedXML/ScrollingMessageFrame.lua:630–656` sets marked-up text on pooled `FontString` lines. A fix to the native-style MessageFrame draw path alone does not color these lines.

## What it must do

- [ ] Preserve literal `|cAARRGGBB` colors through shaping and wrapping. The original item and money logs must show actor and age colors; the withdrawal verb must have its separate color.
- [ ] **INFERRED (R88h145):** `|r` closes an inline color span. The underlying line color and all existing line/frame fade controls remain separate; stored messages and their color IDs do not change. The inline alpha multiplies the base paint alpha in the simulator; native alpha order is **UNKNOWN**.
- [ ] Hyperlinks and grammar escapes preserve their visible text; paint spans do not add width or change line alignment.
- [ ] Text with `|T`/`|A` icons keeps its colors: a span reaches across icons, nested spans close one at a time, and each wrapped or broken line keeps the color in force. A color change inside a word does not split the word. **INFERRED:** the span does not tint the icon.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-render/src/wow_markup.rs` — visible text and color changes from one markup scan.
- `src/render/glyph/text_emit.rs` — cached shaping and colored glyph emission.
- `crates/sim-render/src/inline_markup.rs`, `src/render/glyph/inline_emit.rs` — text with icons.
- `src/iced_app/quad_builders.rs` — shared text paint for original scrolling-message FontStrings.
- `src/iced_app/message_frame_render.rs` — the same paint for native-style message frames.

## Tests asserting this spec

- `tests/guild_bank_message_colors.rs` — original Guild Bank item and money logs with distinct actions and actors.

## Out of scope

Named color lookup ([colour markup](colour-markup.md)), embedded texture rendering in these messages, and native pixel equivalence.
