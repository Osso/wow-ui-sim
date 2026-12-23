# XML load order

One rule for all client profiles.

Evidence: file order is VERIFIED for Forever, INFERRED for Retail and UNKNOWN for Mists (clean-room request 95). Era, Anniversary, Wrath and PTR have no own evidence.

## Requirements

- Each inherited template loads completely (its regions and child frames) before the next entry of the chain, and before the node itself.
- Within one node, `<Layers>`, `<Frames>` and `<ScrollChild>` load in file order, for XML files and for `CreateFrame` templates.
- A region publishes its parentKey before its own anchors and before the next region.
- A `CreateFrame` template creates button texture slots, ButtonText, animations and bar textures after all regions and child frames, child `OnLoad` included.
- A child `OnLoad` runs before the parent `OnLoad`.
- An anchor key without a target is counted in `deferred_anchor_keys` (or `anchor_parent_fallbacks` when a template anchors to the parent instead). The late lookup stays until every profile counts none; then the anchor is dropped as the client does.

## Known differences from the client

- `<Attributes>` apply before all sections.
- An XML instance that inherits a button template gets the template's button parts before its own sections.
- In a `CreateFrame` template, child `OnLoad` handlers run after all sections of their template node, not after their own `<Frames>` section.
