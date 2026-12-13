# C_Texture.GetFilenameFromFileDataID

Status: implemented simulator model (bundled-listfile reverse lookup).
Authority: pinned declarations (`TextureUtilsDocumentation.lua` Retail and
Forever 91-104: `fileDataID: number` in, `filename: string` with
`Nilable = false` out, `SecretArguments = "AllowedWhenUntainted"`).
VERIFIED (keepmodels85q3q4 answer:12): required-arg integer parse with
the usage string raises on parse error; per-type outcomes remain
UNKNOWN in the parser body.

## What it must do

- [x] A fileDataID present in the bundled listfile publishes its stored
      path verbatim (INFERRED path form: case and separators exactly as
      stored in `data/wow-ui-sim-listfile.csv`).
- [x] An unknown or zero integer ID publishes the empty string `""`,
      never nil (INFERRED from the non-nilable declaration; the native
      unknown-ID payload stays UNKNOWN, keepmodels85q3q4 answer:11).
      Missing, nil, and table arguments raise (VERIFIED required-arg
      parse, answer:12); negative/non-numeric scalar handling stays
      UNKNOWN (answer:12) and publishes `""` here.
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
- Unknown-ID payload (`""` vs fallback name vs error): UNKNOWN
  (keepmodels85q3q4 answer:11). Required-arg raise on missing/nil/table:
  VERIFIED flow (answer:12).

## Implementation inventory

- `src/c_api/c_texture.rs` — `get_filename_from_file_data_id`,
  `file_data_id_argument`.
- `src/limited_listfile.rs` — `lookup_filename` (fdid → path reverse map).

## Tests asserting this spec

`tests/keep_models_85.rs`: `get_filename_from_file_data_id_resolves_bundled_paths`
— 136243 and 134400 resolve to their bundled paths; 999999999 publishes
the empty string.
