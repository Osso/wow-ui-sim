# Mount journal lore

The original Mount Journal detail pane binds the second result of
`GetMountInfoExtraByID` to its Lore text and the third result to Source
text (Retail 70783 Mainline consumer; Forever Classic consumer at
`Blizzard_Collections/Classic/Blizzard_MountCollection.lua:368,392-393`,
selected by `Blizzard_Collections.toc` `[Family]\Blizzard_MountCollection.lua`).

## What it must do

- [x] VERIFIED (70783 consumer): result 2 is lore text, result 3 is source text. Supplied lore on a mount record reaches the pane; a mount without supplied lore publishes empty text in result 2. An unknown mount ID publishes zero values.
- [ ] UNKNOWN: live lore strings per mount. No Mount description catalog is committed in this tree; only host-supplied `lore_text` is published. Stored rows in retained evidence (Retail 70783 Mount 91/656 descriptions) are not seeded as defaults.

## Implementation inventory

- `src/lua_api/state_types/collections.rs` — `MountData.lore_text` (supplied input, empty by default).
- `src/lua_api/globals/font_strings_collection/mount_journal.rs` — `push_mount_extra` publishes lore in slot 2 and source in slot 3.
- `src/c_api/c_mount_spell_lookup.rs` — displayed-mount extra projects the same fields.

## Tests asserting this spec

- `tests/keep_models_81.rs` — selected Forever Mount Journal: supplied lore on mount 91 reaches the pane; mount 6 keeps empty lore; distinct sources preserved.

## Out of scope

Mount description catalog data, Retail mount tooltip lore lines, and any Forever lore text invention.
