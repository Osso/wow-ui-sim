# Mists Release-Proof Artifact Index

Latest full proof: `scripts/ci-mists-release-proof.sh --skip-clone` followed by
`scripts/ci-mists-release-proof.sh --skip-build --skip-clone` after the
interaction-audit row count fix. The rerun passed all lanes and wrote artifacts
under `target/mists-release-proof/`.

`target/` artifacts are retained local outputs, not committed binary baselines.
If the directory is missing after a clean build, regenerate it with the command
above. GitHub Actions uploads the same tree from the `Mists release proof` job
as the `mists-release-proof` artifact.

## Visual Evidence Scope

Treat local asset-backed captures and CI signal-only captures as different
evidence classes. Local runs on a machine with WoW CASC data are the authority
for visual parity questions such as Blizzard textures, font faces, action bar
art, unit frame art, and bottom-tab text rendering. Recent local triage outputs
live under `target/mists-local-visual-audit/`, including the idle HUD screenshot
and CharacterFrame reputation dump used to verify Mists font and tab text
rendering after the known-font CASC fallback fix.

GitHub-hosted release-proof runs currently exercise panel roots, Lua errors,
render-batch signal, screenshot non-blankness, frame dumps, interaction audit
coverage, and artifact completeness. They do not prove texture/font visual
parity while they run without a WoW CASC install and with signal-only panel
visual checks. A green CI signal-only run is therefore evidence that panels load,
produce render output, and stay free of `lua-errors`; it is not evidence that
the rendered art matches local asset-backed Mists captures.

Latest local asset-backed HUD recapture: 2026-05-14 on
the Mists rollout branch, retained under `target/mists-local-visual-audit/`.
`idle-hud-recapture.webp` and `target-hud-recapture.webp` show the player and
target unit frames using Mists art, populated action buttons, bag slots, micro
buttons, minimap art, quest tracker text, and no gray placeholder bars or broken
black action-slot boxes. Companion frame dumps
`player-frame-recapture.dump`, `target-frame-visible-recapture.dump`, and
`main-menu-bar-recapture.dump` verify the frame geometry and resolved texture
paths behind those captures. The focused regression test is
`tests/mists_hud_layout_regression.rs::mists_hud_keeps_unit_frames_and_bottom_bar_textured`.

## Local Non-Release Completion Audit

Latest local debug-profile audit: 2026-05-14 on the Mists rollout branch,
with artifacts retained under `target/mists-local-completion-audit/`.
Focused local refreshes on 2026-05-16 rechecked the current saved-vars panel
artifact tree, installed-addon startup matrix, and live connected-GUI smoke
after the recent LFG, micro-menu, Collections, and Store fixes.

| Lane | Result | Artifact |
|---|---|---|
| Base Mists `lua-errors` with addons and SavedVariables disabled | `0` distinct errors | `target/mists-local-completion-audit/base-lua-errors.json` |
| Base panel parity execution | `38` panel rows passed with per-panel `lua-errors`, dump-tree, screenshot, root-frame, and visual checks | `target/mists-local-completion-audit/panel-parity.log`; artifacts under `target/mists-local-completion-audit/panel-parity/` |
| Base panel parity with normal SavedVariables | `38` panel rows passed; all per-panel `lua-errors.json` files have length `0`; no saved-var-only panel regression found | `target/mists-local-saved-vars-panel-parity.log`; artifacts under `target/mists-local-saved-vars-panel-parity/` |
| Retained local asset-backed visual artifact audit | All `38` documented panel rows have retained local saved-vars screenshots, frame dumps, and per-panel `lua-errors.json`; no empty retained artifact found | `target/mists-local-saved-vars-panel-parity/` |
| Installed Mists addon panel manifest validation | `9` addon rows validated | `target/mists-local-completion-audit/addon-panel-validation.log` |
| Live connected-GUI smoke validation and execution | Passed idle HUD, specialization Learn-to-talents, and micro-menu probes | `target/mists-local-completion-audit/live-gui-smoke.log` |
| Post-CatalogShop `SOUNDKIT` live connected-GUI smoke | Passed idle HUD, specialization Learn-to-talents, Store micro-button, and other micro-menu probes after the sound constants fix | `target/mists-local-completion-audit/live-gui-smoke-after-soundkit.log` |
| Installed Mists addon startup matrix | `passed: 9`, `failed: 0`, all rows `0` addon-induced errors | `target/mists-local-completion-audit/installed-addon-startup.log` |
| Post-CatalogShop `SOUNDKIT` startup regression check | Base `lua-errors` length `0`; installed-addon matrix `passed: 9`, `failed: 0` after seeding the looping CatalogShop sound constants | `target/mists-local-completion-audit/base-lua-errors-after-soundkit.json`; `target/mists-local-completion-audit/installed-addon-startup-after-soundkit.log` |
| Mists panel interaction audit | `1` Rust test suite passed; every pass panel remains represented in the interaction audit | `target/mists-local-completion-audit/interaction-audit.log` |
| Post-CatalogShop `SOUNDKIT` interaction audit | `1` Rust test suite passed after the Store/CatalogShop soundkit coverage change | `cargo test --no-default-features --features sound,gui,casc,client-mists --test mists_panel_interaction_audit -- --nocapture` |
| Post-CatalogShop `SOUNDKIT` focused Store panel parity | Store/CatalogShop row passed; per-panel `lua-errors` length `0`, root dump and screenshot refreshed after the sound constants fix | `target/mists-local-completion-audit/store-commercial-after-soundkit.log`; artifacts under `target/mists-panel-parity/store-commercial/` |
| Post-CatalogShop `SOUNDKIT` full panel parity | All `38` panel rows passed; all per-panel `lua-errors.json` files have length `0`; screenshots and frame dumps refreshed | `target/mists-local-completion-audit/panel-parity-after-soundkit.log`; artifacts under `target/mists-panel-parity/` |
| Post-CatalogShop `SOUNDKIT` saved-vars full panel parity | All `38` panel rows have current SavedVariables-backed evidence with per-panel `lua-errors.json` length `0`; the resumed focused checks passed the final `nameplates`, `loot`, and `game-menu-options` rows | `target/mists-local-completion-audit/panel-parity-with-saved-vars-after-soundkit.log`; artifacts under `target/mists-local-saved-vars-panel-parity/` and focused final-row artifacts under `target/mists-local-saved-vars-panel-parity-focused/` |
| Post-Spellbook `CastSpell(slot, bookType)` focused panel parity | Spellbook/professions row passed with and without normal SavedVariables after the legacy spellbook cast fix | Artifacts under `target/mists-focused-spellbook-professions-after-castspell/base/` and `target/mists-focused-spellbook-professions-after-castspell/with-saved-vars/` |
| Post-Spellbook `CastSpell(slot, bookType)` startup regression check | Base Mists `lua-errors` length `0`; installed-addon startup matrix `passed: 9`, `failed: 0`, with all addon `lua-errors.json` files length `0` | `target/mists-local-completion-audit/base-lua-errors-after-castspell.json`; `target/mists-local-completion-audit/installed-addon-startup-after-castspell.log` |
| Post-Spellbook `CastSpell(slot, bookType)` live connected-GUI smoke | Passed idle HUD, specialization Learn-to-talents, Spellbook micro-button, Store micro-button, and the remaining visible micro-menu probes after the legacy spellbook cast fix | Artifacts under `target/mists-live-gui-smoke-after-castspell/` |
| Post-Spellbook `CastSpell(slot, bookType)` addon Spellbook sample | `BlizzMove` with normal SavedVariables passed the Spellbook/professions panel row; per-panel `lua-errors` length `0`, root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/blizzmove-spellbook-with-saved-vars-after-castspell/BlizzMove/spellbook-professions/` |
| Post-Spellbook `CastSpell(slot, bookType)` full panel parity | All `38` panel rows passed after the legacy spellbook cast fix; all per-panel `lua-errors.json` files have length `0`; screenshots and frame dumps refreshed | `target/mists-local-completion-audit/panel-parity-after-castspell.log`; artifacts under `target/mists-panel-parity-after-castspell/` |
| Post-Spellbook `CastSpell(slot, bookType)` saved-vars full panel parity | All `38` panel rows passed with normal SavedVariables after the legacy spellbook cast fix; all per-panel `lua-errors.json` files have length `0`; screenshots and frame dumps refreshed | `target/mists-local-completion-audit/panel-parity-with-saved-vars-after-castspell.log`; artifacts under `target/mists-panel-parity-with-saved-vars-after-castspell/` |
| Post-pet UI state guard focused Character panel parity | Character panel row passed with and without normal SavedVariables after backing `HasPetUI()` with simulator pet action state; both per-panel `lua-errors.json` files have length `0` | Artifacts under `target/mists-character-after-pet-ui-guard/base/` and `target/mists-character-after-pet-ui-guard/with-saved-vars/` |
| Post-pet UI state guard startup regression check | Base Mists `lua-errors` length `0`; installed-addon startup matrix `passed: 9`, `failed: 0`, with `0` addon-induced errors for every installed Mists addon | `target/mists-pet-ui-startup-regression/base-lua-errors.json`; `target/addon-harness/*-lua-errors.json` |
| Post-pet open-path focused addon Character panel matrix | All `9` installed Mists addons passed the Character panel row with normal SavedVariables after the real open-path `PET_UI_UPDATE` fix; every per-addon Character `lua-errors.json` file has length `0` | Artifacts under `target/mists-character-addon-panel-after-pet-ui-open-path-fix/` |
| Post-pet open-path focused Character panel parity | Base Mists `lua-errors` length `0`; Character panel row passed with and without normal SavedVariables after startup began firing `PET_UI_UPDATE`; both per-panel Character `lua-errors.json` files have length `0` | `target/mists-pet-open-path-refresh/base-lua-errors.json`; artifacts under `target/mists-character-after-pet-open-path-fix/base/` and `target/mists-character-after-pet-open-path-fix/with-saved-vars/` |
| 2026-05-16 saved-vars panel artifact refresh | All `38` panel rows passed with normal SavedVariables; per-panel `lua-errors.json`, dump-tree, and screenshot artifacts refreshed under the final local-audit root | `target/mists-final-local-audit/panel-parity-with-saved-vars/` |
| 2026-05-16 saved-vars installed-addon startup matrix | `passed: 9`, `failed: 0`; every installed Mists addon row reported `0` total and `0` addon-induced errors with normal SavedVariables enabled | `target/addon-harness/*-with-saved-vars-lua-errors.json` |
| 2026-05-16 live connected-GUI smoke | Passed idle HUD, specialization Learn-to-talents, Store, Collections, Game Menu, and the remaining visible micro-menu probes through real `wow-cli` input dispatch | `target/mists-live-gui-smoke-current/` |

This audit is intentionally local and non-release: it uses debug `wow-sim` /
`wow-cli` binaries and does not run the release-proof wrapper. Its purpose is to
confirm the current working tree still satisfies the core Mists parity gates
before adding or promoting any narrower follow-up task.

The only intentionally bounded lane in this local audit is installed-addon
panel validation: it confirms all 9 installed Mists addon rows are present and
resolvable, while the expensive full installed-addon panel screenshot matrix
remains deliberately outside this local completion pass. The retained
non-release installed-addon panel parity sample below strengthens addon-panel
evidence without reintroducing release-proof or CI texture work.

## Local Installed-Addon Panel Sample

Latest bounded local sample: 2026-05-14 on the Mists rollout branch, using
debug `wow-sim` plus the installed `BlizzMove` and `DeModal` UI-mutating addons
under test.

| Addon | Panel row | Result | Artifact |
|---|---|---|---|
| `BlizzMove` | Talents and glyphs | Passed; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-talents.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-talents/BlizzMove/talents-glyphs/` |
| `BlizzMove` | Action bars, micro menu, bag bar, status bars | Passed; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-action-bars.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-action-bars/BlizzMove/action-bars/` |
| `BlizzMove` | Store, CatalogShop, WowToken, and SimpleCheckout | Passed; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-store-commercial.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-store-commercial/BlizzMove/store-commercial/` |
| `BlizzMove` + normal SavedVariables | Store, CatalogShop, WowToken, and SimpleCheckout | Passed; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-store-commercial-with-saved-vars.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-store-commercial-with-saved-vars/BlizzMove/store-commercial/` |
| `BlizzMove` + normal SavedVariables | Character panel: paperdoll, stats, titles, equipment manager | Passed after the pet-tab open-path fix; per-panel `lua-errors` length `0`, visible `CharacterFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-character-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-character-with-saved-vars-after-scope-guard/BlizzMove/character/` |
| `BlizzMove` + normal SavedVariables | Spellbook and professions | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `SpellBookFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-spellbook-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-spellbook-with-saved-vars-after-scope-guard/BlizzMove/spellbook-professions/` |
| `BlizzMove` + normal SavedVariables | Quest log and objective tracker | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `QuestLogFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-quest-log-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-quest-log-with-saved-vars-after-scope-guard/BlizzMove/quest-log/` |
| `BlizzMove` + normal SavedVariables | World map | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `WorldMapFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-world-map-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-world-map-with-saved-vars-after-scope-guard/BlizzMove/world-map/` |
| `BlizzMove` + normal SavedVariables | Auction House: browse, bid, post, cancel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `AuctionFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-auction-house-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-auction-house-with-saved-vars-after-scope-guard/BlizzMove/auction-house/` |
| `BlizzMove` + normal SavedVariables | Mail: inbox, send, attachments, COD | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible Blizzard `MailFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-mail-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-mail-with-saved-vars-after-scope-guard/BlizzMove/mail/` |
| `BlizzMove` + normal SavedVariables | Collections: mounts, pets, toys, heirlooms, transmog | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `CollectionsJournal` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-collections-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-collections-with-saved-vars-after-scope-guard/BlizzMove/collections/` |
| `BlizzMove` + normal SavedVariables | Pet Journal and Battle Pet UI | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible Pet Journal `CollectionsJournal` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-pet-journal-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-pet-journal-with-saved-vars-after-scope-guard/BlizzMove/pet-journal/` |
| `BlizzMove` + normal SavedVariables | Bank, ReagentBank, Void Storage, Guild Bank | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `BankFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-bank-storage-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-bank-storage-with-saved-vars-after-scope-guard/BlizzMove/bank-storage/` |
| `BlizzMove` + normal SavedVariables | Trade window and `TradePlayerInputMoneyFrame` | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `TradeFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-trade-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-trade-with-saved-vars-after-scope-guard/BlizzMove/trade/` |
| `BlizzMove` + normal SavedVariables | TradeSkill panel | Passed after the same trade shard filter also matched TradeSkill; per-panel `lua-errors` length `0`, visible `TradeSkillFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-trade-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-trade-with-saved-vars-after-scope-guard/BlizzMove/trade-skill/` |
| `BlizzMove` + normal SavedVariables | Inspect and guild control LoD panels | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, opener asserted renderable `GuildControlUI`, and visible `InspectFrame` root dump and screenshot were written | `target/mists-local-addon-panel-sample/blizzmove-inspect-guild-control-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-inspect-guild-control-with-saved-vars-after-scope-guard/BlizzMove/inspect-guild-control/` |
| `BlizzMove` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-addon-list-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-addon-list-with-saved-vars-after-scope-guard/BlizzMove/addon-list/` |
| `BlizzMove` + normal SavedVariables | Friends, Who, Guild, Communities, Club Finder | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible Blizzard `FriendsFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-social-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-social-with-saved-vars-after-scope-guard/BlizzMove/social/` |
| `BlizzMove` + normal SavedVariables | PvP UI: HonorFrame, BG queue, Conquest | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `PVPQueueFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-pvp-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-pvp-with-saved-vars-after-scope-guard/BlizzMove/pvp/` |
| `BlizzMove` + normal SavedVariables | LFG, LFR, Raid Browser | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible Blizzard `PVEFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-lfg-lfr-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-lfg-lfr-with-saved-vars-after-scope-guard/BlizzMove/lfg-lfr/` |
| `BlizzMove` + normal SavedVariables | Raid unit frames LoD panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `RaidParentFrame` root dump, seeded Raider rows, and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-raid-unit-frames-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-raid-unit-frames-with-saved-vars-after-scope-guard/BlizzMove/raid-unit-frames/` |
| `BlizzMove` + normal SavedVariables | Arena enemy unit frames LoD panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `ArenaEnemyFrame1` and pet-frame rows, and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-arena-unit-frames-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-arena-unit-frames-with-saved-vars-after-scope-guard/BlizzMove/arena-unit-frames/` |
| `BlizzMove` + normal SavedVariables | Battlefield map LoD panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `BattlefieldMapFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-battlefield-map-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-battlefield-map-with-saved-vars-after-scope-guard/BlizzMove/battlefield-map/` |
| `BlizzMove` + normal SavedVariables | Achievements and Calendar | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `AchievementFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-achievements-calendar-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-achievements-calendar-with-saved-vars-after-scope-guard/BlizzMove/achievements-calendar/` |
| `BlizzMove` + normal SavedVariables | Archaeology panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `ArchaeologyFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-archaeology-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-archaeology-with-saved-vars-after-scope-guard/BlizzMove/archaeology/` |
| `BlizzMove` + normal SavedVariables | Craft panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `CraftFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-craft-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-craft-with-saved-vars-after-scope-guard/BlizzMove/craft/` |
| `BlizzMove` + normal SavedVariables | Class trainer LoD panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `ClassTrainerFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-class-trainer-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-class-trainer-with-saved-vars-after-scope-guard/BlizzMove/class-trainer/` |
| `BlizzMove` + normal SavedVariables | Encounter Journal | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `EncounterJournal` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-encounter-journal-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-encounter-journal-with-saved-vars-after-scope-guard/BlizzMove/encounter-journal/` |
| `BlizzMove` + normal SavedVariables | Challenge mode LoD panel | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `ChallengesFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-challenges-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-challenges-with-saved-vars-after-scope-guard/BlizzMove/challenges/` |
| `BlizzMove` + normal SavedVariables | Currency and Token UI | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `TokenFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-currency-token-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-currency-token-with-saved-vars-after-scope-guard/BlizzMove/currency-token/` |
| `BlizzMove` + normal SavedVariables | Item socketing, reforging, and upgrade LoD panels | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `ItemUpgradeFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-item-services-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-item-services-with-saved-vars-after-scope-guard/BlizzMove/item-services/` |
| `BlizzMove` + normal SavedVariables | NPC service LoD panels: barber and black market | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `BlackMarketFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-npc-services-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-npc-services-with-saved-vars-after-scope-guard/BlizzMove/npc-services/` |
| `BlizzMove` + normal SavedVariables | Macro and key bindings | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-macro-keybindings-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-macro-keybindings-with-saved-vars-after-scope-guard/BlizzMove/macro-keybindings/` |
| `BlizzMove` + normal SavedVariables | Interface options | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-interface-options-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-interface-options-with-saved-vars-after-scope-guard/BlizzMove/interface-options/` |
| `BlizzMove` + normal SavedVariables | Time manager and move pad LoD utilities | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `TimeManagerFrame` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-time-move-utilities-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-time-move-utilities-with-saved-vars-after-scope-guard/BlizzMove/time-move-utilities/` |
| `BlizzMove` + normal SavedVariables | Nameplates | Passed after the scope-limit guard; per-panel `lua-errors` length `0`, visible `MistsNamePlateRenderProbe` root dump and screenshot written | `target/mists-local-addon-panel-sample/blizzmove-nameplates-with-saved-vars-after-scope-guard.log`; artifacts under `target/mists-local-addon-panel-sample/blizzmove-nameplates-with-saved-vars-after-scope-guard/BlizzMove/nameplates/` |
| `BlizzMove` + normal SavedVariables | Loot, group loot, personal loot | Passed after the pet-tab availability refresh; per-panel `lua-errors` length `0`, visible `LootFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/blizzmove-loot-with-saved-vars-after-pet-tab-fix/BlizzMove/loot/` |
| `BlizzMove` + normal SavedVariables | Game menu options | Passed after the Spellbook tab layout fix; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/blizzmove-game-menu-options-with-saved-vars-after-spellbook-tabs/BlizzMove/game-menu-options/` |
| `BlizzMove` + normal SavedVariables | Quest choice LoD dialog | Passed after the Game menu options shard; per-panel `lua-errors` length `0`, visible `QuestChoiceFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/blizzmove-quest-choice-with-saved-vars-after-game-menu-options/BlizzMove/quest-choice/` |
| `DeModal` + normal SavedVariables | Store, CatalogShop, WowToken, and SimpleCheckout | Passed after seeding the CatalogShop looping `SOUNDKIT` constants; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/demodal-store-commercial-with-saved-vars.log`; artifacts under `target/mists-local-addon-panel-sample/demodal-store-commercial-with-saved-vars/DeModal/store-commercial/` |
| `DeModal` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the Interface Options sweep; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/demodal-addon-list-with-saved-vars-after-interface-options-sweep/DeModal/addon-list/` |
| `DeModal` + normal SavedVariables | Character panel: paperdoll, stats, titles, equipment manager | Passed; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/demodal-character-with-saved-vars.log`; artifacts under `target/mists-local-addon-panel-sample/demodal-character-with-saved-vars/DeModal/character/` |
| `DeModal` + normal SavedVariables | Interface options | Passed after the AllTheThings Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/demodal-interface-options-with-saved-vars-after-allthethings-interface-options/DeModal/interface-options/` |
| `DeModal` + normal SavedVariables | LFG, LFR, Raid Browser | Passed after the Leatrix_Plus PvP shard; per-panel `lua-errors` length `0`, visible `PVEFrame` and `GroupFinderFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/demodal-lfg-lfr-with-saved-vars-after-leatrix-plus-pvp/DeModal/lfg-lfr/` |
| `DeModal` + normal SavedVariables | Spellbook and professions | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/demodal-spellbook-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/demodal-spellbook-with-saved-vars-after-castspell/DeModal/spellbook-professions/` |
| `DeModal` + normal SavedVariables | Friends, Who, Guild, Communities, Club Finder | Passed after the Leatrix_Plus Macro/Keybindings shard; per-panel `lua-errors` length `0`, visible `FriendsFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/demodal-social-with-saved-vars-after-leatrix-plus-macro-keybindings/DeModal/social/` |
| `DeModal` + normal SavedVariables | TradeSkill panel | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/demodal-trade-skill-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/demodal-trade-skill-with-saved-vars-after-castspell/DeModal/trade-skill/` |
| `Leatrix_Plus` + normal SavedVariables | Spellbook and professions | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/leatrix-plus-spellbook-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-spellbook-with-saved-vars-after-castspell/Leatrix_Plus/spellbook-professions/` |
| `Leatrix_Plus` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the Leatrix_Maps AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-addon-list-with-saved-vars-after-leatrix-maps-addon-list/Leatrix_Plus/addon-list/` |
| `Leatrix_Plus` + normal SavedVariables | Macro and key bindings | Passed after the AddOn List sweep; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-macro-keybindings-with-saved-vars-after-addon-list-sweep/Leatrix_Plus/macro-keybindings/` |
| `Leatrix_Plus` + normal SavedVariables | Interface options | Passed after the AllTheThings Achievements/Calendar shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-interface-options-with-saved-vars-after-allthethings-achievements/Leatrix_Plus/interface-options/` |
| `Leatrix_Plus` + normal SavedVariables | PvP UI: HonorFrame, BG queue, Conquest | Passed after the Leatrix_Maps Battlefield Map shard; per-panel `lua-errors` length `0`, visible `PVPQueueFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-pvp-with-saved-vars-after-leatrix-maps-battlefield-map/Leatrix_Plus/pvp/` |
| `Leatrix_Plus` + normal SavedVariables | TradeSkill panel | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/leatrix-plus-trade-skill-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/leatrix-plus-trade-skill-with-saved-vars-after-castspell/Leatrix_Plus/trade-skill/` |
| `AllTheThings` + normal SavedVariables | Collections: mounts, pets, toys, heirlooms, transmog | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/allthethings-collections-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/allthethings-collections-with-saved-vars-after-castspell/AllTheThings/collections/` |
| `AllTheThings` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the DeModal AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/allthethings-addon-list-with-saved-vars-after-demodal-addon-list/AllTheThings/addon-list/` |
| `AllTheThings` + normal SavedVariables | Achievements and Calendar | Passed after the Spellbook tab label guard; per-panel `lua-errors` length `0`, visible `AchievementFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/allthethings-achievements-calendar-with-saved-vars-after-spellbook-label-guard/AllTheThings/achievements-calendar/` |
| `AllTheThings` + normal SavedVariables | Currency and Token UI | Passed after the DeModal LFG/LFR shard; per-panel `lua-errors` length `0`, visible `TokenFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/allthethings-currency-token-with-saved-vars-after-demodal-lfg-lfr/AllTheThings/currency-token/` |
| `AllTheThings` + normal SavedVariables | Encounter Journal | Passed after the Auctionator Bank/Storage shard; per-panel `lua-errors` length `0`, visible `EncounterJournal` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/allthethings-encounter-journal-with-saved-vars-after-auctionator-bank-storage/AllTheThings/encounter-journal/` |
| `AllTheThings` + normal SavedVariables | Interface options | Passed after the SimpleItemLevel Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/allthethings-interface-options-with-saved-vars-after-simpleitemlevel-interface-options/AllTheThings/interface-options/` |
| `AllTheThings` + normal SavedVariables | TradeSkill panel | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/allthethings-trade-skill-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/allthethings-trade-skill-with-saved-vars-after-castspell/AllTheThings/trade-skill/` |
| `Auctionator` + normal SavedVariables | Auction House: browse, bid, post, cancel | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/auctionator-auction-house-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/auctionator-auction-house-with-saved-vars-after-castspell/Auctionator/auction-house/` |
| `Auctionator` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the AllTheThings AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/auctionator-addon-list-with-saved-vars-after-allthethings-addon-list/Auctionator/addon-list/` |
| `Auctionator` + normal SavedVariables | Bank, ReagentBank, Void Storage, Guild Bank | Passed after the DeModal Social shard; per-panel `lua-errors` length `0`, visible `BankFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/auctionator-bank-storage-with-saved-vars-after-demodal-social/Auctionator/bank-storage/` |
| `Auctionator` + normal SavedVariables | Interface options | Passed after the Plater Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/auctionator-interface-options-with-saved-vars-after-plater-interface-options/Auctionator/interface-options/` |
| `Auctionator` + normal SavedVariables | Mail: inbox, send, attachments, COD | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/auctionator-mail-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/auctionator-mail-with-saved-vars-after-castspell/Auctionator/mail/` |
| `Plater` + normal SavedVariables | Nameplates | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/plater-nameplates-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/plater-nameplates-with-saved-vars-after-castspell/Plater/nameplates/` |
| `Plater` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the Leatrix_Plus AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/plater-addon-list-with-saved-vars-after-leatrix-plus-addon-list/Plater/addon-list/` |
| `Plater` + normal SavedVariables | Interface options | Passed after the Leatrix_Plus Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/plater-interface-options-with-saved-vars-after-leatrix-plus-interface-options/Plater/interface-options/` |
| `Plater` + normal SavedVariables | Action bars, micro menu, bag bar, status bars | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/plater-action-bars-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/plater-action-bars-with-saved-vars-after-castspell/Plater/action-bars/` |
| `Leatrix_Maps` + normal SavedVariables | World map | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/leatrix-maps-world-map-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/leatrix-maps-world-map-with-saved-vars-after-castspell/Leatrix_Maps/world-map/` |
| `Leatrix_Maps` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the DialogueUI AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-maps-addon-list-with-saved-vars-after-dialogueui-addon-list/Leatrix_Maps/addon-list/` |
| `Leatrix_Maps` + normal SavedVariables | Battlefield map LoD panel | Passed after the AllTheThings Encounter Journal shard; per-panel `lua-errors` length `0`, visible `BattlefieldMapFrame` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-maps-battlefield-map-with-saved-vars-after-allthethings-encounter-journal/Leatrix_Maps/battlefield-map/` |
| `Leatrix_Maps` + normal SavedVariables | Interface options | Passed after the Auctionator Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/leatrix-maps-interface-options-with-saved-vars-after-auctionator-interface-options/Leatrix_Maps/interface-options/` |
| `Leatrix_Maps` + normal SavedVariables | Quest log and objective tracker | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/leatrix-maps-quest-log-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/leatrix-maps-quest-log-with-saved-vars-after-castspell/Leatrix_Maps/quest-log/` |
| `DialogueUI` + normal SavedVariables | Quest choice LoD dialog | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/dialogueui-quest-choice-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/dialogueui-quest-choice-with-saved-vars-after-castspell/DialogueUI/quest-choice/` |
| `DialogueUI` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the Auctionator AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/dialogueui-addon-list-with-saved-vars-after-auctionator-addon-list/DialogueUI/addon-list/` |
| `DialogueUI` + normal SavedVariables | Interface options | Passed after the Leatrix_Maps Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/dialogueui-interface-options-with-saved-vars-after-leatrix-maps-interface-options/DialogueUI/interface-options/` |
| `DialogueUI` + normal SavedVariables | Quest log and objective tracker | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/dialogueui-quest-log-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/dialogueui-quest-log-with-saved-vars-after-castspell/DialogueUI/quest-log/` |
| `SimpleItemLevel` + normal SavedVariables | Character panel: paperdoll, stats, titles, equipment manager | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/simpleitemlevel-character-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/simpleitemlevel-character-with-saved-vars-after-castspell/SimpleItemLevel/character/` |
| `SimpleItemLevel` + normal SavedVariables | AddOn list and UI management LoD panels | Passed after the Plater AddOn List shard; per-panel `lua-errors` length `0`, visible `AddonList` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/simpleitemlevel-addon-list-with-saved-vars-after-plater-addon-list/SimpleItemLevel/addon-list/` |
| `SimpleItemLevel` + normal SavedVariables | Interface options | Passed after the DialogueUI Interface Options shard; per-panel `lua-errors` length `0`, visible `SettingsPanel` root dump and screenshot written | Artifacts under `target/mists-local-addon-panel-sample/simpleitemlevel-interface-options-with-saved-vars-after-dialogueui-interface-options/SimpleItemLevel/interface-options/` |
| `SimpleItemLevel` + normal SavedVariables | Inspect and guild control LoD panels | Passed after the legacy `CastSpell(slot, bookType)` fix; per-panel `lua-errors` length `0`, root dump and screenshot written | `target/mists-local-addon-panel-sample/simpleitemlevel-inspect-guild-control-with-saved-vars-after-castspell.log`; artifacts under `target/mists-local-addon-panel-sample/simpleitemlevel-inspect-guild-control-with-saved-vars-after-castspell/SimpleItemLevel/inspect-guild-control/` |

The full installed-addon screenshot matrix remains deferred locally because it
is the expensive 9-addon by 38-panel release-proof-style lane. This sample keeps
addon-panel evidence moving by covering every panel slug once under BlizzMove
with normal SavedVariables enabled, plus targeted rows under the remaining
installed addons for data-heavy, auction-focused, nameplate, map, dialogue, and
item-level integrations, without adding CI texture requirements or rerunning the
release-proof wrapper. Do not run the full installed-addon screenshot matrix as
routine local proof until the runner is optimized for reliable resume markers
and shorter wall-clock time.

## Validation Scope Limits

The full installed-addon screenshot matrix remains a validation scope limit for
local runs. The bounded installed-addon samples prove selected panels under each
installed addon with normal SavedVariables enabled; they are not proof that every
installed-addon panel screenshot has been exercised locally. Treat the full
matrix as lower-priority, perf-gated evidence unless a specific addon/panel
failure needs a targeted shard.

### Bounded Sample Coverage Audit

The installed Mists addon manifest currently contains nine rows. Each row now
has at least one bounded panel sample with normal SavedVariables enabled:

| Addon | SavedVariables panel evidence |
|---|---|
| `AllTheThings` | Collections, AddOn List, Achievements/Calendar, Currency/Token, Encounter Journal, Interface Options, TradeSkill |
| `Auctionator` | Auction House, AddOn List, Bank/Storage, Interface Options, Mail |
| `BlizzMove` | All 38 panel slugs |
| `DeModal` | Store/CatalogShop, AddOn List, Character, Interface Options, LFG/LFR, Spellbook/professions, Social, TradeSkill |
| `DialogueUI` | Quest choice, AddOn List, Interface Options, Quest log |
| `Leatrix_Maps` | World Map, AddOn List, Battlefield Map, Interface Options, Quest log |
| `Leatrix_Plus` | Spellbook/professions, AddOn List, Macro/Keybindings, Interface Options, PvP, TradeSkill |
| `Plater` | Nameplates, AddOn List, Interface Options, Action bars |
| `SimpleItemLevel` | Character, AddOn List, Interface Options, Inspect/Guild Control |

Local enforcement now exists in
`tests/mists_panel_parity_runner.rs::bounded_saved_vars_addon_samples_cover_installed_mists_addons`:
the checker compares the installed Mists addon manifest rows against the
SavedVariables sample rows recorded above and fails when a future addon lacks at
least one retained saved-vars panel sample.

## Lane Logs

The proof has no SavedVariables rows since 2026-12-26. They read the WTF folder of
the user, so the result depended on one account. Fixture data proves little here:
`Blizzard_RaidUI` is the only stock Mists addon that declares saved variables.
Tests of the loader cover SavedVariables, and `mists-panel-parity.sh
--with-saved-vars` still runs the panels with them by hand. Older results in this
file that name SavedVariables are history.

All lane logs live under `target/mists-release-proof/logs/`:

| Lane | Log path |
|---|---|
| Release build | `target/mists-release-proof/logs/build-release.log` |
| Base `lua-errors` baseline | `target/mists-release-proof/logs/baseline-lua-errors.log` |
| Installed addon startup matrix | `target/mists-release-proof/logs/installed-addon-matrix.log` |
| Base panel parity and visual comparison | `target/mists-release-proof/logs/panel-parity-and-visual-comparison.log` |
| Installed addon panel matrix | `target/mists-release-proof/logs/installed-addon-panel-matrix.log` |
| Connected GUI micro-menu smoke | `target/mists-release-proof/logs/live-gui-smoke.log` |
| Interaction audit | `target/mists-release-proof/logs/interaction-audit.log` |
| Artifact completeness | `target/mists-release-proof/logs/artifact-completeness.log` |

The base `lua-errors` JSON snapshot for the proof run is
`target/mists-release-proof/mists-release-lua-errors.json`; the passing value
equals `docs/baselines/mists-lua-errors.json` (`scripts/check-mists-lua-errors.sh`).

## Panel Artifact Directories

Every panel row in `docs/baselines/mists-panels.md` has two parallel artifact
trees in the full proof:

| Matrix | Directory pattern | Contents per panel slug |
|---|---|---|
| Base panel parity | `target/mists-release-proof/panel-parity/<slug>/` | `open.lua`, `lua-errors.json`, `lua-errors.stderr`, `dump-tree.txt`, `dump-tree.stderr`, `screenshot.webp`, `screenshot.stdout`, `screenshot.stderr` |
| Installed addon panel parity | `target/mists-release-proof/addon-panel-parity/<addon>/<slug>/` | Same per-panel files with one installed Mists addon enabled. |

Panel slugs are the artifact slugs already recorded in
`docs/baselines/mists-panels.md`; the latest full proof covered all 37 `Pass`
rows.

## Installed Mists Addon Rows

The full proof uses the `mists` rows from `tools/classic-addon-manifest.tsv`:

| Addon | Source |
|---|---|
| `AllTheThings` | `mists-addon:AllTheThings` |
| `Auctionator` | `mists-addon:Auctionator` |
| `BlizzMove` | `mists-addon:BlizzMove` |
| `DeModal` | `mists-addon:DeModal` |
| `DialogueUI` | `mists-addon:DialogueUI` |
| `Leatrix_Maps` | `mists-addon:Leatrix_Maps` |
| `Leatrix_Plus` | `mists-addon:Leatrix_Plus` |
| `Plater` | `mists-addon:Plater` |
| `SimpleItemLevel` | `mists-addon:SimpleItemLevel` |

`mists-addon:<name>` resolves to the committed fixture under
`tools/classic-addon-fixtures/mists/<name>/`. It resolves to an installed addon
only when `MISTS_ADDON_ROOT` or `WOW_MISTS_ADDON_ROOT` names the addon folder.
Without these variables the harness does not look into the WoW install.
The release proof ignores both variables and stops when `Interface/AddOns` holds
an addon that is not committed, so it gives the same rows on every machine.

The fixtures are small: these rows prove that an addon loads beside the panels,
not that the real addon works. Check the real addons by hand:

```bash
MISTS_ADDON_ROOT=<AddOns folder> scripts/test-classic-addons.sh --profile mists --fail-on-addon-errors
MISTS_ADDON_ROOT=<AddOns folder> scripts/test-mists-addon-panels.sh
```

`scripts/mists-panel-parity.sh --with-addons` runs the panels with all addons
that the simulator finds on this machine.

Latest full-run result: `passed: 9`, `failed: 0` for startup, installed-addon
panel parity, and installed-addon panel parity with SavedVariables.

## CI Upload

The `Test` workflow includes `Mists release proof` as a normal PR/master
validation job. The job uses `scripts/ci-mists-release-proof.sh --skip-clone`
and uploads `target/mists-release-proof/`, including logs, base `lua-errors`
JSON, panel screenshots, and frame dumps.

## GitHub Actions Brief

The GitHub Actions `Mists release proof` job is the CI version of the local
release-profile proof command. It builds release `wow-sim`, `wow-cli`, and
`panel-visual-metrics` for `client-mists`, then runs the `lua-errors`
baseline, installed-addon startup matrix, panel parity with visual comparison,
connected-GUI micro-menu smoke, and interaction audit.

It runs on pull requests, pushes to `master`, and manual `workflow_dispatch`
runs alongside the normal retail and client-profile jobs. This makes the full
Mists parity proof part of the required CI surface instead of a separate
opt-in lane.

The current GitHub-hosted proof job sets `MISTS_PANEL_SIGNAL_ONLY=1` because
the runner does not have a WoW CASC install for texture/font extraction. In
that mode the panel runner still rejects missing roots, Lua errors, empty
render batches, background-only screenshots, and too-small foreground bounding
boxes, but it skips comparison against the asset-rich local
`docs/baselines/mists-panel-visuals.tsv` hashes. Remove that env var once CI has
CASC data available.

If the job fails, inspect the uploaded `mists-release-proof` artifact first.
Start with `logs/<lane>.log`, then open the matching panel or addon directory
for `lua-errors.json`, `dump-tree.txt`, and `screenshot.webp`. Treat the first
failing lane as the next fix target; do not refresh baselines just to hide a
new CI-only `lua-errors`, missing root frame, blank render, or visual-regression
failure.

CI proof dispatch attempts:
`https://github.com/Osso/wow-ui-sim/actions/runs/25824999285`. The target
`Mists release proof` job reached the base panel parity lane, uploaded
`mists-release-proof`, and failed on the first screenshot because the GitHub
runner lacked a headless GPU adapter. Follow-up run
`https://github.com/Osso/wow-ui-sim/actions/runs/25827656815` still failed in
the same screenshot path with `active_backends: 0` under generic Xvfb. The
workflow now installs the Mesa GL/OSMesa runtime packages, enables software
rendering, runs the release-proof script under `xvfb-run`, and forces wgpu to
the GL backend for screenshot capture.

Follow-up dispatch:
`https://github.com/Osso/wow-ui-sim/actions/runs/25832259479`. It used commit
`1dde4bb4` and reached `panel-parity-and-visual-comparison`, then failed on the
first `character` screenshot with `luminance contrast fell from 19063 to 7030`.
The uploaded artifact showed no Lua errors, but the runner had no CASC install
and logged missing character frame textures/icons, so the asset-rich local
visual baseline was not comparable in CI. The workflow now runs the release
proof with signal-only panel visuals until CASC data is available in CI.

Follow-up dispatch:
`https://github.com/Osso/wow-ui-sim/actions/runs/25832774071`. It used commit
`c801aebe`, cleared the signal-only panel visual gate, and was canceled after
the installed-addon panel matrix kept running past the previous failure point.
The uploaded artifact showed the matrix was still progressing through addon
panel rows, so the release proof now adds explicit deadlines to the later
connected-GUI smoke and interaction-audit lanes instead of allowing those lanes
to hang without a lane log.

Passing dispatch:
`https://github.com/Osso/wow-ui-sim/actions/runs/25834559363`. It used commit
`5de67dca`, passed the `Mists release proof` job, and uploaded
`mists-release-proof` at
`https://github.com/Osso/wow-ui-sim/actions/runs/25834559363/artifacts/6985920313`.
The proof ran from `2026-05-14T00:35:20Z` to `2026-05-14T02:29:12Z`.

## Remaining Gaps
- The latest audited Mists panel workflows have no `Missing` rows in
  `docs/baselines/mists-panel-interactions.md`.
- Mists-specific differences remain expected rather than gaps: Pandaria-era
  talents/glyphs, 5.5.4 EditMode-aware interface options, and legacy LoD service frames
  intentionally do not match retail-only workflows one-for-one.
