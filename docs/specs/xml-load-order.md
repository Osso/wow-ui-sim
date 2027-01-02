# XML load order

One rule for all client profiles.

Evidence: file order is VERIFIED for Forever, INFERRED for Retail and UNKNOWN for Mists (clean-room request 95). Era, Anniversary, Wrath and PTR have no own evidence.

## Requirements

- Each inherited template loads completely (its regions and child frames) before the next entry of the chain, and before the node itself.
- Within one node, `<Layers>`, `<Frames>` and `<ScrollChild>` load in file order, for XML files and for `CreateFrame` templates.
- An unnamed frame keeps the keys and arrays of its regions and child frames. Only an explicit assignment such as `self:GetParent().creature = self.creature` publishes that field on the ancestor.
- [ ] A mixin name that gives no table is skipped with the level-1 warning `<object>: Has bad mixin: <name>`; later mixins are copied. An object without a name has its object type there. One warning for each occurrence on each object: frames, textures, font strings, animation groups and animations, from XML and from a runtime template (clean-room answer 698: VERIFIED Retail and Forever). Not modeled: the second warning of an XML animation, and the `file:line` prefix.
- A region publishes its parentKey before its own anchors and before the next region.
- A `CreateFrame` template creates the button texture slots of each chain entry after that entry's regions, child frames and child `OnLoad`.
- One ButtonText region is created with the first chain entry that declares one, from the innermost definition.
- A button texture slot publishes its declared name when it is created, so the ButtonText that follows can anchor to it.
- Animations, bar and thumb textures follow all chain entries.
- One `<BarTexture>`, `<ThumbTexture>` or button state texture element makes one texture. An inherited one is made with the template chain; the frame itself adds only its own element. The texture of the last element is in the slot; the earlier ones are hidden children (clean-room answer 449: VERIFIED for `ThumbTexture` and `NormalTexture` on Retail, Forever and Mists, INFERRED for PTR and the other state textures; Era, Anniversary and Wrath are an assumption).
- The textures of a chain entry get their image and points with that entry, after its ButtonText.
- Draw order (simulator choice). VERIFIED for Retail and Forever: `NormalTexture` has the same sort key as an ARTWORK sublayer 0 region, and the client has no rule for slots first. VERIFIED for Retail: render state and texture handle break the tie, and list order decides only a full tie. The tie-break is UNKNOWN on Forever and Mists. The simulator does not model it and uses creation places: a button slot draws below the regions of its own template entry and above the regions of earlier entries. A new slot takes a creation place reserved before the entry's regions. A texture that replaces the one of an earlier element takes its place.
- Each declaration of a frame parentArray appends once, even when a previous level names the same array. Appending a frame leaves all earlier entries intact, including repeated regions.
- The parentKey and parentArray of every node of the chain and of the element stay on the parent (clean-room answer 475 Q2). That is the real parent of the object: with a `parent` attribute the enclosing frame gets nothing. A frame without a parent gives them to no object, also not to UIParent, without an extra error (clean-room answer 477 Q1: VERIFIED on Retail, Forever and Mists, INFERRED for the other clients).
- A child `OnLoad` runs before the parent `OnLoad`.
- The `text` of a FontString is set once, before its own `OnLoad`; a text that the `OnLoad` sets stays (clean-room answer 475 Q3).
- An inherited `OnLoad` or `OnShow` runs for an XML frame from each `<Scripts>` block of the template, not only from the first.
- An XML anchor finds its target once, when the loader processes it. VERIFIED for Retail (clean-room request 176), INFERRED for the other clients:
  - `relativeKey`: a missing last part gives the last object that resolved. A part names the object in the Lua field. INFERRED: a button slot of the same name (`NormalTexture`) counts only when the field holds no object. A key that resolves to nothing drops the anchor with the level-1 warning `<object>: Couldn't find relative key: <key>`.
  - `relativeTo`: `$parent` is expanded, then the global name must exist. If not, the anchor is dropped with `<object>: Couldn't find relative frame: <attribute as written>`.
  - An unnamed object is `Unknown` in the warning. A target that the file creates later does not change the anchor.
- The anchors of every node of the chain stay, base first and the element last; a later node replaces only the same point. `setAllPoints="true"` on a node first removes all earlier points, and a node that also has `<Anchors>` ignores it (clean-room answer 475 Q1: VERIFIED on Retail, Forever and Mists, INFERRED for the other clients and for `CreateFrame`).
- The points of a template (`setAllPoints` and anchors) are applied once to each frame, thus an anchor without a target warns once. The template chain applies them; for a frame that the loader makes, and its template children, the step after the chain does.
- The template chain makes the animation groups, button textures, thumb and color textures and cooldown values of the templates once. The step after the chain applies only those of the frame itself, so a change by the `OnLoad` of a child of the frame stays.
- `parent` of a frame: its own attribute wins. Without one, its templates are searched from left to right, each before its own templates, and the first one found wins. It replaces the enclosing frame of a child element, also of a template child. A name without a frame gives the error `Couldn't find frame parent` and a frame without a parent. The `parent` also gives the `$parent` text of the name (clean-room answer 475 Q4: VERIFIED on Retail, Forever and Mists; the name rule is INFERRED on Forever and Mists).
- One text replaces `$parent` in the name of a frame and in the `relativeTo` of its anchors. The code that names the frame hands the text to the anchor code.
- String targets of `SetPoint` calls from Lua have [their own rule](string-anchor-targets.md).

## Known differences from the client

- A `CreateFrame` template creates all button texture slots of an entry before its ButtonText, so a ButtonText anchor also finds a slot declared after it. No vendor XML does this.
- `<Attributes>` apply before all sections.
- A `CreateFrame` chain applies animations after all entries, not per entry.
- `SetText` in a child `OnLoad` before the ButtonText exists creates a second FontString. No vendor code does this.
- In a `CreateFrame` template, child `OnLoad` handlers run after all sections of their template node, not after their own `<Frames>` section.

A global name that starts with an ancestor name does not create a field on that non-direct ancestor.
