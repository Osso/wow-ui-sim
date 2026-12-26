# CVar registration

`RegisterCVar` and `C_CVar.RegisterCVar` register runtime defaults through `src/lua_api/globals/set_cvar_verb.rs`. See [Lua API architecture](../lua-api.md) for runtime context.

## What it must do

- [x] Preserve an explicit empty string as the default and current value of a previously unknown CVar, through global and namespace getters.
- [x] Keep omitted/nil defaults at the existing simulator value `"0"`, distinct from an explicit empty string.
- [x] Accept finite Lua numeric defaults through both registration surfaces as their decimal strings, including `0` and fractions, without changing stored overrides or first defaults. Numeric acceptance is inferred from Datamine's unchanged `C_CVar.RegisterCVar("debugTargetInfo", 0)` call, not native-verified semantics.
- [x] Reject non-finite numbers and unsupported types without registering a CVar; preserve typed/secret argument rejection.
- [x] Preserve the first registered default and existing overrides on re-registration.
- [ ] A name without a registration (all clients except Wrath, clean room 287): `C_CVar.SetCVar` and `GetCVarDefault` return no value, `GetCVar` and `GetCVarBool` return one nil. The write stores nothing, sends no `CVAR_UPDATE` and gives no error. The global functions are stock wrappers and give the same results. INFERRED from the API documentation: `SetCVarBitfield` returns no value and `GetCVarBitfield` one nil.
- [ ] A missing or non-string name is a usage error in `SetCVar`, `GetCVar`, `GetCVarBool` and `GetCVarDefault` (VERIFIED on Retail; INFERRED on the other clients and for the exact text).
- [ ] INFERRED: a value from an earlier session is not readable from Lua before `RegisterCVar` registers the name. Then it is the current value.
- [ ] `TTSUseCharacterSettings` is registered with the default `"1"`: the wowless captures leave it out by name (`data/cvars-info/provenance.json`).
- Wrath keeps its results for an unregistered name (native behavior UNKNOWN). Host code can store a value for any name.
- Known gap: natively, `SetCVar` also returns nothing for read-only and secure CVars. The simulator accepts these writes.
- [x] Let ClassicCastBarForever's empty-value filtering retain its scale default `1`; continue accepting a stored nonempty scale `1.25`.

Cached Forever `CVarDocumentation.lua` declares a nullable string `value`. Wowless `wowless/modules/cvars.lua` retains the supplied value, including an empty string. These support the distinction but are not native-client probe evidence. Omitted/nil `"0"` and re-registration behavior remain existing simulator policy, not claims derived from Wowless.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/set_cvar_verb.rs`: shared global/namespace registration and name validation.
- `src/cvars.rs`: runtime defaults, existing-value preservation and override storage; unchanged by this fix.

## Tests asserting this spec

`tests/set_cvar_global.rs`:

- `register_cvar_preserves_explicit_empty_default_lifecycle`: both registration surfaces, current/default reads, re-registration and overrides.
- `register_cvar_nil_default_retains_zero_policy` and existing `register_cvar_makes_unknown_cvar_visible_with_zero_default`: nil/omitted defaults.
- `register_cvar_accepts_finite_numeric_defaults_from_both_surfaces`, `register_cvar_numeric_default_preserves_existing_override_and_first_default`, and `register_cvar_rejects_nonfinite_and_unsupported_defaults`: numeric/string conversion and rejected values.
- `empty_cvar_registration_preserves_classic_castbar_scale_default`: fresh unknown CVar through the addon's read/register/filter/scale-selection sequence and strict frame scale setter.

Numeric-default proof: `/tmp/forever-addon-audit/register-cvar-numeric-red/ledger.json` and `/tmp/forever-addon-audit/register-cvar-numeric-green/ledger.json` (RED: two expected failures; GREEN: 18/18), independently audited in `/tmp/forever-addon-audit/verify-datamine-catalog-ledger.json`. Existing empty-default development proof: `/tmp/forever-addon-audit/empty-cvar-development-ledger.json`. Frozen pre-fix runtime fails both empty-default regressions and passes nil-default preservation. At `d1e2487f6`, grouped `set_cvar_global` tests pass 15/15, including all three new tests. Independent verification passes the matching target, `cargo fmt --check`, and default `cargo check --offline`: `/tmp/forever-addon-audit/verify-empty-cvar-ledger.json`. The unchanged cached ClassicCastBarForever `8909724` clean-starts in isolated data, while its no-addons control returns `[]`: `/tmp/forever-addon-runtime/classic-empty-startup-eqn0uw2u/ledger.json` and `/tmp/forever-addon-runtime/empty-cvar-control-ci9ls5w9/ledger.json`.

## Known gaps (current cycle)

- [ ] Confirm numeric registration and the separate console catalog against unchanged Datamine root startup. The prior 863-member `[]` observation is a false negative: diagnostic trace recovered and discarded `__Datamine_45253` after `Missing FileName or FilePath` (`/tmp/forever-addon-runtime/datamine-recovery-trace-2do7026r/stderr`).
- [ ] Settings/persistence, native-client parity and full-addon acceptance remain unverified. The real `/dm ui` attempt exposes nil SearchMode/EnumUtil input and ModelScene errors.

## Out of scope

Native-client parity, new persistence rules, namespace relocation and scale-validation changes. No addon/vendor modification; full ClassicCastBar compatibility requires separate runtime evidence.
