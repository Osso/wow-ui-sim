# State drivers

`RegisterStateDriver`, `UnregisterStateDriver`, `RegisterAttributeDriver` and
`UnregisterAttributeDriver` belong to the client's `SecureStateDriver.lua`. The
simulator does not define them.

## What it must do

- [ ] Publish the driver globals only through the loaded vendor file:
      `Blizzard_RestrictedAddOnEnvironment`, or `FrameXML/SecureTemplates.xml` on
      Wrath. A glue screen and an environment without the Blizzard UI have none.
- [ ] Wrath publishes `RegisterStateDriver` and `UnregisterStateDriver` only; its
      vendor file has no attribute-driver functions.
- [ ] A visibility driver changes visibility through `Show` and `Hide`, so `OnShow`
      and `OnHide` run once for each real change and not for a repeated value.
- [ ] A driver registered out of combat changes a protected frame in combat.

## How it works

The vendor `SecureStateDriverManager` applies a driver when it is registered and
again from its `OnUpdate` script. The simulator supplies `SecureCmdOptionParse`,
events, script dispatch and frame methods.

## Implementation inventory

- `src/lua_api/globals/security/cmd_option.rs` -- macro-option evaluation.

## Tests asserting this spec

- `tests/security_state_drivers.rs`
- `tests/blizzard_restricted_addon_environment_loads.rs` -- vendor publication.

## Known gaps (current cycle)

- [ ] No run yet. That the 3.3.5 client lacks attribute drivers is inferred from
      its vendor files.

## Out of scope

Macro conditionals that `SecureCmdOptionParse` does not evaluate.
