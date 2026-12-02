# Retail visible UI audit 9: producer boundaries

The 70783 original consumers expose six producer failures in this lane. No Blizzard files are changed. The other audit ranks belong to a separate lane.

## Content

| Rank | Original consumer and failure | Producer boundary |
|---:|---|---|
| 4 | `Blizzard_PlayerSpells.toc:21` selects `ClassTalents/Blizzard_ClassTalentsFrame.lua:1133–1155`; Apply entered pending visuals but called an unpublished endpoint. | The active working and committed rank maps live in `TalentState`. Retail uses the same combat commit producer as Forever and retains the distinct optional saved destination. `TRAIT_CONFIG_UPDATED` carries the working ID. The local settlement timing is INFERRED. |
| 5 | `Blizzard_ChallengesUI_Mainline.toc:4–5` selects the receptacle and `Mainline/Blizzard_ChallengesUI.lua:721–725`; Activate called a missing endpoint. | The selected owned key supplies challenge map, level and affixes. The shared run applicator publishes state before `CHALLENGE_MODE_START`. Only the simulated start is modeled; consumption, countdown and native replies remain unknown (R88h154). |
| 11 | `Blizzard_PlayerSpells.toc:12,21` selects `Blizzard_ClassTalentLoadoutCreateDialog.lua:19–26` and the class frame callback at `:501–523`; Save closed before a row was created. | `RequestNewConfig` copies the current working state, reserves an ID, and publishes a populated combat config on the next UI tick. The original event handler refreshes and selects the row. Snapshot and reply timing are INFERRED. |
| 13 | `Blizzard_UnitFrame_Mainline.toc:42` selects `Mainline/EssenceFramePlayer.lua:8–43`; an absent partial-power getter stopped the pip update. The host power setter also wrote Essence to the primary pool. | The separate Essence pool advances on the simulator tick. The 70783 power row supplies the base rate; the original HUD establishes the raw 1000-unit scale. Haste and native award timing are unknown. |
| 14 | `Blizzard_ActionBar.toc:38–42` selects the shared action hover; the generic resolver left periodic, uppercase, ceiling and off-hand operands unresolved. | The shared resolver uses the indexed 70783 effect rows and Frost Strike variable row 609. The preview stat and weapon predicates are INFERRED, not per-character native results. |
| 15 | `Blizzard_EditMode.toc:17–19,23` selects `Shared/EditModeDialogs.lua:130–134` and `Shared/EditModeManager.lua:1473–1494`; Save copied presets and left selection unchanged because its add notification was absent. | The cache stores customs only. The add callback keeps the one-based combined index and respects `activateNewLayout`, including when the original saved callback selects a different pending layout. Local event timing is INFERRED. |

The cases in `tests/retail_visible_ui_9.rs` use the selected original controls and the manual clock. The handoff records RED results and final proof separately from native conclusions.

## Sources

- [Talents panel contracts](../../specs/talents-panel.md) — staged Apply and named loadouts.
- [Keystone interaction](../../specs/keystone-interaction.md) and [challenge run](../../specs/challenge-mode-run.md) — selected key and active-run state.
- [Evoker Essence recharge](../../specs/evoker-essence-recharge.md) — partial power and supplied starting points.
- [Spell tooltip composition](../../specs/tooltip-spell-composition.md) — shared token resolution and amount limits.
- [Edit Mode layout selection](../../specs/edit-mode-layout-selection.md) — combined indices and custom cache.
- R88h154 — bounded native reconstruction (12.1.5.70688), pinned declarations and original UI (12.1.5.70783), and spell data row identities.

## See Also

- [[consumer-selection-and-red-proof]] — how original consumers and regression selectors qualify.
- [[retail-visible-ui-audit8]] — preceding audit and evidence boundaries.
