# Console font height

VERIFIED (Retail and Forever): `Blizzard_Console.toc:5–10` selects the console XML and Lua on both game and glue screens. `ConsoleDocumentation.lua:83–89,111–119` declares the getter and setter; `Blizzard_Console.lua:7,140–142,176–188` supplies the stock default of 14 pixels, consumes the font-change notification and updates both visible font sizes.

INFERRED: the simulator retains the current height in Rust per environment. A changed positive finite height above two pixels produces `CONSOLE_FONT_SIZE_CHANGED`; unchanged values do not notify, because the original notification consumer writes the same size back. The edit box uses the supplied size and the message frame uses size minus two. The lower bound avoids an invalid message-frame size. Exact native clamps, invalid-input behavior and dispatch timing are UNKNOWN.

VERIFIED: the previous temporary Lua owned the height but did not notify the original console.

## How it works

- [Model and evidence](../wiki/systems/console-presentation.md)

## Tests asserting this spec

- `tests/console_presentation_consumer.rs`
