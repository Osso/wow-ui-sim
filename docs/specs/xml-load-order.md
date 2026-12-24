# XML load order

One rule for all client profiles.

Evidence: file order is VERIFIED for Forever, INFERRED for Retail and UNKNOWN for Mists (clean-room request 95). Era, Anniversary, Wrath and PTR have no own evidence.

## Requirements

- Each inherited template loads completely (its regions and child frames) before the next entry of the chain, and before the node itself.
- Within one node, `<Layers>`, `<Frames>` and `<ScrollChild>` load in file order, for XML files and for `CreateFrame` templates.
- A region publishes its parentKey before its own anchors and before the next region.
- A `CreateFrame` template creates the button texture slots of each chain entry after that entry's regions, child frames and child `OnLoad`.
- One ButtonText region is created with the first chain entry that declares one, from the innermost definition.
- A button texture slot publishes its declared name when it is created, so the ButtonText that follows can anchor to it.
- Animations and bar textures follow all chain entries.
- Draw order (simulator choice). VERIFIED for Retail and Forever: `NormalTexture` has the same sort key as an ARTWORK sublayer 0 region, and the client has no rule for slots first. VERIFIED for Retail: render state and texture handle break the tie, and list order decides only a full tie. The tie-break is UNKNOWN on Forever and Mists. The simulator does not model it and uses creation places: a button slot draws below the regions of its own template entry and above the regions of earlier entries. A new slot takes a creation place reserved before the entry's regions.
- A child `OnLoad` runs before the parent `OnLoad`.
- An anchor key without a target is counted in `deferred_anchor_keys` (or `anchor_parent_fallbacks` when a template anchors to the last object of its walk instead). The late lookup stays until every profile counts none; then the anchor is dropped as the client does.

## Known differences from the client

- A `CreateFrame` template creates all button texture slots of an entry before its ButtonText, so a ButtonText anchor also finds a slot declared after it. No vendor XML does this.
- `<Attributes>` apply before all sections.
- A `CreateFrame` chain applies animations after all entries, not per entry.
- `SetText` in a child `OnLoad` before the ButtonText exists creates a second FontString. No vendor code does this.
- In a `CreateFrame` template, child `OnLoad` handlers run after all sections of their template node, not after their own `<Frames>` section.
