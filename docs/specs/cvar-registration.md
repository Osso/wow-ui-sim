# CVar registration

`RegisterCVar` and `C_CVar.RegisterCVar` register runtime defaults through `src/lua_api/globals/set_cvar_verb.rs`. See [Lua API architecture](../lua-api.md) for runtime context.

## What it must do

- [x] Preserve an explicit empty string as the default and current value of a previously unknown CVar, through global and namespace getters.
- [x] An omitted or nil value is `"0"` (VERIFIED, clean room 318), distinct from an explicit empty string.
- [x] Accept finite Lua numeric defaults through both registration surfaces as their decimal strings, including `0` and fractions, without changing stored overrides or first defaults. Numeric acceptance is inferred from Datamine's unchanged `C_CVar.RegisterCVar("debugTargetInfo", 0)` call, not native-verified semantics.
- [x] Reject non-finite numbers and unsupported types without registering a CVar; preserve typed/secret argument rejection.
- [ ] `RegisterCVar` changes nothing for a CVar of the client. Re-registration keeps the current value and a default that is set. INFERRED: a third registration does not replace the default.
- [ ] A name without a registration (all clients except Wrath, clean room 287): `C_CVar.SetCVar` and `GetCVarDefault` return no value, `GetCVar` and `GetCVarBool` return one nil. The write stores nothing, sends no `CVAR_UPDATE` and gives no error. The global functions are stock wrappers and give the same results. INFERRED from the API documentation: `SetCVarBitfield` returns no value and `GetCVarBitfield` one nil.
- [ ] A write sends `CVAR_UPDATE` only when the text of the value differs (VERIFIED on Retail, INFERRED on the other clients; clean-room answer 413). Its first argument is the registered name, not the spelling of the caller (VERIFIED on Mists, INFERRED on the other clients; answer 515). The captures give only lower-case names: for a CVar whose spelling is not known from another source, the event carries the spelling of the caller, which is that of the stock code.
- [ ] `SetCVar(name, value, scriptCVar)` on Mists (VERIFIED, answer 515), Era and Anniversary (INFERRED): an accepted write then sends `CVAR_UPDATE(scriptCVar, value)`, also for an unchanged value. The other clients ignore the argument.
- [ ] A missing or non-string name is a usage error in `SetCVar`, `GetCVar`, `GetCVarBool` and `GetCVarDefault` (VERIFIED on Retail; INFERRED on the other clients and for the exact text).
- [ ] A stored value of a name without a registration is hidden: no reader and no name list shows it, and a write does not change it. Names are not case-sensitive. After `RegisterCVar` it is the current value, and the argument is the default (VERIFIED on Retail and Mists, clean room 318).
- [ ] The first registration of a name without a stored value gives the current value and an empty default: `GetCVarDefault` returns one nil. The second registration fills the default (VERIFIED, clean room 318). Wrath: the first registration fills it.
- [ ] `ConsoleGetAllCommands` and `CVAR_UPDATE` give the client spelling of a CVar. The captures have lower-case names, so `data/third-party/wowless/cvars-info/spellings.txt` (`tools/gen_cvar_spellings.py`) takes it from the patch pages and the stock Lua files. Some names, such as `maxlightcount`, have no source and stay in lower case. Test: `tests/console_commands.rs::a_captured_cvar_has_the_spelling_of_the_client`.
- [ ] A hidden value stays in the file when another CVar is saved.
- [ ] The next save omits the value of a CVar that Lua registered in the session, also after `SetCVar` (VERIFIED, clean room 318). An addon that needs the value keeps it in its SavedVariables. Wrath keeps the value in the file (native behavior UNKNOWN).
- [ ] All clients of the simulator share one file. A CVar that is built-in for another client keeps the value that the file had before the registration, not the value of the session. `crates/sim-data-profile/data/project/cvar_names.rs` has the names of all clients (`tools/gen_cvar_profiles.py`).
- [ ] The value of a built-in CVar is saved, also when Lua registers the same name: `RegisterCVar` does not change a built-in CVar. This includes the names that only the simulator has (`crates/sim-base/src/cvars.yaml` and the client blocks of `crates/sim-base/src/cvars.rs`). No code of the simulator registers a CVar from Lua.
- [ ] A CVar is registered when it is built-in for the client or registered from Lua. The simulator has no list of names that Lua cannot register: a name that a patch removed can be registered again.
- [ ] `TTSUseCharacterSettings` is registered with the default `"1"`: the wowless captures leave it out by name (`data/third-party/wowless/cvars-info/provenance.json`).
- Wrath keeps its results for an unregistered name (native behavior UNKNOWN). Host code follows the same rule as Lua. Exception: the login settings of `glue_state/account.rs` read and write a stored value without a registration ([glue state](glue-state-r88ad.md)).
- `SetCVar` also returns nothing for a read-only CVar, and in combat for a secure one ([rule](protected-globals.md)).
- [x] Let ClassicCastBarForever's empty-value filtering retain its scale default `1`; continue accepting a stored nonempty scale `1.25`.

Cached Forever `CVarDocumentation.lua` declares a nullable string `value`. Wowless `wowless/modules/cvars.lua` retains the supplied value, including an empty string. These support the distinction but are not native-client probe evidence. These sources say nothing about an omitted value; clean room 318 does.

## How it works

- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/set_cvar_verb.rs`: shared global/namespace registration and name validation.
- `crates/sim-base/src/cvars.rs`: `LuaRegistration` (first name, first value, default), the test for a hidden name, and the stored values.

## Tests asserting this spec

`tests/set_cvar_global.rs`:

- `register_cvar_preserves_explicit_empty_default_lifecycle`: both registration surfaces, current/default reads, re-registration and overrides.
- `register_cvar_nil_default_retains_zero_policy` and existing `register_cvar_makes_unknown_cvar_visible_with_zero_default`: nil/omitted defaults.
- `register_cvar_accepts_finite_numeric_defaults_from_both_surfaces`, `register_cvar_numeric_default_preserves_existing_override_and_first_default`, and `register_cvar_rejects_nonfinite_and_unsupported_defaults`: numeric/string conversion and rejected values.
- `empty_cvar_registration_preserves_classic_castbar_scale_default`: fresh unknown CVar through the addon's read/register/filter/scale-selection sequence and strict frame scale setter.

Numeric-default proof: `/tmp/forever-addon-audit/register-cvar-numeric-red/ledger.json` and `/tmp/forever-addon-audit/register-cvar-numeric-green/ledger.json` (RED: two expected failures; GREEN: 18/18), independently audited in `/tmp/forever-addon-audit/verify-datamine-catalog-ledger.json`. Existing empty-default development proof: `/tmp/forever-addon-audit/empty-cvar-development-ledger.json`. Frozen pre-fix runtime fails both empty-default regressions and passes nil-default preservation. At `d1e2487f6`, grouped `set_cvar_global` tests pass 15/15, including all three new tests. Independent verification passes the matching target, `cargo fmt --check`, and default `cargo check --offline`: `/tmp/forever-addon-audit/verify-empty-cvar-ledger.json`. The unchanged cached ClassicCastBarForever `8909724` clean-starts in isolated data, while its no-addons control returns `[]`: `/tmp/forever-addon-runtime/classic-empty-startup-eqn0uw2u/ledger.json` and `/tmp/forever-addon-runtime/empty-cvar-control-ci9ls5w9/ledger.json`.

## Known gaps (current cycle)

- [ ] Confirm numeric registration and the separate console catalog against unchanged Datamine root startup. The prior 863-member `[]` observation is a false negative: diagnostic trace recovered and discarded `__Datamine_45253` after `Missing FileName or FilePath` (`/tmp/forever-addon-runtime/datamine-recovery-trace-2do7026r/stderr`).
- [ ] Settings, native-client parity and full-addon acceptance remain unverified. The real `/dm ui` attempt exposes nil SearchMode/EnumUtil input and ModelScene errors.

## Out of scope

Native-client parity, namespace relocation and scale-validation changes. No addon/vendor modification; full ClassicCastBar compatibility requires separate runtime evidence.
