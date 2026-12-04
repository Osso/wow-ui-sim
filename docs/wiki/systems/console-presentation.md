# Console presentation

VERIFIED: Retail and Forever select the Blizzard developer console in both screens. The original consumer reads `ConsoleGetFontHeight` on font-size notification and writes the same value back while applying it to the edit box and message history. The message consumer uses `ConsoleGetColorFromType` for new and replayed messages.

INFERRED: `globals/real/console_presentation.rs` owns the console size and supplied per-type RGB colors in Rust. A change to the height emits a notification only when the stored value differs, avoiding recursion. A supplied color change refreshes the original history. The prior stock white is retained as the unsupplied scenario, not native palette evidence.

## Sources

- [Console font height](../../specs/console-font-height.md)
- [Console message colors](../../specs/console-message-colors.md)
