# Retail CallMethod secret markers

Evidence: tracker lt-3b33, R88ae.4 (VERIFIED, Retail 12.1.5.70688):
`issecretvalue` reads the value-slot secret marker, not execution taint.
R88ae.1 separately verifies tainted table construction/writes do not make the
table secret; R88ae.3 verifies a `loadstring` closure is published nonsecret.
The canaccess*/scrub* behavior change is INFERRED from their shared marker
lookup; R88ae.4 directly verifies only `issecretvalue`.

`Frame:CallMethod` is simulator-only: no native method list has it, so the six
clients with a list do not offer it to Lua. Snippets call `HANDLE:CallMethod` of
the stock restricted environment (`LOCAL_CTRL:CallMethod` on Wrath), which passes
strings, numbers and booleans, replaces tables with nil and returns nothing. The sections
below record the change of the old frame method.

- INFERRED (simulator mapping of R88ae.4): `CallMethod` preserves caller taint and dispatch/argument validation but
  never marks ordinary strings secret. It returns the method's values directly.
- VERIFIED (R88ae.4, marker predicate) / INFERRED (simulator mapping to VM
  wrappers): shallow secrecy reads authentic VM secret wrappers only. Evidenced
  host-produced secret unit identities remain wrappers; their tests are unchanged.
- INFERRED: PTR has the Retail result, because it uses the Retail 12.1.5 model.
- UNKNOWN (native): the behavior of the other profiles. The simulator uses the
  same implementation on every client.

## String marker registry (removed)

`CallMethod` and `unit_misc::identity_output` marked strings in the registry
table `__sim_secret_values`. Only Retail, PTR and Forever wrote it, and their
secrecy predicate never read it, so the marks had no effect. Secret unit
identities on Retail and PTR are VM wrappers.

`secure_handler_api` tests `CallMethod`
through a snippet: `callmethod_from_tainted_caller_keeps_plain_strings_public` and
`callmethod_drops_table_arguments_and_returns_nothing`. Other CallMethod search
hits in AccountStore source tests refer to CallMethodOnNearestAncestor, not this
method.
