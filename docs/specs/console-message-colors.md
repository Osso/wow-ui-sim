# Console message colors

VERIFIED: Retail and Forever `Blizzard_Console.toc:5–10` select the original developer console. `ConsoleDocumentation.lua:68–80` declares a non-nil `ColorMixin` result for a console color type; `Blizzard_Console.lua:137–159,191–200` uses the selected color for new and refreshed message history. The previous temporary Lua returned white for every type.

INFERRED: `A_Admin.SetConsoleColor(colorType, red, green, blue)` supplies independent RGB observations in the unit interval to the Rust console state. `ConsoleGetColorFromType` returns a new color for the supplied type. The stock unsupplied scenario remains white (existing simulator default, not native color evidence). Updates publish `CONSOLE_COLORS_CHANGED` so the original console can recolor its history. Existing Lua fallback definitions are removed.

UNKNOWN: native palette, invalid enum behavior, color customization source, and notification timing.

## How it works

- [Model and evidence](../wiki/systems/console-presentation.md)

## Tests asserting this spec

- `tests/console_presentation_consumer.rs`
