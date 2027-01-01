# File ID from path

`GetFileIDFromPath(filePath)` returns the file ID of the texture at a path. Reported missing in issue #89.

## What it must do

Evidence: clean-room request 84 (Retail 12.1.5, Forever 1.60.1) and `ClientDocumentation.lua` of each client. The other clients follow the same rules (INFERRED).

- [ ] VERIFIED (documentation): the function exists on Retail, PTR, Forever, Mists, Era and Anniversary, and takes one `cstring`. INFERRED: Wrath does not have it, because it was added in 7.0.3.
- [ ] VERIFIED on Retail and Forever: `.blp` replaces the last extension, or is added when there is none. Then there is one lookup. The exact path is not tried. Letter case and the slash direction do not matter.
- [ ] INFERRED values: `Interface/Icons/INV_Misc_QuestionMark` returns 134400, `Interface/Icons/INV_Belt_57.tga` 323402, `Interface/Icons/INV_Belt_57.tga.blp` 323403, and `Interface/Minimap/MinimapArrow.m2` 136431.
- [ ] An unknown path returns one nil. VERIFIED on Retail 70688 (request 86): the function only looks the path up and registers nothing. INFERRED: a missing path thus gives nil, although the documentation says `Nilable = false`. An empty string becomes `.blp` (VERIFIED) and gives nil too (INFERRED).
- [ ] INFERRED native rule, not modeled: a path that something else registered before under the same key returns that ID, which can be negative. This can explain the negative IDs in the [Warcraft Wiki examples](https://warcraft.wiki.gg/wiki/API:GetFileIDFromPath). UNKNOWN: whether `SetTexture` or the load of an addon registers a path.
- [ ] The key has ASCII capital letters and `\` for `/` (VERIFIED). A leading `/`, `./` or `//` stays in the key (INFERRED), so such a path is another path.
- [ ] INFERRED: a missing argument, nil, a boolean or a table raises `bad argument #1 to 'GetFileIDFromPath' (Usage: local fileID = GetFileIDFromPath(filePath))`. The text is INFERRED on Retail (request 84, correction). Lua takes the name from the call, so `pcall(GetFileIDFromPath)` gives `'?'`, as in captured Retail errors of other functions.
- [ ] VERIFIED (documentation) on Retail, PTR and Forever: `SecretArguments = "AllowedWhenUntainted"`. No test covers this rule.

The catalog is the bundled listfile, so the result does not need a WoW install.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/file_ids.rs`: the function.
- `src/limited_listfile.rs`: `lookup_as_blp`.

## Tests asserting this spec

- `tests/file_id_from_path.rs`

## Known gaps

- [ ] The bundled listfile lacks 12,355 of the 153,884 `Interface/` `.blp` files of the community listfile (8.0%; icons 1,405 of 33,898, 4.1%; copy of 2026-12-22). These paths return nil, but a real client that has the file returns its ID.
- [ ] IDs that the client gives to registered paths at run time are not modeled.
