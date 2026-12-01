# Message frame inline colors

The shared message-frame renderer applies hexadecimal WoW color escapes to visible glyphs. The original Forever Guild Bank uses these escapes in its item and money logs (`Blizzard_GuildBankUI/Mainline/Blizzard_GuildBankUI.lua:750–805`).

## What it must do

- [ ] Preserve literal `|cAARRGGBB` colors through shaping and wrapping. The original item and money logs must show actor and age colors; the withdrawal verb must have its separate color.
- [ ] **INFERRED (R88h145):** `|r` closes an inline color span. The underlying line color and all existing line/frame fade controls remain separate; stored messages and their color IDs do not change. The inline alpha multiplies the base paint alpha in the simulator; native alpha order is **UNKNOWN**.
- [ ] Hyperlinks and grammar escapes preserve their visible text; paint spans do not add width or change line alignment.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-render/src/wow_markup.rs` — visible text and color changes from one markup scan.
- `src/render/glyph/text_emit.rs` — cached shaping and colored glyph emission.
- `src/iced_app/message_frame_render.rs` — line color and fade for the shared renderer.

## Tests asserting this spec

- `tests/guild_bank_message_colors.rs` — original Guild Bank item and money logs with distinct actions and actors.

## Out of scope

Named color lookup, embedded texture rendering in these messages, and native pixel equivalence.
