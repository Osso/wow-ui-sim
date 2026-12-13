# Forever gaps34: inspect azerite choices, secret restrictions (profiler/transmog reverted)

Two Forever-documented APIs are modeled and removed from
`tests/data/api_surface/wowforever-missing.txt`:

- `C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices`
- `C_Secrets.HasSecretRestrictions`

Three Forever-documented APIs were modeled by earlier commits on this lane
and are **reverted** by the final-review fix (see Reverts below); their
allowlist rows are restored:

- `C_AddOnProfiler.MeasureCall`, `C_AddOnProfiler.AddMeasuredCallEvent`
  (also removed from `retail-missing.txt` by earlier commits; restored)
- `C_TransmogCollection.GetInspectItemTransmogInfoList` (Forever only;
  the Retail implementation is unchanged)

Labels: **VERIFIED** = direct evidence (cached Forever source bytes, executed test
output); **INFERRED** = follows from verified facts; **UNKNOWN** = not established.

## Consumers (VERIFIED, runtime-selected in the Forever cache)

| API | Consumer | Selection |
|---|---|---|
| `GetInspectAzeriteItemEmpoweredChoices` | `Blizzard_InspectUI/Mainline/InspectPaperDollFrame.lua:218` (`InspectPaperDollItemSlotButton_OnClick` → `OpenAzeriteEmpoweredItemUIFromLink`) | `[Family]\InspectPaperDollFrame.lua [AllowLoadGameType mainline]` (TOC line 15); slot-button template XML is `[Game]\InspectPaperDollFrame.xml [AllowLoadGameType camelot]` (line 17) with `OnClick` bound by name at `Camelot/InspectPaperDollFrame.xml:24` |
| `HasSecretRestrictions` | `Blizzard_UnitFrame/Shared/UnitFrameUtil.lua:378` (`ShouldArenaOpponentSpecBeSecret` gates `secretwrap` at :386-390; exported delegate at :495) | `Shared\UnitFrameUtil.lua` listed unconditionally in `Blizzard_UnitFrame.toc` line 22 |

Signatures VERIFIED from `Blizzard_APIDocumentationGenerated`: azerite
`PaperDollInfoDocumentation.lua:87-102` (`MayReturnNothing`, returns
`azeritePowerIDs`); secrets `SecretPredicateAPIDocumentation.lua:93-101`
(build capability, non-nil bool); profiler
`AddOnProfilerDocumentation.lua:11-20, :131-147, :169-191` (see Reverts).

## Behavior

- **GetInspectAzeriteItemEmpoweredChoices (INFERRED supplied map).** Returns the
  host-supplied power-ID list for `(unit, equipmentSlotIndex)` from
  `A_Admin.SetInspectedAzeritePowers`, or zero values when absent
  (`MayReturnNothing`). Missing/mistyped arguments error. No empowered-item
  detection is modeled in the getter; the consumer performs that check
  (`C_AzeriteEmpoweredItem.IsAzeriteEmpoweredItemByID`) before calling.
  The writer `A_Admin.SetInspectedAzeritePowers` is published on Retail
  and WowForever only, matching the getter's profiles (final-review fix:
  it was previously published on PTR/Mists/Era/Anniversary with no reader).
- **HasSecretRestrictions (INFERRED Forever parity).** Returns the modeled
  generated-secrecy policy flag (`GENERATED_SECRECY_POLICY_ENABLED`, true), a
  plain non-secret bool, exactly one value. Whether the native Forever build
  enables restrictions is **UNKNOWN**; the Retail-modeled value is reused.
  Reachability is proven by test (below): the real `UnitFrameUtil`
  delegate secret-wraps arena spec display fields only while this returns
  true.

## Tests

`tests/forever_gaps34.rs` (Forever integration target):

- `forever_inspect_azerite_choices_click_expanded_item` — drives the
  original consumer: inspect self (`InspectFrame_Show("player")` →
  `INSPECT_READY`), then a real `InspectMainHandSlot:Click()` with
  EXPANDITEM held, an empowered equipped item (equipped via
  `A_Admin.EquipItem` in slot 16; empowered via
  `A_Admin.SetAzeriteEmpoweredCatalog`), and supplied powers. The
  terminal `OpenAzeriteEmpoweredItemUIFromLink` arguments are captured
  and asserted (link, class, `{11, 22}`), so a constant/no-op getter
  producer fails. Self-inspection reaches the path because
  `GetInventoryItemLink`/`player_equipped_item_id` resolve `player`
  equipment (verified in source); `target`/`party1` have no inventory
  links in the simulator and are not used.
- `forever_secret_restrictions_drive_arena_spec_wrapping` — seeds an
  arena opponent spec and asserts the real
  `UnitFrameUtil.GetArenaOpponentSpecDisplayInfo` delegate returns
  secret-wrapped display fields (effect observed via `issecretvalue`),
  which a false/no-op `HasSecretRestrictions` producer would not do.

RED history: at `e16289148b` (base `7a83d78d65` + tests, clean build, zero
warnings) all four original cases failed on the missing APIs themselves
(logs in the lane handoff `red/` directory). The rewritten cases keep the
producer asserts and add the consumer drives above.

## Reverts (final review)

- **`MeasureCall` / `AddMeasuredCallEvent` — reverted on every profile.**
  VERIFIED: the pinned rilua revision (`dfb33a0d…` in `Cargo.toml`)
  `GcState` exposes only `total_bytes` (live heap estimate), `max_bytes`
  (peak), and `estimate`; there are no cumulative allocation/free
  counters (`cumulative`/`total_allocated`/`total_freed` absent in
  `collector.rs`, `state.rs`, `execute.rs`, `api.rs` at that revision,
  and no simulator-side counter exists in `src/`). The earlier code
  split a net heap delta into allocated/deallocated, which
  [profiler-clock-frequency](profiler-clock-frequency.md) explicitly
  rejects ("Current heap size or heap deltas … are not substitutes"),
  and nested events reached only the inner call contrary to
  `AddOnProfilerDocumentation.lua:14` ("any ongoing measured calls").
  INFERRED: with no real counters, truthful byte counts cannot be
  modeled, so both methods are removed on Retail, PTR, and Forever;
  fabricated counts are never published. Allowlist rows in
  `retail-missing.txt` and `wowforever-missing.txt` and the two
  `patch_11_1_7_sweep_known_gaps.json` entries are restored. PTR never
  had allowlist rows and gains none (its documented audit surface is
  unchanged: the methods stay absent there). Re-adding requires rilua
  cumulative counters plus all-active-calls event delivery.
- **`GetInspectItemTransmogInfoList` (Forever) — reverted; Retail kept.**
  VERIFIED: the only Forever-cache caller is
  `InspectPaperDollViewButton_OnClick`
  (`Mainline/InspectPaperDollFrame.lua:275`), and the Forever
  (Camelot) frame hides that button
  (`Camelot/InspectPaperDollFrame.xml:77`, `hidden="true"`), while the reachable gamepad
  dressing-room path calls `DressUpLink(itemLink)`
  (`Camelot/Blizzard_InspectUI.lua:286`). The original consumer is
  therefore unreachable on Forever. The getter and its
  `A_Admin.SetInspectTransmog` writer are Retail-only again and the
  `wowforever-missing.txt` row is restored. No reachable Forever
  consumer was found in the full Forever cache (`rg
  GetInspectItemTransmogInfoList` hits only documentation and the
  hidden-button handler).

## Known gaps

- Native profiler byte accounting remains unmodeled (see
  profiler-clock-frequency spec, out-of-scope section); `MeasureCall`
  stays absent until rilua exposes cumulative counters.
- Azerite choices are a host-supplied observation keyed by
  `(unit, equipmentSlotIndex)`; non-self inspected units have no
  inventory links in the simulator, so the click path is proven for
  self-inspection only. Drop-from-inspected-item behavior beyond the
  modeled click path is **UNKNOWN**.
- `C_Secrets.HasSecretRestrictions` on PTR/Retail comes from
  `secrets_queries.rs`; the Forever registration in `c_secrets.rs` is separate.
  Cross-profile equality of the returned value is INFERRED from the shared
  constant, not independently probed on a native Forever client.
