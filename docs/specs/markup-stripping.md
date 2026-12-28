# Markup stripping

The render and frame-dump paths strip WoW markup from text with `strip_wow_markup` in `crates/sim-render/src/lib.rs`; see the [rendering pipeline](../rendering-pipeline.md).

## What it must do

- [ ] Strip a named color escape through its colon without removing visible text. An unknown name stays ([colour markup](colour-markup.md)).
- [ ] Preserve hyperlink display text after a named color escape.
- [ ] For a named color escape without a colon, stop at the next escape. This is simulator recovery behavior; native behavior is unknown.
- [ ] Continue to strip classic eight-character color escapes.

### Clipboard

`CopyToClipboard(text, true)` has its own rule (clean-room 426, **VERIFIED** on Retail, PTR, Forever and Mists; **INFERRED** on Era, Anniversary and Wrath):

- [ ] Remove `|cAARRGGBB`, `|cnNAME:`, `|r`, `|T..|t`, and the data of a link; the shown text of the link stays.
- [ ] Turn `|n`, CR and CRLF into one LF, and `||` into `|`.
- [ ] Keep `|A..|a`, `|K..|k`, `|W..|w`, `|4`, and unknown or incomplete codes.
- [ ] Without `true` as the second argument, copy the text as it is.
- [ ] A `|cnNAME:` with an unknown name is removed, and `|C`, `|N` and `|R` read as small letters. **INFERRED**.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-render/src/lib.rs` — render markup stripping.
- `crates/sim-render/src/clipboard_markup.rs` — the clipboard rule.
- `src/dump/display.rs` — the same strip, with surrounding space trimmed.

## Tests asserting this spec

- `src/render/text.rs` — named and classic color cases.
- `src/dump/display.rs` — named color and hyperlink cases.
- `tests/copy_to_clipboard.rs` — the clipboard rule.

## Known gaps (current cycle)

- [ ] Verify the named-color cases on both producer versions.

## Out of scope

- Native behavior for malformed named escapes is not established.
- Color rendering parity is not established by text stripping.
