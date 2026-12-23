# File ID from path

`GetFileIDFromPath(filePath)` returns the file ID of an `Interface/` path. Reported missing in issue #89.

## What it must do

Evidence: `ClientDocumentation.lua` of each client, and the [Warcraft Wiki page](https://warcraft.wiki.gg/wiki/API:GetFileIDFromPath).

- [ ] VERIFIED (documentation): the function exists on Retail, PTR, Forever, Mists, Era and Anniversary, takes one `cstring` and returns one non-nil number. INFERRED: Wrath does not have it, because it was added in 7.0.3.
- [ ] `Interface/Icons/INV_Misc_QuestionMark` returns 134400, and `Interface/Icons/Temp` returns 136235 (wiki example). Letter case and the slash direction do not matter.
- [ ] INFERRED: the exact path is looked up first, then the path with `.blp` added, then the `.blp` file in place of a `.tga` file. So `Interface/Icons/INV_Belt_57.tga` returns 323403, the ID of `inv_belt_57.tga.blp`. Other extensions are not replaced: `Interface/Minimap/MinimapArrow.m2` does not return the ID of `minimaparrow.blp`.
- [ ] INFERRED from the wiki: a path that is not in the catalog returns a negative temporary ID. It stays the same for the life of the simulator, and each path has its own ID. The native values are UNKNOWN.
- [ ] INFERRED from the 8.2.0 change: a game file outside `Interface/` does not return its catalog ID.
- [ ] INFERRED: a missing argument, or one that is not a string or number, raises the usage error.
- [ ] VERIFIED (documentation) on Retail, PTR and Forever: `SecretArguments = "AllowedWhenUntainted"`. No test covers this rule.

The catalog is the bundled listfile, so the result does not need a WoW install.

## Implementation inventory

- `src/lua_api/globals/real/file_ids.rs`: the function and the temporary IDs.
- `src/limited_listfile.rs`: `lookup_interface_path`.

## Tests asserting this spec

- `tests/file_id_from_path.rs`

## Known gaps

- [ ] The bundled listfile lacks 29,223 of the 176,492 `Interface/` files of the community listfile (16.6%; `.blp` textures 8.0%, icons 4.1%; copy of 2026-12-22). These paths return a temporary ID.
- [ ] Other functions, such as `SetTexture` and `C_UIFileAsset.GetFileID`, do not accept or return the temporary IDs.
