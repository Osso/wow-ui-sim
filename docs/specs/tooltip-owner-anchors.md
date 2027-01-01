# Tooltip owner anchors

`GameTooltip:SetOwner(owner, anchor, xOffset, yOffset)` placement contract of
all clients. The point pairs, the default mode and the default displacements are
**VERIFIED** for Retail 70688, Forever 70707 and Mists 70631 (WM63 O17 §1, clean
room answer 652) and **INFERRED** for PTR, Era, Anniversary and Wrath. The
lifecycle half (clear, hide, reassignment) is a
[separate spec](tooltip-owner-lifecycle.md). Screen clamping is not modelled:
the native final rendered rectangle after clamping is UNKNOWN, so no anchor
equation here is a rendering claim.

## What it must do

### Anchor mode table

With a non-null owner, the tooltip point pins to the owner point. Displacements
are `xOffset` and `yOffset`.

- [x] `ANCHOR_LEFT` — tooltip `BOTTOMRIGHT` to owner `TOPLEFT`.
- [x] `ANCHOR_RIGHT` — tooltip `BOTTOMLEFT` to owner `TOPRIGHT`.
- [x] `ANCHOR_BOTTOMLEFT` — tooltip `TOPRIGHT` to owner `BOTTOMLEFT`.
- [x] `ANCHOR_BOTTOM` — tooltip `TOP` to owner `BOTTOM`.
- [x] `ANCHOR_BOTTOMRIGHT` — tooltip `TOPLEFT` to owner `BOTTOMRIGHT`.
- [x] `ANCHOR_TOPLEFT` — tooltip `BOTTOMLEFT` to owner `TOPLEFT`.
- [x] `ANCHOR_TOP` — tooltip `BOTTOM` to owner `TOP`.
- [x] `ANCHOR_TOPRIGHT` — tooltip `BOTTOMRIGHT` to owner `TOPRIGHT`.

An original consumer path asserts the same pair: `TotemButtonMixin:OnEnter`
passes `ANCHOR_BOTTOMRIGHT`.

### Displacements

- [x] Both default displacements are `0`; there is no added 20-unit
  displacement in any anchor mode.
- [x] Explicit zero displacements are stored as `0`, not as a sentinel for
  another displacement.

### Name parsing

- [x] An absent, empty or unrecognized anchor name selects `ANCHOR_LEFT`, and
  the request reports no invalid-anchor error.
- [x] The stored anchor type for such a request is `ANCHOR_LEFT`.

### `ANCHOR_NONE` and `ANCHOR_PRESERVE`

- [x] `ANCHOR_NONE` with a non-null owner installs no owner anchor; a
  re-anchor clears the existing points first.
- [x] `ANCHOR_PRESERVE` returns before clearing or installing points, so the
  existing points and stored displacements are unchanged.

### Cursor modes

Cursor modes anchor relative to the coordinate root's `BOTTOMLEFT`, not to the
owner.

- [x] `ANCHOR_CURSOR` uses tooltip `BOTTOM` and ignores the stored
  displacements.
- [x] `ANCHOR_CURSOR_LEFT` uses tooltip `BOTTOMRIGHT` and applies the stored
  displacements.
- [x] `ANCHOR_CURSOR_RIGHT` uses tooltip `BOTTOMLEFT` and applies the stored
  displacements.
- [x] The update path recomputes cursor placement for all three modes while the
  tooltip is visible.
- [x] With no known cursor position, a cursor mode installs no anchor.

### Profile scope

- [ ] The point pairs, the zero displacements and the name parsing are the same on each client.
- [x] Retail and Forever require an owner. A missing owner raises `Usage: <name>:SetOwner(region)` without changing the tooltip. An unnamed tooltip uses its type name.
- [x] Forever stores `ANCHOR_LEFT` when the owner is valid and the anchor is omitted or unrecognized. An unrecognized name does not report an error.
- `SetOwner` has no test of the screen edge and never takes another pair (VERIFIED, 652).
- The caller-specific error prefixes on Forever remain unknown. Clean-room item 41 verifies argument handling on Retail 70688 (`0x142848255`, `0x1428465e7`) and Forever 70707 (`0x14285d905`, `0x14285bc97`).

## How it works

- [Tooltip owner lifecycle investigation](../wiki/investigations/tooltip-owner-lifecycle.md)
- [Tooltip layout timing](tooltip-layout-timing.md)

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/owner.rs` — `SetOwner` /
  `SetAnchorType` argument parsing, mode defaulting, owner point pairs, cursor
  dispatch and `ANCHOR_NONE`/`ANCHOR_PRESERVE` handling.
- `crates/sim-base/src/lua_api/tooltip.rs` — `build_cursor_anchor`, the cursor-mode anchor
  relative to the coordinate root.
- `crates/sim-base/src/lua_api/state/cursor_tooltips.rs` — recomputes cursor anchors for
  visible cursor-mode tooltips when the mouse moves.

## Tests asserting this spec

- `tests/tooltip_owner_anchors.rs` — eight-mode point-pair table, zero
  displacements, absent/empty/unknown names, and the `TotemButtonMixin:OnEnter`
  original consumer. Optional Retail `tooltip_owner_r88n5_modes_are_preserved_on_loaded_game_tooltip`
  checks the full table, defaults, PRESERVE/NONE, and cursor offsets on the
  profile-selected global `GameTooltip`.
- `tests/tooltip_set_owner.rs` — `ANCHOR_NONE`, `ANCHOR_PRESERVE`, `RIGHT`
  offsets, omitted anchor mode, missing owner rejection, and cursor following with a known mouse position.
- `tests/tooltip_text_layout.rs` — unrecognized anchor defaults without a warning.
- `tests/tooltip_lifecycle_owner_lane.rs` — all three cursor modes with
  offsets, cursor movement, and the `GameTooltip_ShowSimpleTooltip`
  `ANCHOR_BOTTOMRIGHT` consumer.

## Known gaps (current cycle)

None for Retail/PTR anchor placement.

## Out of scope

- Screen clamping and final rendered-rectangle placement: WM63 O17 leaves the
  clamping movement UNKNOWN, so the simulator does not model it and no test
  asserts a clamped rectangle.
- Raw input-to-screen conversion, hidden-tooltip scheduling, owner-auto-hide,
  and callback re-entry.
