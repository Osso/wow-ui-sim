# Taint of table fields

Frames, `Mixin` and views tag table fields as any table does. Evidence: clean-room requests 89 and 79. See also [script taint source](script-taint-source.md) and [issecurevariable](issecurevariable.md).

The client copies the tag of the stored value into the slot. The simulator has no value tags: it tags the slot at the store with the source that runs the store.

## What it must do

- [ ] A frame has no store behaviour of its own: a new field takes the tag of the same store into a plain table. VERIFIED on PTR and Mists that the frame metatable has no `__newindex`; INFERRED on Retail; INFERRED on the other clients.
- [ ] A store of a tagged value tags the slot, for a new and an existing key. VERIFIED for `rawset` on Retail, PTR, Mists and Forever.
- [ ] A tainted store tags the slot, also for a new key, an overwrite, a nil write and `rawset`: INFERRED, the value that the writer makes has its source. For a literal constant such as `frame.k = 1` the tag of the value is UNKNOWN (request 89, Q3).
- [ ] A store of a value without a tag clears the tag of the slot. VERIFIED for `rawset` on Retail, PTR and Mists; INFERRED on the other clients.
- [ ] A Lua function without its own tag has the source of its caller, so its stores are tagged as those of the caller. INFERRED from answer 81.
- [ ] A read of a tagged slot taints the reader. After the return, the caller has this taint too, when neither function has a tag of its own. It ends where native code restores the source: a script, timer, event callback, file, `securecall` and its relatives. INFERRED on Retail, PTR, Forever and Mists (answer 593); UNKNOWN on the other clients.
- [ ] `Mixin` and `CreateFromMixins` write with `rawset` under the source of the caller; a tagged source field spreads its tag to the later fields. VERIFIED loop on PTR and Mists, INFERRED on Retail (the listing is not stored); the spread is INFERRED, as is all of this on the other clients.
- [ ] A named forbidden view stores into its frame: `issecurevariable` gives the same answer for the view and for `GetObjectTable()`. INFERRED on Retail and PTR; UNKNOWN on Forever. Mists has one table and no `GetObjectTable` (VERIFIED).
- [ ] The stores of the XML loader (parentKey, KeyValues, mixins, animation keys) take the source of the load: the addon for addon XML, the declaration source for a template. INFERRED.
- [ ] `hooksecurefunc` keeps the tag of the key that it replaces, on the frame for a named view. UNKNOWN: no clean-room evidence.
- [ ] A button, bar, thumb, color-select or ButtonText slot that a template declares takes the source of that declaration, also when an addon creates the frame or inherits the template in XML. VERIFIED that the client switches the source around a template load (request 80); the slots are INFERRED.
- [ ] A mixin that a region template declares does not take the source of the code that instantiates the region; a tagged field of the mixin spreads its tag. INFERRED.
- [ ] Simulator code does not tag a slot that the client writes in C or from Blizzard XML.

## Tests asserting this spec

- `tests/frame_field_taint.rs` — frame fields, `rawset`, clearing, readers, `Mixin`, addon XML, templates, hooks.
- `tests/frame_field_taint_full_ui.rs` — a secure UI start keeps Blizzard frame fields secure; the error window entry of an addon error has the addon taint.
- `tests/wowless_sync.rs` — named forbidden view.

## Known gaps

- [ ] UNKNOWN: whether the own tag of a called function stays with a caller without a tag, and the taint after an error that `pcall` caught. The simulator gives the caller its former taint.
- [ ] No value tags: a tainted value that a function returns to secure code is stored without a tag. The client keeps the tag.
- [ ] A read of a tagged slot whose value is nil does not taint the reader.
- [ ] A read through a named forbidden view does not taint the reader.
- [ ] Table constructors with positional items, `table.insert` and `table.remove` do not tag or move tags.
- [ ] `parentArray` stores (also the array that the loader creates) and `SetParentKey` do not tag. Raw Rust stores never clear an old tag.
- [ ] `KeyValues` of a region template take the source of the code that instantiates the region.
- [ ] `Mixin` with two tagged sources gives the later fields the first name; the client copies the tag of each value.
