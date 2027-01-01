# Secure references

`StoreSecureReference(name, frame)` and the XML attribute `secureReferenceKey` give native group finder code the edit boxes of the stock frames. Lua cannot read or write the text of these boxes, so the client does it.

## What it must do

- [x] A name is a string or a number. Another value raises `Usage: StoreSecureReference("name", obj)`. VERIFIED (Retail, Forever, Mists; answer 656, Q15).
- [x] The name and the frame go into a private table of the client, not into a Lua global. VERIFIED, as above.
- [x] The first frame of a name stays. VERIFIED, as above. A reload of the UI empties the table (INFERRED).
- [x] The attribute stores the box in the same table, when the frame is created (INFERRED). The attribute of the frame wins over that of its template.
- [x] `C_LFGList` reads and writes the text of `LFGListCreationName`, `LFGListCreationDescription`, `LFGListCreationVoiceChat`, `LFGListingComment`, `LFGListApplicationDescription` and `LFGListSearchBox` through the table.
- [x] Wrath has no `StoreSecureReference`.

## Known gaps

- [ ] UNKNOWN: the native result for a second argument that is not a frame. The simulator stores nothing and raises no error.

## Implementation inventory

- `src/lua_api/globals/real/secure_references.rs` — the table and the function.
- `crates/sim-frames/src/lua_api/globals/template/direct/editbox.rs` — the attribute.
- `src/c_api/c_lfg_list_creation.rs`, `src/c_api/c_lfg_list_search.rs` — the readers.

## Tests asserting this spec

- `tests/admin_pvp_guild_api.rs::store_secure_reference_publishes_no_global_and_rejects_a_bad_name`
- `tests/lfg_listing_requirements.rs` — the stock creation fields of Retail and Forever.
