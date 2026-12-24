# Markup stripping

The render and frame-dump paths strip WoW markup from text with `strip_wow_markup` in `crates/sim-render/src/lib.rs`; see the [rendering pipeline](../rendering-pipeline.md).

## What it must do

- [ ] Strip a named color escape through its colon without removing visible text. An unknown name stays ([colour markup](colour-markup.md)).
- [ ] Preserve hyperlink display text after a named color escape.
- [ ] For a named color escape without a colon, stop at the next escape. This is simulator recovery behavior; native behavior is unknown.
- [ ] Continue to strip classic eight-character color escapes.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-render/src/lib.rs` — render markup stripping.
- `src/dump/display.rs` — the same strip, with surrounding space trimmed.

## Tests asserting this spec

- `src/render/text.rs` — named and classic color cases.
- `src/dump/display.rs` — named color and hyperlink cases.

## Known gaps (current cycle)

- [ ] Verify the named-color cases on both producer versions.

## Out of scope

- Native behavior for malformed named escapes is not established.
- Color rendering parity is not established by text stripping.
