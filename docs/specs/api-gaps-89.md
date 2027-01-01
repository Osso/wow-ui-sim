# API gaps 89 — surviving Retail global: `SetChatColorNameByClass`

Lane `lane/api-gaps-89` (fixup `api-gaps-89b`). One `# not-yet` entry from
`tests/data/api_surface/retail-missing.txt` survives final review and is
implemented on the Retail profile only (Forever keeps its own
`wowforever-missing.txt` rows).

## What it must do

- [x] `SetChatColorNameByClass(group, on)` registered on Retail fires
  `UPDATE_CHAT_COLOR_NAME_BY_CLASS(group, bool)` with payload
  `(name cstring, colorNameByClass bool)`.
- [x] Both directions apply: true sets and false clears
  `ChatTypeInfo[group].colorNameByClass` through the registered
  `ChatFrameMixin:ConfigEventHandler`, proven by a probe frame capturing
  the event payload rather than by direct table writes alone.
- [x] A WHISPER payload mirrors into REPLY in both directions.
- [x] The original consumer `ToggleChatColorNamesByClassGroup` drives the
  setter true→false→true on the single-type path and on a real
  multi-member group (WHISPER → WHISPER, WHISPER_INFORM, AFK, DND after
  the `CHAT_MSG_` strip).
- [x] Falsification: a no-op producer leaves flag and event capture
  untouched; an always-on producer (flag pre-set true, toggle off) is
  cleared by the consumer.

## APIs

| API | Model (backing data) | Selected Retail consumer |
|---|---|---|
| `SetChatColorNameByClass(group, on)` | Fires `UPDATE_CHAT_COLOR_NAME_BY_CLASS(group, bool)`; ChatFrameBase handler writes `ChatTypeInfo[group].colorNameByClass` (WHISPER mirrors REPLY). | `ToggleChatColorNamesByClassGroup` (Blizzard_ChatFrame, `Mainline\ChatConfigFrame.lua [AllowLoadGameType mainline]`); handler in Blizzard_ChatFrameBase `Mainline\ChatFrameOverrides.lua` (`[Family]`->Mainline), reached via `ChatFrameMixin:OnEvent` → `ConfigEventHandler`. |

The secure-publication row for `SetChatColorNameByClass` in
`crates/sim-loading/src/c_api/secure_publication_data.rs` stays in place: that generated table
mirrors the source CSV (`VERIFIED_MEMBERS.len() + INFERRED_ROW_COUNT ==
SOURCE_ROW_COUNT` is asserted at startup), and the Retail registration is an
ordinary function under the same name. The file is byte-identical to the
generator output (`tools/gen_r88y_secure_publication.py --check` passes).

## Rejected items (reverted in `api-gaps-89b`)

| API | Reason rejected |
|---|---|
| `UnitBattlePetSpeciesID(unit)` | Duplicates the master model in `unit_misc.rs` from forever-gaps33; the lane's Retail token map in `real/pet_stats.rs` / `sim_state.rs` went stale on the clear-target case. Removed with its tests; Retail allowlist rows restored to base. |
| `GetMasterLootCandidate(slot, index)` / `GiveMasterLoot(slot, index)` | `GiveMasterLoot` delivered the item to the local player instead of the chosen candidate; the candidate class `"Mage"` is not a class-file token. The Retail flow is disabled (“Requires retest if/when this feature is renabled”, `GroupLootFrame.lua:158,712`), so both were speculative. Removed with their tests; Retail allowlist rows restored to base. Since 2026-12-30 both exist on Retail without a distribution: see [shared classic globals](shared-classic-globals.md). |
| `UnitHasRelicSlot(unit)` on Retail | Retail consumers short-circuit on `checkRelic`; `inventory_slot.rs:118–125` returned false. The lane's `is_player` gate changed Forever behaviour (base `real/combat_stats.rs:254–262`: a target NPC of class 7 was true, now false). Restored to base: Forever-only registration with the class-triple inference, no Retail registration, Retail allowlist row restored. |

## Evidence labels

- VERIFIED: `UPDATE_CHAT_COLOR_NAME_BY_CLASS(name cstring,
  colorNameByClass bool)` is a SynchronousEvent
  (ChatInfoDocumentation.lua:2786–2794). The handler writes
  `ChatTypeInfo[strupper(arg1)].colorNameByClass = arg2` and mirrors
  WHISPER into REPLY (ChatFrameOverrides.lua:172–183). The consumer is
  runtime-selected on Retail through the TOC rules cited above.
- INFERRED: `SetChatColorNameByClass` synchronous event dispatch timing.
  A batched decompilation question covering the lane was sent to Pi session
  `623b7b8c-22b8-437c-8327-b9ed1c76b728`; no answer had arrived at
  implementation time.
- UNKNOWN: native `SetChatColorNameByClass` acceptance of prefixed
  (`CHAT_MSG_SAY`) or unknown group names and its return value.

## How it works

- [docs/event-system.md](../../event-system.md) — event registration and
  dispatch.

## Implementation inventory

- `src/lua_api/globals/chat_window_verbs.rs` — Retail
  `SetChatColorNameByClass` registration and event firing.

## Tests asserting this spec

- `tests/api_gaps_89.rs` (Retail-only):
  - `set_chat_color_name_by_class_fires_event_both_directions` — direct
    contract both directions with a registered probe frame capturing
    `(name, bool)` payloads, plus the no-op-producer falsification.
  - `set_chat_color_name_by_class_whisper_mirrors_reply` — WHISPER→REPLY
    mirror both directions with payload capture.
  - `toggle_chat_color_names_group_uses_original_consumer` — original
    `ToggleChatColorNamesByClassGroup` on single-type and group paths,
    both directions, always-on falsification, event captures; recorded
    Lua errors must be empty.
  - `set_chat_color_name_by_class_requires_retail_surface` — pins the
    Retail registration in a bare env (the strengthened selectors'
    true RED against base `7a83d78d65` is a nil-value call on the
    missing setter).

RED results from the original lane that failed for unrelated reasons
(missing `SetTooltipAnchor`/mixins in the relic and master-loot consumer
fixtures) were removed with the rejected APIs; they never proved the
selectors.

## Known gaps (current cycle)

- [ ] Native acceptance of prefixed/unknown group names and return value
  for `SetChatColorNameByClass` (pending decomp answer).

## Out of scope

- Forever/Wrath/PTR registration (Forever keeps its
  `UnitBattlePetSpeciesID` allowlist row and its class-triple
  `UnitHasRelicSlot` inference).
- `GetSoundEntryCount`, `DoesCurrentLocaleSellExpansionLevels`,
  `GetJournalInfoForSpellConfirmation` (deferred: no pinned
  sound-kit/journal backing in-repo).
