# Forever gaps34: profiler measure calls, inspect azerite/transmog, secret restrictions

Five Forever-documented APIs removed from `tests/data/api_surface/wowforever-missing.txt`
(and the two profiler entries from `retail-missing.txt`):

- `C_AddOnProfiler.MeasureCall`, `C_AddOnProfiler.AddMeasuredCallEvent`
- `C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices`
- `C_TransmogCollection.GetInspectItemTransmogInfoList`
- `C_Secrets.HasSecretRestrictions`

Labels: **VERIFIED** = direct evidence (cached Forever source bytes, executed test
output); **INFERRED** = follows from verified facts; **UNKNOWN** = not established.

## Consumers (VERIFIED, runtime-selected in the Forever cache)

| API | Consumer | Selection |
|---|---|---|
| `MeasureCall` | `Blizzard_SharedXML/BenchmarkUtil.lua:43` (`BenchmarkUtil.RunBenchmark`) | `BenchmarkUtil.lua` listed unconditionally in `Blizzard_SharedXML.toc` |
| `AddMeasuredCallEvent` | recorded during that call; documented no-op outside one (`AddOnProfilerDocumentation.lua:14`) | same |
| `GetInspectAzeriteItemEmpoweredChoices` | `Blizzard_InspectUI/Mainline/InspectPaperDollFrame.lua:218` | `[Family]\InspectPaperDollFrame.lua [AllowLoadGameType mainline]` (TOC line 15) |
| `GetInspectItemTransmogInfoList` | `InspectPaperDollFrame.lua:275` (`InspectPaperDollViewButton_OnClick` → `DressUpItemTransmogInfoList`) | same |
| `HasSecretRestrictions` | `Blizzard_UnitFrame/Shared/UnitFrameUtil.lua:378` (`ShouldArenaOpponentSpecBeSecret` gates `secretwrap` at :386) | `Shared\UnitFrameUtil.lua` listed unconditionally in `Blizzard_UnitFrame.toc` |

Signatures VERIFIED from `Blizzard_APIDocumentationGenerated`: profiler
`:11-20, :131-147, :169-191`; azerite `PaperDollInfoDocumentation.lua:87-102`
(`MayReturnNothing`, returns `azeritePowerIDs`); transmog
`TransmogItemsDocumentation.lua:496-504` (`MayReturnNothing`); secrets
`SecretPredicateAPIDocumentation.lua:93-101` (build capability, non-nil bool).

## Behavior

- **MeasureCall (INFERRED error/arity details; VERIFIED forwarding).**
  Non-function first argument errors. Arguments after the function are forwarded
  verbatim; the measured function's returns follow the results table. Errors
  inside the measured function propagate. Nested calls save/restore the outer
  collection. Results table: `elapsedMilliseconds`, `elapsedTicks` (nanosecond
  policy, see [profiler-clock-frequency](profiler-clock-frequency.md)),
  `allocatedBytes`/`deallocatedBytes` (GC byte deltas across the call), `events`.
  Per-event fields are snapshots at record time (documentation :174-177), not
  constants: allocation before an event moves its `allocatedBytes` past zero.
  **UNKNOWN:** native clock identity, exact native byte accounting, secret
  argument handling.
- **AddMeasuredCallEvent.** Non-string name errors (INFERRED). Outside a measured
  call it records nothing and returns nothing (VERIFIED documentation :14).
- **GetInspectAzeriteItemEmpoweredChoices (INFERRED supplied map).** Returns the
  host-supplied power-ID list for `(unit, equipmentSlotIndex)` from
  `A_Admin.SetInspectedAzeritePowers`, or zero values when absent
  (`MayReturnNothing`). Missing/mistyped arguments error. No empowered-item
  detection is modeled; the consumer performs that check before calling.
- **GetInspectItemTransmogInfoList (INFERRED per-GUID map).** Returns the
  `ItemTransmogInfo` list supplied via `A_Admin.SetInspectTransmog` for the
  currently selected inspected GUID, or zero values when nothing is selected
  (`MayReturnNothing`).
- **HasSecretRestrictions (INFERRED Forever parity).** Returns the modeled
  generated-secrecy policy flag (`GENERATED_SECRECY_POLICY_ENABLED`, true), a
  plain non-secret bool, exactly one value. Whether the native Forever build
  enables restrictions is **UNKNOWN**; the Retail-modeled value is reused.

## Tests

`tests/forever_gaps34.rs` (Forever integration target), each case asserts the
producer behavior above plus the original consumer surface (`BenchmarkUtil`
run/summarize path; supplied azerite map; selected-GUID transmog through the
real inspect flow; build-policy bool). Allocation-sensitive asserts reject
constant/no-op producers for both call totals and per-event snapshots.

RED: at `e16289148b` (base `7a83d78d65` + tests, clean build, zero warnings)
all four cases fail on the missing APIs themselves (logs in the lane handoff
`red/` directory). The secrets case and profiler/azerite/transmog cases fail at
their first missing-function assertions; no fixture/setup errors were observed
before those points.

## Known gaps

- Native profiler clock frequency and byte accounting are simulator models, not
  native measurements (see profiler-clock-frequency spec, out-of-scope section).
- Azerite choices and inspect transmog lists are host-supplied observations;
  drop-from-inspected-item and GUID-selection side channels beyond the modeled
  inspect flow are **UNKNOWN**.
- `C_Secrets.HasSecretRestrictions` on PTR/Retail comes from
  `secrets_queries.rs`; the Forever registration in `c_secrets.rs` is separate.
  Cross-profile equality of the returned value is INFERRED from the shared
  constant, not independently probed on a native Forever client.
