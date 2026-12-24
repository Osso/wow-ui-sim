# Protected frame state

Which frames are protected. [Protected-method combat lockdown](protected-method-coverage.md)
owns the list of restricted methods.

**VERIFIED** for Retail, Mists and Forever (clean-room 144 and 149); Wrath, Era,
Anniversary and PTR follow the same rules, **INFERRED**.

## What it must do

- [ ] `IsProtected()` returns two values: broad, explicit.
- [ ] A frame is broadly protected when it is explicitly protected, or when one of
      its children or a frame anchored to it is broadly protected. So protection
      reaches every ancestor and the whole `relativeTo` chain, mixed.
- [ ] Nothing passes from a parent to its children, or from an anchor target to
      the frames anchored to it.
- [ ] The result follows the current parents and anchors; it is not sticky.
- [ ] A restricted method runs when the frame is not protected, or the caller is
      secure, or there is no combat lockdown. `CanChangeProtectedState` has no
      exception for a secure caller.
- [ ] `ExecuteAttribute` has no lockdown gate.
- [ ] `SetPropagateMouseClicks` and `SetPropagateMouseMotion` refuse a tainted
      caller in lockdown on any frame.
- [ ] A refused setter changes nothing, returns no values and raises no error. It
      fires `ADDON_ACTION_BLOCKED(taint source, "Name:Method()")`. A refused
      `Show`, `Hide` or `SetShown` runs no `OnShow` or `OnHide`.

## How it works

`frame_blocks_protected_state` in
`src/lua_api/frame/methods/methods_helpers.rs` derives the result on demand from
the children and the anchor reverse index of one frame. No cache: a gate tests
taint and lockdown before it derives, and Blizzard Lua calls `IsProtected` only
in a few places (`SecureHandlers.lua` wrapped scripts in combat,
`RestrictedInfrastructure.lua`, the aura container).

## Tests asserting this spec

- `tests/protected_frame_enforcement.rs`
- unit tests in `methods_helpers.rs`
- `releasing_one_point_keeps_a_dependency_another_point_uses` in
  `src/widget/registry/tests.rs`

## Known gaps (current cycle)

- [ ] The blocked-action label of an unnamed object is UNKNOWN; it is `Method()`.
- [ ] `ExecuteAttribute` still runs a string body only on an explicitly protected
      frame. Native looks up a callable function.
- [ ] `IsAnchoringRestricted`, the classic secret aspect and `SimulateMouse*` read
      the explicit bit; native behavior is UNKNOWN.

## Out of scope

The explicit-only check of the `mouseover` unit ([spec](mouseover-unit.md)).
