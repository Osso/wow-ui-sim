# Combat-log history

This page records the Retail/Forever/Mists simulator history model. The public contract is in the [combat-log history spec](../../specs/combat-log-history-state.md); this page describes the current implementation and evidence limits.

## Current model

- **VERIFIED (simulator source):** `SimState.combat_log_history` owns records, cursor, current-entry index, retention time, filtered-event enablement and message limit on Retail and WoW Forever. The filter-settings payload is not retained by the simulator: no Rust handle and no Lua compatibility-table slot (the `__wow_combat_log_state` global and `_state`/`filterSettings` fields are not created on model profiles).
- **INFERRED (simulator mapping):** each environment starts with empty history, retention time `300`, message limit `300`, filtered events disabled and current-entry index `0`.
- **INFERRED (host input):** the host supplies an ordered vector of primitive event values. The simulator does not synthesize combat events.
- **INFERRED (fixture parity):** `ApplyFilterSettings` dispatches the supplied table to the processor, which stores it on `self`; the simulator does not retain it. It does not prove native settings semantics.
- **INFERRED (fixture parity):** a Forever empty secure current-entry or either profile’s empty current-event query returns one `nil`; VERIFIED (R88h169), Retail secure current-entry returns zero values when there is no current entry; empty newest/previous seeks return `false`; `ShouldShowCurrentEntry` returns `false` when no records exist.
- **VERIFIED (R88h206, Retail 70688):** default secure count and seeks honor a usable filter list, and a failed seek can clear the cursor. Previous seek starts at the current record and selects the second eligible record. The simulator uses its inferred matcher for count and seek. The final native Lua sentinel is UNKNOWN; the simulator keeps its existing Boolean result.
- **INFERRED (consumer test setup):** the original Blizzard_CombatLogProcessor consumes the supplied values newest-to-oldest. The test replaces only its message formatter so the record traversal does not depend on unrelated spell/text catalogs.

## Generated message output

- **VERIFIED (simulator source):** the Rust history model owns a per-environment deque of processed lines. The documented secure creation method records text, RGB, and order and dispatches the existing `COMBAT_LOG_MESSAGE` notification. The old Lua `createdMessages` list is not installed on Retail or Forever.
- **INFERRED (fixture parity):** newest lines enter the front; oldest backfill lines enter the back. This output is not combat-event history and does not change the history cursor.
- **VERIFIED (pinned original consumers):** `Blizzard_CombatLogProcessor` chooses the order; `CombatLogDriverMixin:OnCombatLogMessage` uses that value to select `AddMessage` or `BackFillMessage` on the original chat view. Native message-creation validation and timing remain unknown.

## Profile scope

- **VERIFIED (pinned TOCs):** Retail and Forever select `Blizzard_CombatLogProcessor` for `mainline`; the addon is non-LoadOnDemand and is in Game-screen discovery.
- **VERIFIED (simulator source):** Rust history registration is limited at runtime to Retail, WoW Forever and Mists. Other profiles keep their existing temporary state implementation.
- **VERIFIED (pinned Mists files):** Mists has no processor addon. `Classic/Blizzard_CombatLog.lua` reads the history through public `C_CombatLog`, so the model publishes the cursor there and selects records with the public filters.
- **INFERRED (simulator scope):** this model preserves the current fixture behavior. It does not establish Retail or Forever native history behavior.

## Open questions and gaps

- **UNKNOWN (R88bt):** exact native return arity and values for empty current-entry/current-event queries; cursor boundary behavior; visibility without entries; filter-settings schema and default; filter matching and combination; event ingestion; retention units/pruning; message-limit enforcement; and reset/lifecycle behavior.
- **INFERRED (simulator policy, R88h206):** Retail keeps `C_CombatLogSecure` off ordinary globals and rejects tainted calls through aliases. Native refusal and secret-value handling remain UNKNOWN.
- **VERIFIED (simulator scope):** no combat event producer is connected to this model; host input must supply records explicitly.

## Sources

- [Combat-log history contract](../../specs/combat-log-history-state.md)
- [Rust C API model](../../../src/c_api/combat_log_history.rs)
- [Runtime registration](../../../src/lua_api/globals/missing_surface.rs)
- [Per-environment state](../../../src/lua_api/state/sim_state.rs)
- [Temporary profile bootstrap](../../../src/lua_api/workarounds/temporary/combat_log_state.rs)
- [Original-consumer test](../../../tests/combat_log_history.rs)
## See Also

- [[event-system]] — event dispatch used by the original processor.
- [[lua-api]] — C API registration and the Lua boundary.
