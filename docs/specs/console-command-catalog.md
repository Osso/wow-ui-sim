# Console command catalog

`ConsoleGetAllCommands` and `C_Console.GetAllCommands` expose the simulator's supported CVar names and epoch-scoped console commands through `crates/sim-system/src/c_api/c_console.rs`. This is a bounded modeled catalog, not the complete native console command list.

## What it must do

- [x] Return fresh arrays of CVar records through both global and namespace queries, containing supported built-in and runtime-registered names with no case-insensitive duplicates.
- [x] Observe later CVar registrations without modifying prior query results; result mutations must not affect subsequent queries or other environments.
- [x] Preserve CVar values and overrides during enumeration.
- [x] Use the existing catalog's deterministic case-insensitive name ordering. This is simulator policy, not native ordering evidence.
- [x] Each record contains `command`, `commandType`, `category = Enum.ConsoleCategory.None`, and empty `help`, `scriptContents`, and `scriptParameters`. Absent native metadata uses these INFERRED defaults; it does not claim native metadata fidelity.
- [x] CVars use `Enum.ConsoleCommandType.Cvar` (cached docs spell the enum key `Cvar`, not `CVar`). Retail epochs from 12.0.7 expose `fetchBleepProxies` and `MemUsageStackTrace` as `Command`; earlier epochs omit them. GetCVar/default remain nil for those commands.
- [x] Shared publication sweeps probe command rows by exact name and Command type, requiring presence for additions and absence for removals. Commands do not receive CVar-default comparisons.

## Evidence and inferred limits

Cached retail `ConsoleDocumentation.lua` defines all six required fields and command types Cvar=0, Command=1, Macro=2, Script=3. Cached `Blizzard_Console_AutoComplete.lua` uses names, types, categories and help for completion; CVar values are queried only for Cvar records. The 12.0.7 wikitext register adds the two commands; 12.0.5 and 12.1.0 contain no command rows. INFERRED: additions persist in later retail epochs, remain absent in unmeasured non-retail profiles, and use stable case-insensitive ordering and empty metadata. Retail catalog commands do not execute. **VERIFIED (Forever 70707 declarations):** `ConsoleDocumentation.lua:43,101,165` declares `ConsoleExec`, `ConsolePrintAllMatchingCommands` and `CONSOLE_MESSAGE`. `Blizzard_Console.toc:9–10` selects the original handlers at `Blizzard_Console.lua:132,343,406`.

**INFERRED (Forever):** `ConsoleExec` reads or updates an existing CVar, using the same write restrictions as `SetCVar`. It returns false for an unknown command. The original console owns its typed command history; the simulator does not emulate native history for direct callers. **VERIFIED (R88h202):** execution uses the whole command name with ASCII case folding. Control-Tab matches substrings without case sensitivity; one native path prints quoted names and a count. **INFERRED:** the simulator prints the CVar catalog matches in catalog order. Complete native grammar and output across other providers are UNKNOWN. No scripts, macros, privileged commands, or arbitrary command execution are modeled.

**VERIFIED (Retail pin):** `ConsoleDocumentation.lua:43,101` declares both globals, and `Blizzard_Console.toc:9–10` selects the original command and Control-Tab handlers. **INFERRED (Retail):** The same bounded CVar model applies to those handlers. `tests/api_gaps_76.rs` checks two different CVar writes and two separate Control-Tab matches. `tests/forever_startup_services.rs` checks those routes on Forever.

The baseline empty-table test was stale since `2c78bff73` introduced state-backed CVar enumeration; it failed at master base `2a7915d14` with 1,653 records. Replace the assertion with observable runtime registration, record shape/type and command/CVar separation.

## How it works

- [Lua API architecture](../lua-api.md)
- [Forever addon investigation](../wiki/investigations/forever-addon-comparison.md)

## Implementation inventory

- `crates/sim-system/src/c_api/c_console.rs`: builds records from existing CVar storage plus epoch-scoped native command names.
- `crates/sim-base/src/cvars.rs`: authoritative supported-name catalog, including profile removals.
- `src/lua_api/globals/register.rs`: registers the legacy global.
- `src/lua_api/globals/missing_surface/small_namespaces.rs`: connects the existing namespace method to the same implementation.

## Tests asserting this spec

- `tests/c_system_api.rs`: live runtime registration and concrete Command records, nil CVar/default queries for commands.
- `tests/common/publication_sweep.rs`: shared command publication classifier; three patch sweeps verify reconciled gap sets.
- `tests/console_commands.rs`: built-in catalog, metadata, ordering, registration lifecycle, snapshots, overrides and environment isolation (2/2 in `/tmp/forever-addon-audit/console-tests-green-bm5izhjq/ledger.json`).

## Development proof — 2026-10-05

Retail debug, local build helper, master base `2a7915d14`:

| Scope | Baseline | Registry implementation |
|---|---|---|
| Integration `console` | 11 pass / 1 fail: stale empty test | 13 pass / 0 fail |
| Integration `cvar` | 53 pass / 0 fail | 54 pass / 0 fail (new registration test also matches filter) |
| Concrete command RED | 0 Command records, expected 2 | Both typed Command; CVar/default nil |
| 12.0.5 / 12.0.7 / 12.1.0 sweeps | Not run at base | Each 1 pass, isolated with `--test-threads=1` |
| Startup Lua errors | Not remeasured at base | `[]`, exit 0 |
| Formatting / local cargo check | Not remeasured at base | Both exit 0 |

At `d7cd90d3d`, 12.0.7 sweep reported exactly the two command IDs as resolved/stale, with no new gaps. `2235dbc44` removes those IDs; three remaining unrelated gaps are unchanged. 12.0.5 and 12.1.0 fixtures require no edits because neither register contains command rows. Changed Rust lines manually reviewed for readability; no new suppression or nested production logic introduced.

This is simulator behavioral/publication evidence, not native-client metadata or execution parity. No push or merge performed.

## Known gaps (current cycle)

- [ ] Validate unchanged Datamine root startup. The prior 863-member `[]` observation is invalidated: diagnostic trace recovered and silently discarded `__Datamine_45253` after `Missing FileName or FilePath` (`/tmp/forever-addon-runtime/datamine-recovery-trace-2do7026r/stderr`).
- [ ] Resolve the observed nil enum input and nil `tagToActor` errors exposed by the real chat-dispatched `/dm ui` open/close attempt before crediting a bounded interaction; no missing-function cause is established (`/tmp/forever-addon-audit/verify-datamine-ui-failure-ledger.json`).

## 11.2.7 baseline catalog — 2026-10-06

The ten command names in revision 6726771's separate Commands table are published as Command records from the earliest supported retail epoch, 12.0.0. `tests/patch_11_2_7_retirement.rs` verifies all ten exact names/types; `tests/patch_11_2_7_publication_sweep.rs` observes each occurrence after cached Game load. Classic profiles omit these records. No neighborhood command execution, service effects or native metadata fidelity is claimed.

## 11.1.7 baseline catalog — 2026-10-07

Revision 6726774 lists `GxMemReport` and `GxSimulateEvent` as commands, not CVars. Both publish Command records from the earliest supported retail epoch, 12.0.0. `tests/patch_11_1_7_publication_fixes.rs` requires one typed record per name and nil CVar/default queries. Existing inferred category/help fields and lack of execution apply unchanged. Classic profiles omit these records.

## Out of scope

Commands beyond the two documented 11.1.7, ten 11.2.7 and two 12.0.7 additions, macro/script records, native category/help metadata, execution of commands other than modeled CVar operations, full client catalog completeness and native-client conformance. Cached Forever `ConsoleDocumentation.lua` establishes the global and record shape; local Wowless `data/impl/ConsoleGetAllCommands.lua` supplies the CVar-only precedent, not native verification.
