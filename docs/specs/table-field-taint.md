# Taint of table fields

Frames, `Mixin` and views tag table fields as any table does. Evidence: clean-room requests 89 and 79. See also [script taint source](script-taint-source.md) and [issecurevariable](issecurevariable.md).

The client copies the tag of the stored value into the slot. The simulator has no value tags: it tags the slot at the store with the source that runs the store.

## What it must do

- [ ] A frame has no store behaviour of its own: a new field takes the tag of the same store into a plain table. VERIFIED on PTR and Mists that the frame metatable has no `__newindex`; INFERRED on Retail; INFERRED on the other clients.
- [ ] A store of a tagged value tags the slot, for a new and an existing key. VERIFIED for `rawset` on Retail, PTR, Mists and Forever.
- [ ] A tainted store tags the slot, also for a new key, an overwrite, a nil write and `rawset`: INFERRED, the value that the writer makes has its source. For a literal constant such as `frame.k = 1` the tag of the value is UNKNOWN (request 89, Q3).
- [ ] A store of a value without a tag clears the tag of the slot. VERIFIED for `rawset` on Retail, PTR and Mists; INFERRED on the other clients.
- [ ] A read of a tagged slot taints the reader.
- [ ] `Mixin` and `CreateFromMixins` write with `rawset` under the source of the caller; a tagged source field spreads its tag to the later fields. VERIFIED loop on Retail, PTR and Mists; the spread is INFERRED, as is all of this on the other clients.
- [ ] A named forbidden view stores into its frame: `issecurevariable` gives the same answer for the view and for `GetObjectTable()`. INFERRED on Retail and PTR; UNKNOWN on Forever. Mists has one table and no `GetObjectTable` (VERIFIED).
- [ ] The stores of the XML loader (parentKey, KeyValues, mixins, animation keys) take the source of the load: the addon for addon XML, the declaration source for a template. INFERRED.
- [ ] `hooksecurefunc` keeps the tag of the key that it replaces.
- [ ] Simulator code does not tag a slot that the client writes in C or from Blizzard XML.

## Tests asserting this spec

- `tests/frame_field_taint.rs` — frame fields, `rawset`, clearing, readers, `Mixin`, addon XML, templates, hooks.
- `tests/frame_field_taint_full_ui.rs` — a secure UI start keeps Blizzard frame fields secure.
- `tests/wowless_sync.rs` — named forbidden view.

## Known gaps

- [ ] A Lua function without its own tag, called by tainted code, stores without a tag by normal assignment (also with a new frame field). The client tags it. `rawset` and `Mixin` tag it. Such a store does not clear an old tag.
- [ ] No value tags: a tainted value that a function returns to secure code is stored without a tag. The client keeps the tag.
- [ ] A read of a tagged slot whose value is nil does not taint the reader.
- [ ] A read through a named forbidden view does not taint the reader.
- [ ] Table constructors with positional items, `table.insert` and `table.remove` do not tag or move tags.
