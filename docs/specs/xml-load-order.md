# XML load order

One rule for all client profiles.

Evidence: file order is VERIFIED for Forever, INFERRED for Retail and UNKNOWN for Mists (clean-room request 95). Era, Anniversary, Wrath and PTR have no own evidence.

## Requirements

- Each inherited template loads completely (its regions and child frames) before the next entry of the chain, and before the node itself.
- Within one node, `<Layers>`, `<Frames>` and `<ScrollChild>` load in file order, for XML files and for `CreateFrame` templates.
- A region publishes its parentKey before its own anchors and before the next region.
- A `CreateFrame` template creates the button texture slots of each chain entry after that entry's regions, child frames and child `OnLoad`.
- One ButtonText region is created with the first chain entry that declares one, from the innermost definition.
- Animations and bar textures follow all chain entries.
- Draw order (INFERRED; native order for equal layer and sublayer is open, clean-room request 98): a button slot draws below the regions of its own template entry and above the regions of earlier entries. A new slot takes a creation place reserved before the entry's regions.
- A child `OnLoad` runs before the parent `OnLoad`.
- An anchor key without a target is counted in `deferred_anchor_keys` (or `anchor_parent_fallbacks` when a template anchors to the parent instead). The late lookup stays until every profile counts none; then the anchor is dropped as the client does.

## Known differences from the client

- `<Attributes>` apply before all sections.
- A `CreateFrame` chain applies animations after all entries, not per entry.
- `SetText` in a child `OnLoad` before the ButtonText exists creates a second FontString. No vendor code does this.
- In a `CreateFrame` template, child `OnLoad` handlers run after all sections of their template node, not after their own `<Frames>` section.
