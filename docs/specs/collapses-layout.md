# collapsesLayout

A region with `collapsesLayout="true"` (XML) or `SetCollapsesLayout(true)` gives up its
place in the layout while it is not visible: the regions anchored to it move to the place
that it is anchored to. Code: `crates/sim-base/src/widget/registry/collapse.rs`. Evidence: clean-room
answer 634, VERIFIED for Retail, Forever and Mists; INFERRED for the other clients. Stock
Wrath files do not use the flag.

## What it must do

- [ ] A region is collapsed when it has the flag and is not visible. A hidden ancestor
  counts, also when the region itself is shown.
- [ ] Point P of C is anchored to the collapsed region B: C uses the point P of B, with its
  target, relative point and offsets. The offsets of C do not count.
- [ ] The offsets of B use the effective scale of C.
- [ ] Each point of C resolves alone.
- [ ] While the new target is collapsed too, the step repeats with the same point P. It ends
  at a target that is not collapsed, or when a step leads back to B.
- [ ] When B has no point P, the anchor of C stays.
- [ ] INFERRED: a point of B without a relative region leads to the parent of B.
- [ ] The rectangle, size and points of B stay its own.
- [ ] C is valid when the target that B lends is valid, also when B itself is not.
- [ ] `Show`, `Hide`, a new parent and `SetCollapsesLayout` place the dependents again at the
  next layout or geometry read. `OnSizeChanged` of C runs only when its size changes.
- [ ] `GetPoint(index, true)` and `GetPointByName(name, true)` return the anchor that the
  layout uses. Without `true` they return the own anchor.
- [ ] Without a region that has the flag, the layout does no extra work per anchor.

## Test coverage

- `tests/methods_anchor/collapses_layout.rs`
- `tests/addon_list_scroll.rs`: the add-on list fills the place of its hidden performance
  header.
