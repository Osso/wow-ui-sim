# C_Texture.GetFilenameFromFileDataID

Status: implemented simulator model (bundled-listfile reverse lookup).
Authority: pinned declarations (`TextureUtilsDocumentation.lua` Retail and
Forever 91-104: `fileDataID: number` in, `filename: string` with
`Nilable = false` out, `SecretArguments = "AllowedWhenUntainted"`).
No decomp answer covers this getter. Per-type outcomes (missing/nil/table/
non-numeric/negative) are UNKNOWN (keepmodels85q3q4 answer:12); the
simulator publishes `""` for every non-usable argument.

## What it must do

- [x] A fileDataID present in the bundled listfile publishes its stored
      path verbatim (INFERRED path form: case and separators exactly as
      stored in `data/third-party/wow-listfile/wow-ui-sim-listfile.csv`).
- [x] An unknown, zero, negative, or non-numeric ID publishes the empty
      string `""`, never nil (INFERRED from the non-nilable declaration;
      the native unknown-ID result is UNKNOWN).
- [x] Retail, PTR and Forever reject a secret argument from tainted
      execution (`AllowedWhenUntainted` reader, shared with sibling
      getters). PTR declares the same policy at
      `TextureUtilsDocumentation.lua:91-104`.
- [x] Publication is every profile: the Rust getter registers with the
      atlas queries in `src/c_api/c_texture.rs`. It replaces the
      temporary nil-returning Lua default, which is deleted.

## Evidence labels

- Declaration shape (one number in, one non-nilable string out,
  AllowedWhenUntainted on Retail/PTR/Forever): VERIFIED from pinned docs.
- Bundled-subset coverage: INFERRED. IDs outside the bundled listfile
  resolve to `""` here even though native CASC data may know them;
  extending coverage is a listfile-data decision, not modeled here.
- Unknown-ID payload (`""` vs fallback name vs error): UNKNOWN. A batched
  decomp question is pending (keep-models-85 Q4).

## Implementation inventory

- `src/c_api/c_texture.rs` — `get_filename_from_file_data_id`,
  `file_data_id_argument`.
- `src/limited_listfile.rs` — `lookup_filename` (fdid → path reverse map).

## Tests asserting this spec

`tests/keep_models_85.rs`: `get_filename_from_file_data_id_resolves_bundled_paths`
— 136243 and 134400 resolve to their bundled paths; 999999999 publishes
the empty string.
