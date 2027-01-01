# Forever 70707 original panel projections

Camelot's selected original game UI consumes the following simulator-state projections. Native defaults and validation are unverified; policy is INFERRED from the pinned generated documentation and selected consumers (R88h87–h92).

## What it must do

- [x] Spellbook opens with stock transmog availability, and its gamepad outfit tab follows supplied enabled/disabled observations. Other profiles retain their existing initialization policy. See [availability](transmog-availability.md).
- [x] Skills shows known profession rows, rank text, and selected detail. Selection uses a one-based index in the currently visible rows, not the skill ID. Unlearned professions are omitted.
- [ ] Skill headers collapse/expand supplied descendant rows and emit `SKILL_LINES_CHANGED`; the by-ID query can still read a collapsed descendant. Explicitly supplied skills support abandonment, using the existing unlearned-profession state.
- [x] VERIFIED (70707 handoff 3efafb66): the progression record has all seven documented numbers. The original detail computes the weekly increase in reputation points by subtracting supplied cumulative totals; equal or decreasing totals suppress the line. The bar and summary read separate records. Live rank and weekly cap calculation remain UNKNOWN.
- [x] PvP rank reads supplied per-faction renown level, earned points, threshold and weekly caps; the original label updates on `UPDATE_FACTION`. Faction 2800 is the PvP rank consumer's faction; no server progression observation means nil.
- [x] The currency detail pane displays the selected currency's description, not a shared constant. Retail publishes the same catalog query.
- [x] The Forever original BankFrame creates bag buttons up to its supplied maximum tabs. See [bank session](bank-session-access.md).
- [x] The Forever transmogrifier can register its documented slot-option event. Its New Custom Set button follows the current actor preview item list and per-source eligibility observation; clearing the preview is not equivalent to an absent list. No 3D rendering is introduced.
- [x] The Forever original Preset settings header changes synchronously when the observed preset changes, through the payload-free `SETTINGS_HEADER_TEXT_UPDATE` event.

## How it works

- [Model scene catalogue](model-scene-catalogue.md)
- [Transmog availability](transmog-availability.md)
- [Major faction renown](major-faction-renown.md)
- [Bank session](bank-session-access.md)

## Declaration and consumer evidence

All paths are relative to the pinned Forever 70707 `AddOns/` cache. Retail also declares the currency description API at the same line.

| Producer | `Blizzard_APIDocumentationGenerated/` declaration | Selected consumer |
|---|---|---|
| Skill queries and mutations | `SkillInfoDocumentation.lua:10–134` | `Blizzard_UIPanels_Game/Camelot/SkillsFrame.lua:137–188,213–268` |
| Rank progression and totals | `MajorFactionsDocumentation.lua:55–69,126–139,287–299` | `Blizzard_UIPanels_Game/Camelot/PVPRankFrame.lua:91–178,260–277` |
| Remaining season time | `SeasonInfoDocumentation.lua:29–37` | `Blizzard_UIPanels_Game/Camelot/PVPRankFrame.lua:80–87` |
| Currency description | `CurrencyInfoDocumentation.lua:210–222` | `Blizzard_TokenUI/Camelot/Blizzard_TokenUI.lua:480,535` |
| Maximum bank tabs | `BankDocumentation.lua:196–209` | `Blizzard_UIPanels_Game/Camelot/BankFrame.lua:41–53,142–159` |
| Actor preview | `FrameAPIModelSceneFrameActorDocumentation.lua:87–116,272–289,325–343,377`; `TransmogItemsDocumentation.lua:876–889`; `TransmogOutfitInfoDocumentation.lua:855` | `Blizzard_Transmog/Blizzard_Transmog.lua:1156,1697–1703,3210–3224`; `Blizzard_TransmogShared/Blizzard_TransmogShared.lua:478–517` |
| Preset settings | `GameRulesDocumentation.lua:96–103,313–321,397–401` | `Blizzard_SettingsDefinitions_Shared/Preset.lua:61–83`; `Blizzard_Settings_Shared/Blizzard_SettingControls.lua:81–92,824,876–879` |

## Implementation inventory

- `src/c_api/c_skill_info.rs`: catalog, stable selection identity and visible indices.
- `crates/sim-quests/src/c_api/c_major_factions/progression.rs`: faction progression and supplied cumulative totals; `c_mythic_plus.rs` reads the supplied season deadline.
- `src/c_api/item_spell/c_currency.rs`: per-ID description projection.
- `src/c_api/forever_startup/bank_access.rs`: explicit maximum-tab observation, default derived from the Forever BagIndex ranges.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/model/actor_transmog.rs`: actor-local item preview; `src/c_api/c_transmog_collection.rs`: eligibility distinct from source presence.
- `src/c_api/experience_preset.rs`: observed preset changes and synchronous header event.
- `src/c_api/forever_startup.rs`: profile-specific event publication.

## Tests asserting this spec

- `tests/forever_camelot_spellbook.rs`: default open and outfit tab transition.
- `tests/blizzard_token_ui_loads.rs`: skills, PvP rank, currency detail, transmog custom-set button and preset header through the original panel.
- `tests/forever_bank_capability.rs`: bag capacities and purchased tab panel.
- `tests/currency_info_probes.rs`: shared currency description catalog query.

## Known gaps

- [ ] Native initial availability and rank, skill category policy, tab capacities, actor slot validation, and actual preset-event timing remain UNKNOWN. The stock PvP rank panel cannot show supplied rank data until the host provides it.
- [ ] The scene-290 actor catalogue uses the existing Retail DB2 export because native Forever rows were unavailable; see [catalogue](model-scene-catalogue.md).

## Out of scope

Native server entitlement, 3D rendering, authoritative PvP rewards and preset server persistence.
