# Consumer Selection and RED Proof

Lessons learned on 2026-10-23: cached Blizzard source is not proof of a runtime-selected consumer, and a passing consumer boundary is not necessarily producer acceptance. Findings below came from static reachability and test reviews; they do not claim executed RED/GREEN.

## Retail UI audit 63: primary stats, tooltips, and queue entries

Scope: `2af49134fc` against first parent `2b7c881346`. Sources: ui-fix-82 `REPORT.md`, verify-uf82 `VERDICT.md` (§A, §C), and `R88h272-20261130.md` (local handoff evidence).

| Area | Simulator behavior and native limit | Execution evidence |
|---|---|---|
| Paper Doll primary stats | **INFERRED simulator policy:** truncate each gear contribution toward zero before adding it to the modeled stats. The `UnitStat` return layout is unchanged. **VERIFIED (R88h272 Q1, Retail Lua):** `PaperDollFrame_SetStat` formats the effective stat and uses raw results in tooltip arithmetic. Native integrality and the rounding rule for fractional gear contributions are **UNVERIFIED**. | **VERIFIED (candidate, Retail and Forever):** `tests/character_stats.rs` checks sampled player and pet `UnitStat` values and uses the original stat formatter on pooled Strength and Stamina rows. |
| Party tooltip race | **INFERRED simulator policy:** use the active member's modeled race for `UnitRace` and line 3 of `C_TooltipInfo.GetUnit` and `GameTooltip:SetUnit`. When the roster record has no race, use the player's race. **VERIFIED (R88h272 Q2, Retail Lua):** the unit tooltip delegates to the native producer; Lua does not insert `Player`. The native line 3 text is **UNVERIFIED**. | **VERIFIED (candidate, Retail and Forever):** `tests/tooltip_item_spell.rs::test_party_unit_tooltips_print_member_race` compares line 3 with `UnitRace` on `party1`–`party4` and `player`; it does not exercise an absent race. |
| Toy tooltip | [Item-route contract](../../specs/tooltip-item-r80.md) separates known non-toy catalog items from the collected-toy route. | **VERIFIED (candidate, Retail and Forever):** both new `tooltip_toy` cases passed. |
| Achievement hyperlink | [Hyperlink contract](../../specs/tooltip-hyperlink.md) separates the Retail status omission from preservation of the Forever title route. | **VERIFIED (merge, Retail and Forever):** the corrected catalog-backed hyperlink selector passed. |
| Dungeon and Raid Finder categories | [Queue category contract](../../specs/group-finder-queue-availability.md) separates supplied entries from the seeded list. | **VERIFIED (candidate, Retail prefork):** stock category and supplied queue row cases passed. |

**VERIFIED (verify-uf82 §A, §C):** Candidate `d29fd2c409` supplies the stat, party, toy and LFG execution evidence above. The narrower merge run on `2af49134fc` did not repeat those selectors. On the merge, the short Group Loot frame selector and both hover selectors also passed on Retail and Forever. The loot diff selects the profile's button container in the test; it does not change the loot contract. These records do not establish native parity or a selector-by-selector RED result.

## Retail Mount Journal chat links

- VERIFIED (pinned Retail UI): `Blizzard_Collections_Mainline.toc:5–6,10,14–15` selects the Game journal. `Mainline/Blizzard_MountCollection.xml:160` binds the drag-button callback at `Mainline/Blizzard_MountCollection.lua:914–932`. It passes the row's spell ID to the getter and then passes the result unchanged to `ChatFrameUtil.InsertLink` when the macro editor is hidden.
- VERIFIED (70688 producer, R88h244): the first passing display in supplied iterator order is distinct from the journal mount ID. The condition mask controls acceptance, and exactly one matching model relationship permits a later nonzero replacement. See the [link contract](../../specs/retail-mount-journal-link.md) for row provenance and unknown live inputs.
- VERIFIED (70783 Game UI): `Blizzard_Collections_Mainline.toc:16` selects `Shared/Blizzard_PetCollection.xml:3,79–112,136,608–615,1177`. `Blizzard_PetCollection.lua:969–975,1027–1033,1085–1091,1194–1200` passes pet GUIDs to `C_PetJournal.GetBattlePetLink` on four distinct controls. The existing Retail [pet-link producer](../../specs/pet-journal-team-and-ownership.md) matches this path; Forever's by-index link is separate.
- VERIFIED (70783): `Blizzard_SharedXMLBase.toc:32` selects the original `Color.lua:80–88`. It publishes the `C_UIColor.GetColors` list as named colors and codes, so deduplication must occur before that loop. The existing [Retail catalog](../../specs/c-ui-color-get-colors.md) uses main-first insertion and first-winner export.

## Retail equip prompts, choice rewards, and graphics presets

- VERIFIED (Retail 70783): `Blizzard_StaticPopup_Game.toc:3,5–6` allows Game and selects the original `GameDialogDefs.lua:1357–1359` and `Mainline/GameDialogDefs.lua:439–536`. Conversion tests must actually close the popup: `Blizzard_StaticPopup/StaticPopup.lua:288–297,378–383` cancels a reused dialog, so leaving the first dialog visible can clear a second pending conversion. See [equip responses](../../specs/item-equip-by-name.md#retail-confirmation-responses) and [channel invitations](../../specs/local-display-channels.md).
- VERIFIED (Retail 70783): `Blizzard_UIPanels_Game_Mainline.toc:5–6,30–31` selects the choice reward display. `Blizzard_SettingsDefinitions_Shared.toc:3,7` and `Graphics.xml:3` select the original quality callback. R88h240 measured the quest choice and graphics preset result shapes on 70688. See [quest choices](../../specs/quest-log-reward-items.md) and [graphics presets](../../admin-api/video-capabilities.md#retail-graphics-presets).
- VERIFIED (Retail 70783): `Blizzard_TutorialManager.toc:16` selects the Action Bar search at `Blizzard_TutorialHelper.lua:191–208`; the Standard Game bindings select `Bindings_Standard.xml:1166–1173`. R88h224 and the Retail 70688 flyout follow-up verify a Boolean for an existing flyout, a comparison against the first slot ID regardless of override or known flag, and `Error: No flyout found for ID=%i` for a missing flyout. The simulator queries supplied slots and preserves the Forever zero-result miss. INFERRED: local target eligibility and selection. Exact native interaction priorities are UNKNOWN.
## Forever pet bar, possession, and portrait refresh

- **VERIFIED (Forever 70707):** `Blizzard_ActionBar.toc:46–51` selects the Mainline templates and shared handlers. `Shared/PetActionBar.lua:239–255` checks the held kind and sends a pickup request for the destination. `Shared/PossessActionBar.lua:24–33,92–105` uses the first slot for its icon and hover; slot 2 displays Cancel. The simulator makes both first-slot readers use the Forever action slot. See the [cursor contract](../../specs/cursor-model.md#forever-pet-action-cursor) and [pet tooltip contract](../../specs/pet-action-tooltip.md).
- **VERIFIED (Forever 70707):** `Blizzard_UnitFrame.toc:28–34` selects `Mainline/PlayerFrame.lua:119–120,157–158,487–530`; `Blizzard_UIPanels_Game.toc:52–60` selects `Camelot/PaperDollFrame.lua:426–428`. Level updates have separate portrait and visible Character consumers; rest is a flag independent of rested XP. **INFERRED:** The host publishes the documented level and rest payloads after state changes. Native order remains **UNKNOWN** (R88h241).
- **VERIFIED (Forever 70707):** `Blizzard_Collections.toc:28–31` selects `Classic/Blizzard_PetCollection.lua:254–264`, which draws the pet name when no nickname is supplied. R88h239 identifies species 87 as Sprite Darter Hatchling and species 39 as Mechanical Squirrel. The simulator changes only species 87's name, not its art or family.

## Glue creation reset and Retail spatial targeting

- **VERIFIED (runtime-selected consumer):** Retail Glue selects `Blizzard_CharacterCreate.lua:193–221`; Forever Glue selects `Camelot/Blizzard_CharacterCreate.lua:220–271`. Both original `OnShow` handlers reset before updating race and class. See the [selection contract](../../specs/character-create-selection-state.md#new-character-reset) for the measured chooser and supplied data boundary.
- **VERIFIED (runtime-selected consumer):** Retail Game selects `Blizzard_FrameXML/Bindings_Standard.xml:990–1025`. Same-category reuse and fresh spatial ranking are distinct; a caller that only advances through supplied order cannot prove either. See the [targeting contract](../../specs/target-selection-history.md#retail-spatial-nearest-targeting).
## Retail display, social and local action consumers

- **VERIFIED (pinned Retail 70783):** the Standard Game binding selects `Blizzard_FrameXML/Bindings_Standard.xml:1431,1439`. The Game toast/report, slash, popup and spirit routes select `Blizzard_ReportFrameShared/ReportFrameShared.lua:224`, `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1231`, `Blizzard_StaticPopup_Game/GameDialogDefs.lua:2957`, and `Blizzard_FrameXML/GhostFrame.xml:40`.
- **VERIFIED (pinned Retail 70783):** `Blizzard_UnitPopup/Blizzard_UnitPopup.toc:11` selects `Standard/UnitPopupButtons.lua:354`; `Blizzard_NamePlates/Blizzard_NamePlates.toc:17` selects the cursor call in `Blizzard_NamePlates.lua:200`. The load-on-demand mainline Professions TOC selects the order view XML and its ignore-update handler at `Blizzard_ProfessionsCrafterOrderView.lua:466`. The Game Settings definitions load `Graphics.xml`, which selects the option validation at `Graphics.lua:103`.
- **VERIFIED (R88h232, Retail 70688):** the highlight command flips a stored byte. Group lookup checks only the requested category, or instance then home when omitted; supplied identity can match group membership without a resolved unit object. The ignore loop compares GUIDs, not names. The ordinary graphics return path projects one unsigned provider byte as a number. **UNKNOWN:** the numeric supported byte and executable parity in Retail 70783.
- **INFERRED:** the simulator toggles `gxMaximize` and applies the selected window mode, uses supplied cursor art and graphics bytes, and reads supplied GUID ignores separately from display names. Taxi benchmark changes local state. URL, ghost and AFK actions use supplied local state; the simulator does not perform server settlement. **UNKNOWN:** native request acceptance, window gates, and cursor priority beyond the original call.
## Forever Black Market, repair, and original bindings

- **VERIFIED (selected Forever stock Lua, R88h230):** `Blizzard_BlackMarketUI.toc:2–5` selects the bootstrap and XML. `Blizzard_BlackMarketUI_Bootstrap.lua:18–28` registers the interaction; `Blizzard_BlackMarketUI.xml:659,681–685` binds the bid and frame callbacks. `Blizzard_BlackMarketUI.lua:52–68,128–168,225–255` reads writability on show, not on item refresh. The selected `Blizzard_MoneyFrame/Mainline/MoneyInputFrame.lua:53–82` skips `SetNumber` when the gold value is unchanged, so a same-price row can inherit stale Bid state. **INFERRED:** The [simulator lifecycle and validation](../../specs/black-market-state.md) do not change widget notification rules. Native mid-open changes and bid responses are UNKNOWN.
- **VERIFIED (R88h222, 70707):** A cleared alert slot returns one numeric zero. The original `Blizzard_DurabilityFrame/DurabilityFrame.lua:54–98` renders neither `nil` nor `0`; the repair regression therefore checks both the original panel and the getter's result shape. `Blizzard_UIPanels_Game.toc:52–53` selects `Camelot/PaperDollFrame.lua:1741–1764`, which distinguishes broken from empty slots but cannot distinguish one nil from zero results. See [merchant repair](../../specs/forever-merchant-repair.md).
- **VERIFIED (R88h228, 70707):** The self-highlight byte starts at 1 in the executable image and the ordinary toggle flips zero/nonzero. `Bindings_Camelot.xml:1341–1347` reads the toggle and presents a localized On or Off message. **INFERRED:** Use the image default before the first simulator toggle. The live in-game startup value is UNKNOWN. The separate [vocal error path](../../specs/vocal-ui-errors.md#forever-vocal-error-sounds) uses game-message rows, not the highlight setting.

## Retail vehicle, walk and hostile-player bindings

- **VERIFIED (Retail 70783):** `src/loader/addon.rs:406–410,1149–1157` selects `Blizzard_FrameXML/Bindings_Standard.xml` in the Retail Game load. Lines 102–104 toggle walk mode; lines 1014–1019 pass omitted/true to `TargetNearestEnemyPlayer`; lines 1604–1629 dispatch eight vehicle commands. `TargetScriptDocumentation.lua:117–124` declares `reverse`. The other nine legacy globals have 70688 Game publication rows and no matching declaration in the pinned 70783 generated documentation.
- **VERIFIED (Retail 70783):** `Blizzard_UIPanels_Game_Mainline.toc:90–91` selects the original seat indicator. `Blizzard_OverrideActionBar.toc:5–7` selects the original override bar; `OverrideActionBar.lua:77–99,242–244` moves its pitch marker on the angle event. See [vehicle bindings](../../specs/retail-vehicle-bindings.md) for R88h229 evidence, supplied inputs, and native limits.
- **VERIFIED (R88h229, Retail 70688):** walk mode changes before current speed comparison, and the hostile-player selector is distinct from the reverse byte. See [walk/run](../../specs/retail-movement-bindings.md) and [hostile-player selection](../../specs/target-selection-history.md#retail-hostile-player-binding).

## Retail quest, glyph, area query and movement bindings

- **VERIFIED (Retail 70783):** `Blizzard_UIPanels_Game_Mainline.toc:28,75` selects `Mainline/QuestFrame.lua:145–161` and `Mainline/QuestMapFrame.lua:1387–1391`; both call original legacy quest functions. The Retail 70688 publication CSV has `QuestChooseRewardError` and `QuestLogPushQuest` at rows 6203 and 6212 respectively, but these names have no generated declaration in the pinned API documentation. **INFERRED:** the omitted reward choice emits the localized Retail error; a share request resolves the displayed log index against active supplied records, explicit shareability, and party membership. R88h156 mask 8 applies only to Forever. No quest share settlement is implied.
- **VERIFIED (Retail 70783):** `Blizzard_FriendsFrame.toc:7,16` selects `Mainline/FriendsFrame.lua:1700–1708`. `ZoneScriptDocumentation.lua:10` declares `GetAreaText`. **VERIFIED (R88h224, 70688):** current AreaTable key selects a row label, or a non-null empty string on miss. The simulator uses its supplied area ID and the generated 70783 catalog; the hierarchy key policy remains UNKNOWN.
- **VERIFIED (Retail 70783):** `Blizzard_PlayerSpells.toc:26` selects `SpellBook/Blizzard_SpellBookItem.xml:3,41`, whose `Blizzard_SpellBookItem.lua:404–457` predicts glyph appearance until the active cast ends. `retail-12-1-5-70688.csv:5912` publishes `IsCastingGlyph`; no generated declaration was found. **VERIFIED (R88h224, 70688):** an active player cast before the deadline requires SpellEffect 74. The simulator uses its simulation clock and supplied matching spell IDs, independently of pending cursor and attached glyph state.
- **VERIFIED (Retail 70783):** the profile selects `Blizzard_FrameXML/Bindings_Standard.xml` in `src/loader/addon.rs:1075`. The bindings at lines 4–10, 60–66 and 79–87 dispatch seven independent movement actions. `PlayerScriptDocumentation.lua:1569–1572` declares `SitStandOrDescendStart`; the publication CSV includes the other six. **VERIFIED (R88h224, 70688):** start/stop/toggle set/clear/invert one shared autorun bit. **INFERRED:** model manual, autorun, held steering and descent as independent sources of motion; stand/sit on the ground and descend in flight/swimming. Event timing, actual movement input precedence and native eligibility remain UNKNOWN. The simulator has no corresponding 3D movement engine.

## Retail onboarding, guild professions, listings, and collection reads

- **VERIFIED (Retail 70783):** `Blizzard_Tutorials.toc:2–5,12` selects the standard-game interrupt watcher. `Blizzard_Tutorials_RPE.lua:95–120` checks each slotted action before showing the spellbook pointer. `ActionBarFrameDocumentation.lua:794–808` declares the slot query. **VERIFIED (Retail 70688):** A nonzero resolved ID is checked against spell label `5901`; zero bypasses the check. **INFERRED:** The simulator resolves direct spells from live slot assignments. Resolution for other action kinds remains **UNKNOWN**.
- **VERIFIED (Retail 70783):** `Blizzard_Communities_Mainline.toc:5,8` and `CommunitiesMemberList.xml:3` select `CommunitiesMemberList.lua:718–768`. `Blizzard_Professions.toc:3–5,10` and `Blizzard_ProfessionsGuildMemberList.xml:3,19` select `Blizzard_ProfessionsGuildMemberList.lua:58–68`. `GuildInfoDocumentation.lua:237–263` declares both queries. **INFERRED:** A profession click records a GUID and skill-line request. The recipe panel shows a spinner only when the supplied query returns a resolved recipe ID. Neither action delivers a simulated server reply.
- **VERIFIED (Retail 70783):** `Blizzard_GroupFinder_Mainline.toc:6–7,20` selects the class-enumerated tooltip and optional-language checkboxes. The [Group Finder contract](../../specs/lfg-search-results.md) records the distinction between a roster row, a saved selection and a mandatory locale.
- **VERIFIED (Retail 70783):** `Blizzard_EncounterJournal_Mainline.toc:4–8,14–15` selects `Blizzard_EncounterJournal.lua:392–416`. `UIModifiedInstanceDocumentation.lua:11–24,35–44` declares the map lookup. **INFERRED:** A map without a supplied modification has no badge; a supplied row controls the badge and description. The simulator does not infer a rotation.
- **VERIFIED (Retail 70783):** `Blizzard_TransmogShared.toc:2–5` selects the [custom-set import](../../specs/transmog-custom-set-crud.md); `Blizzard_PerksProgram.toc:4,11` selects the [mount-card variants](../../specs/mount-journal-lifecycle.md); `Blizzard_RecruitAFriend.toc:6–8` selects the [claim and refresh controls](../../specs/raf-activity-requests.md). The native mount collector evidence applies to provider rows, not the provider's rule for selecting those rows.

## Forever cast targets, realm policy, minimap, and ping controls

**VERIFIED (Forever 70707):** The [cast bar](../../specs/unit-spell-target-name.md#forever-cast-target-presentation), [social UI](../../specs/forever-skills-social-reads.md), [hybrid minimap](../../specs/hybrid-minimap-display-and-poi-coordinates.md), [Glue selector](../../specs/glue-login-flow.md#forever-realm-mode-selection-and-promo-text), and [ping UI](../../specs/ping-secure-publication.md#forever-public-ping-controls) use different selected routes. The original ping listener is reached through its `Bindings.xml`, not a test-authored command. The minimap loads on demand; the Glue selector does not load on the game screen.

## Game UI portraits and secure unit clicks

- **VERIFIED (pinned consumer selection):** The Character micro button requests live player art on portrait refresh. The original Retail Stable slot instead forwards `petData.displayID` and flips the texture after assignment. See [portrait textures](../../specs/unit-portrait-textures.md) for the distinct TOC and call references.
- **INFERRED:** Resolve unit art by the current GUID and resolve creature art by display ID. The renderer does not derive a portrait from a display ID or a creature name. **UNKNOWN:** Native mask handling and behavior when the requested art is unavailable.
- **VERIFIED (pinned consumer selection):** The original secure unit button tests the active binding type before it dispatches targeting. The [click-binding contract](../../specs/click-binding-interaction-profile.md) records the host profile, the existing default entries, and the limits of native evidence.

## Retail WoW Token confirmations

- **VERIFIED (Retail 70783):** the eager secure Game addon `Blizzard_WowTokenUI/Blizzard_WowTokenUI.toc:2–5` selects `Blizzard_WowTokenUI.xml:3–6,95,156,217,226–231,298–321`. The original Lua handles redemption, confirmation, cancellation, expiry and logout presentation. The auction cases also load the selected `Blizzard_AuctionHouseUI.toc:2,46–47` market-price refresh consumer.
- **VERIFIED (Retail 70688):** `data/project/secure-publication/retail-12-1-5-70688.csv:4740–4754` records flag 3 for the ten selected functions. The Retail 70783 generated docs contain no declarations for those functions. The original cleanup at `Blizzard_EnvironmentCleanup/EnvironmentCleanup.lua:224,272–274` removes the ordinary namespace and redemption aliases; the secure dialogs still use them. The simulator copies existing alias values into the secure environment.
- **INFERRED:** [Retail token confirmations](../../specs/retail-wow-token-confirmations.md) use one supplied auction quote or pending redemption. The host supplies stock, subscription and game time; a local confirmation records a response but does not execute a server transaction. **UNKNOWN:** original no-result behavior, request timing, expiry checks, and fulfillment rules.

## Retail console, cinematics, campaign lore, report sender, and expansion locks

- **VERIFIED (Retail 70783):** `Blizzard_Console.toc:5,9–10` selects `Blizzard_Console.lua:335–343,404–406`. The original console writes through the CVar registry and lists name matches through Control-Tab; [console commands](../../specs/console-command-catalog.md) separates Retail consumption from Forever R88h202 native observations.
- **VERIFIED (Retail 70783):** `Blizzard_GlueXML_Mainline.toc:6–7,24–25,71–72` selects `Mainline/CinematicsMenu.lua:162–252` and `Mainline/CharacterSelect/CharacterSelectListElements.lua:1230–1232`. The [movie download model](../../specs/performance-download-observations.md) keeps transfer state, prior bytes, and playback readiness distinct. The [expansion lock](../../specs/expansion-display-catalog.md) reads account ownership, not character expansion.
- **VERIFIED (Retail 70783):** `Blizzard_UIPanels_Game_Mainline.toc:55,69–70` selects `Mainline/ItemRefHandlers.lua:226–235` and `Mainline/CampaignOverview.lua:23–52,101–113`. The [retained-line model](../../specs/chat-line-retention.md) supplies sender GUID and name independently of message text. The [campaign lore contract](../../specs/campaign-state.md) records the boundary between a supplied lore response and progression.
- **VERIFIED (Retail 70783):** Although `Blizzard_FrameXML.toc:60` admits `PVPHonorSystem.lua`, the local `rewardPackID = nil` at line 264 prevents calls at lines 266–270. `CinematicsMenu.lua:22–24` defines an unused `IsMovieEntryReadable` helper; the selected menu does not call it. Neither path is claimed as runtime coverage.

## Forever console, difficulty, skills, social, and referral consumers

- **VERIFIED (Forever 70707):** `Blizzard_Console.toc:9–10` selects the original console; `Blizzard_UnitPopup.toc:17` and `Blizzard_UnitPopupShared.toc:9` select the dungeon and raid click paths; `Blizzard_UIPanels_Game.toc:71–72` selects the Camelot Skills pane; `Blizzard_FriendsFrame.toc:15–19` selects the Camelot Friends frame. `Blizzard_RecruitAFriend.toc:6–8` selects the in-game reward and recruitment routes.
- **VERIFIED (R88h202):** The [glancing and social contracts](../../specs/forever-skills-social-reads.md) record the supplied native mode/class inputs and the stored tooltip flag. The [console contract](../../specs/console-command-catalog.md) distinguishes full-name execution from substring listing. The [RAF contract](../../specs/raf-activity-requests.md) separates pending local requests from settlement. The [difficulty contract](../../specs/forever-difficulty-info.md) distinguishes a local menu choice from an instance transition.

## Checkout DPI, profession selection, and unit spell clicks

- **VERIFIED (selected Retail and Forever UI):** `Blizzard_SimpleCheckout.toc:2–8` loads the secure size calculation (`Blizzard_SimpleCheckout.lua:113–132`). It consumes the DPI multiplier and physical screen size separately. See [display metrics](../../specs/display-metrics.md#backend-dpi-scale) for the R88h204 ratio and zero-size rule.
- **VERIFIED (selected Retail UI):** `Blizzard_ProfessionsBook.toc:2–7` loads the original check-button producer at `Blizzard_ProfessionsBook.lua:281–290`. It calls the selected-item query for the displayed slot. Forever's TOC selects a Camelot overlay with a different implementation; the shared file alone does not prove Forever applicability. See [profession selection](../../specs/profession-spell-selection.md).
- **VERIFIED (selected Retail and Forever UI):** `Blizzard_FrameXML.toc:34` (Retail) and `:35` (Forever) load `SecureTemplates.lua`, whose original handler calls `ExecuteBinding` at lines 856 and 853 respectively. The editor's conflict removal is not evidence of native execution precedence. See the [click-binding contract](../../specs/click-binding-interaction-profile.md#spell-click-evidence).

## Forever trade and mail consumer state

**VERIFIED (70707):** The original Trade and Mail controls distinguish accepted Cancel from closing, and distinguish body reads, copy eligibility and a successful copy. The simulator previously omitted the Cancel API on Forever, treated body reads as projections, and inferred the copied flag from unrelated payload fields. See the [trade](../../specs/trade-slot-notification.md) and [mail](../../specs/mail-claim.md) contracts for R88h203 evidence and selected TOC and Lua/XML call sites.

**INFERRED:** The copy receipt uses Plain Letter from the pinned catalog and keeps its text with the owned item. **UNKNOWN:** Whether the native merchant hover selects the sell-price line for the two audited items; R88h203 establishes stack arithmetic only after the producer path is selected.

## Retail LFG reward, status and backfill consumers

- **VERIFIED (Retail selected TOCs):** `Blizzard_GroupFinder_Mainline.toc:12–15` selects the reward click, ready popup, and role restriction tooltip. `Blizzard_QueueStatusFrame_Mainline.toc:7–8` selects the battleground title and suspended player text. See [reward links](../../specs/lfg-legacy-reward-links.md) and [queue presentation](../../specs/lfg-role-check-presentation.md).
- **VERIFIED (Retail 70688, R88h197):** the backfill read returns four results. `Shared/LFGFrame.lua:2154` reads three, so the cover assertion cannot verify result four. An independent assertion checks the [classification](../../specs/lfg-backfill-eligibility.md) without treating it as UI output. The continue dialog calls the request without checking its result.
- **VERIFIED (Retail and Forever selected TOCs):** `Blizzard_RecruitAFriend.toc:6–8` selects the requirement tooltip, reward button, and generate-link button. See the [RAF contract](../../specs/raf-activity-requests.md). The button's 0.3-second update is not evidence of server settlement.

## Broadcaster, World Map emote, and character-name feedback

- **VERIFIED:** Retail `Blizzard_Game_Mainline.toc:13–14` selects the handlers in `Mainline/EventRouting.lua:115` and `Mainline/EventImplementation.lua:900,911–913`. Forever `Blizzard_Game.toc:11–16` additionally selects Camelot overlays, which do not replace this route (`Mainline/EventImplementation.lua:910,921–923`). The original broadcaster TOC at lines 3 and 5 makes the body load-on-demand and selects its bootstrap. The simulator's implicit ordering edge formerly promoted its full body. The [restriction contract](../../specs/outgoing-addon-chat-restriction.md) keeps the bootstrap before `Blizzard_Game` and the relay body behind `VARIABLES_LOADED`.
- **VERIFIED:** Retail `Blizzard_WorldMap_Mainline.toc:13` selects XML, which loads common Lua at line 3; Forever's TOC lines 20–22 select common Lua, a Camelot overlay and XML. The original handlers make the calls at Retail `Blizzard_WorldMap.lua:359,381` and Forever `:386,408`. R88h199 distinguishes requests from server acknowledgement; see [World Map emotes](../../specs/chat-text-emote-feedback.md#world-map-emote-requests).
- **VERIFIED:** `Blizzard_CharacterCreate.toc:2–6` selects the Retail Glue XML and Lua. The XML's widget at lines 475,489,497 reaches `Blizzard_CharacterCreate.lua:2109–2126,2145–2169` for the [localized rejection tooltip](../../specs/character-name-validation.md). The selected Forever Camelot handler uses `IsFullNameValid`, not `IsCharacterNameValid`.

## Forever basic service consumers

- **VERIFIED (Forever cache selection):** `Blizzard_CombatLog.toc:3–8` selects the original quick filters and depends on the processor. `Blizzard_CombatLogBase.toc:10` selects the color lookup. `Blizzard_DeprecatedCombatLog.toc:5–8` selects the original clear alias, whose event reaches the chat driver. See [command and history contracts](../../specs/combat-log-history-state.md).
- **VERIFIED (Forever cache selection):** `Blizzard_SocialUI.toc:5,10–11` selects the original tab filter; `Blizzard_UIPanels_Game.toc:147` selects the player link handler; `Blizzard_BuffFrame.toc:7–10` selects the original warning handler; and `Blizzard_NewPlayerExperience.toc:7,19` selects the Camelot tutorial buttons and overrides. See [the host inputs](../../specs/forever-basic-service-reads.md).
- **VERIFIED (Forever cache selection):** `Blizzard_ChatFrame.toc:22–23` selects the original narration handler and controls. See [the language comparison](../../specs/c-factory-cf2-tts.md#narration-language) and the R88h196 evidence limits.

## Runtime-selected consumers

`data/blizzard/blizzard-ui-files/<profile>.txt` defines synchronized cache inputs, not the implementation selected for a run. Trace the selected TOC, its filters/substitutions, and XML/Lua chain before claiming consumer applicability:

- `src/loader/mod.rs`: `find_toc_file`, `active_profile_toc_suffixes` and `select_profile_specific_toc_suffix` select TOC flavor; `discover_blizzard_addon_toc_pools_for_screen` applies screen/game-type restrictions and separates startup roots from the dependency/LoD pool.
- `src/toc/mod.rs`: `ParsedFileEntries::push_file_entry` applies `is_allowed_game_type`, substitutes `family_subdir`/`game_subdir`, then uses `selected_file_path`. `TocFile::is_game_type_restricted` handles addon-level restrictions.
- `src/loader/addon.rs`: `load_addon_files` visits parsed entries subject to phase, profile and environment checks. Selected source still needs a callable consumer path and its prerequisites.

**Forever StableUI:** `Blizzard_StableUI/Blizzard_StableUI.toc` selects `[Game]/Blizzard_StableUI.lua` and XML; `[Game]` resolves to `Camelot`. The selected Camelot implementation never calls `C_StableInfo.GetActivePetList`. The cached Standard implementation does, but is unselected. Its top-level arithmetic requires `PetConsts.STABLED_PETS_FIRST_SLOT_INDEX` and `EXTRA_PET_STABLE_SLOT`, absent from Forever's `PetConsts`; whole-file execution is therefore predicted to fail before that consumer. This was not runtime-tested. Do not force-load Standard or substitute modern constants to manufacture a Forever gap.

The upgrade/store audit found the same trap: cached Mainline upgrade calls were not selected on Mists/Era/Anniversary, and cached shared secure-store source was absent from the selected Retail/PTR/Forever TOC.

## Retail and Forever quest map observations

**VERIFIED (Retail 70783; Forever 70707):** The selected World Map TOCs include the event-overlay XML and depend on `Blizzard_SharedMapDataProviders`. The provider TOCs include the quest-offer and dragonriding race files. The world map registers all three providers. The death-release pin is inside a block comment in `DeathMapDataProvider.lua`; TOC selection does not make its call reachable.

**VERIFIED (Retail RED):** The original chapter, task tooltip, and world-quest highlight consumers call absent APIs. The map offer and filter selectors are coupled: the missing quest-line request or lookup can prevent the filter from seeing any row. The [quest map provider contract](../../specs/quest-map-provider-inputs.md) separates the supported inputs from INFERRED native policies (R88h139 and R88h143).

## Retail task quests and gossip option consumers

**VERIFIED (R88h172, pinned Retail UI):** The quest reward UI walks the mixed list of item and currency choices before it assigns currency-only button IDs. Its currency query uses the mixed choice ordinal, not the button ID. The original map separately checks task activity for each ID returned by `GetThreatQuests`. The [task contract](../../specs/task-quest-interactions.md) records the native limits and the independent map and reward inputs. The preload command does not imply a `QUEST_DATA_LOAD_RESULT` notification; the original quest callback listener pairs that event with `RequestLoadQuestByID`.

**VERIFIED (R88h172, pinned Retail UI):** The original gossip row passes `orderIndex`, while the confirmation popup passes `gossipOptionID`. The Torghast picker requests refresh and handles `GOSSIP_OPTIONS_REFRESHED` on a separate branch. The [gossip contract](../../specs/gossip-option-requests.md) keeps host requests distinct from supplied dialog replies. Native delivery order is UNKNOWN.

## Retail visibility, color and error audio

- **VERIFIED (70783):** `Blizzard_UIFrameManager.toc:1–4` loads its Lua and XML in the game. `Blizzard_Tutorials.toc:4–5,18–19` selects the manager dependency and the original interrupt tutorial. The manager reads `GetFrameVisibilityState` at registration and during `FRAME_MANAGER_UPDATE_ALL` (`Blizzard_UIFrameManager.lua:11–19,29–54`). Its query now reads a [supplied decision](../../specs/managed-frame-visibility.md), not widget state. **INFERRED (R88h138, older native evidence):** unsupplied types are hidden.
- **VERIFIED (70783):** `Blizzard_CombatLogBase.toc:3–10` selects `CombatLogUtil.lua`, whose color lookup at lines 20–27 uses `DoesObjectMatchFilter`. The old any-overlap producer selected the player color for a pet with shared affiliation, reaction and control. **INFERRED (R88h138):** the [group predicate](../../specs/combat-log-event-filters.md#retail-object-classification) from 70688 also applies to 70783. This does not change whole-event matching.
- **VERIFIED (70783):** `Blizzard_UIErrorsFrame.toc:2–4` selects Mainline `UIErrorsFrame.lua`; its event handler (lines 3–23) reaches `TryDisplayMessage` (lines 146–157) before checking metadata and requesting a vocal sound. The [vocal error contract](../../specs/vocal-ui-errors.md) separates the exact build catalog (R88h135) from host-supplied message metadata and INFERRED lookup rules. Native error-to-voice associations and audio routing are UNKNOWN.

## GameTooltip minimum-width consumer

**VERIFIED (Retail 12.1.5 cache and selected TOCs):** `Blizzard_SharedXML.toc:154` selects `SharedTooltipTemplates.lua`; the original `GameTooltip_InsertFrame` is defined there at line 197. Its line 213 comparison reads `tooltipFrame:GetMinimumWidth()` as one scalar value and may then call `SetMinimumWidth(frameWidth)`. `Blizzard_GameTooltip/Blizzard_GameTooltip_Mainline.toc:5,8` selects `Mainline/GameTooltip.lua`, whose original bodies call the helper at lines 568 and 605.

**PRESERVATION:** this consumer cannot distinguish the corrected two-result getter from the old one-result getter because the comparison observes only the first result. The optional test calls the original helper and checks its width update; it is not a RED selector for getter arity. **VERIFIED (Retail AddOns cache search):** searching `AddFontStrings` found only the generated API declaration at `Blizzard_APIDocumentationGenerated/FrameAPITooltipDocumentation.lua:10`; no runtime-selected Lua caller was found. The direct API test remains producer proof for pair storage, not consumer RED.

**UNKNOWN (R88n.7):** how stored FontString pairs are used by later layout or rendering remains unproved. See the [GameTooltip method contract](../../specs/game-tooltip-methods.md).

## Casting bar secrecy predicate

Retail's `Blizzard_UIPanels_Game_Mainline.toc:6,10` selects `Shared/CastingBarFrame.lua`. Its `IsInterruptable` method calls the locally captured predicate through lines 2 and 5. The consumer test verifies source provenance and the XML-created player bar before exercising both bar types. Its Retail RED is the nil call at line 5. Because both output cases also pass with a constant-false predicate, this is missing-publication and consumer-preservation proof, not proof of a native trigger. The [contract](../../specs/secret-auras.md#casting-and-threat-predicate-surface) records the unknown behavior and validation limits.

## Combat-log processor filter staging

[Filter-record contract](../../specs/combat-log-event-filters.md) separates the original ApplyFilterSettings lifecycle from native event matching. The cached secure Add/Clear declarations provide restriction markers but no argument or return signatures; missing signatures do not establish validation or default values. The staged producer retains opaque requests and exposes a simulator-only snapshot, without interpreting event/mask semantics. Retail/PTR execution is pending; case032/033 remain preservation evidence, not producer acceptance.

Do not classify Forever as inapplicable merely because this TOC says `mainline`: `src/toc/mod.rs::active_game_types` admits both `camelot` and `mainline` for Forever. Its cached CombatLogProcessor TOC selects the same secure Lua file. The current Retail/PTR-only stage does not cover that selected Forever consumer. Mists/Era/Anniversary reject the mainline-only TOC; Wrath also rejects it and has no processor in its cache.

## CF-2 supplied PvP match completion

The [completion contract](../../specs/pvp-match-completion.md) uses the existing `SimState.pvp_catalog.match_completed` snapshot. GREEN's `src/c_api/c_pvp.rs` callback pushes this boolean without mutation; namespace publication checks runtime ACTIVE Retail/PTR inside the backing field's epoch gate. `IsMatchActive` and `HasMatchStarted` remain separate and unchanged. No Forever producer or native lifecycle/default behavior is inferred. The paired RED removes only this callback and registration, retaining all test and documentation bytes.

The unchanged `cf2_pvp_completion` selector invokes the normal XML-created frame's installed script. It checks original method identity and Lua-file provenance, then observes exactly one call to that original method. Incomplete/active/completed/reset snapshots assert all eight actual event registrations, hidden presentation and no new Lua errors. Constant true contradicts snapshot 1; constant false and zero-return/nil no-ops contradict snapshot 3. Missing publication can error at the original completion call. The catalog and locklist selectors are preservation only, not independent producer RED.

This is static staging, not observed RED/GREEN or runtime selection proof. Historical PTR cache evidence predates the current 12.1.7 pin. Future PTR execution must first synchronize and verify a lane-private matching cache and use it in every phase; old cache evidence cannot establish current PTR selection. See the contract for bounded native gaps and the handoff for source-bound replay.

## Retail quest tooltip consumers and host input seams

**VERIFIED (Retail 12.1.5 cache and selected TOCs):** `Blizzard_ObjectiveTracker.toc:10,35` loads `Blizzard_ObjectiveTrackerShared.lua` and `Blizzard_QuestObjectiveTracker.lua`; the original item-button `OnEnter` at `Blizzard_ObjectiveTrackerShared.lua:88-91` calls `SetQuestLogSpecialItem`, and `QuestObjectiveTrackerMixin:OnBlockHeaderEnter` at `Blizzard_QuestObjectiveTracker.lua:116-121` calls `SetQuestPartyProgress`. `Blizzard_UIPanels_Game_Mainline.toc:75` selects `Mainline/QuestMapFrame.lua`, whose original call at line 2198 also uses `SetQuestPartyProgress`. `TooltipDataHandler.lua:536,589` maps these setters to `GetQuestLogSpecialItem` and `GetQuestPartyProgress`; the pinned declarations are `TooltipInfoDocumentation.lua:817,833`.

**VERIFIED (runtime fixture):** `tests/tooltip_quest_party_progress.rs` loads the discovered `Blizzard_ObjectiveTracker` dependency closure, checks the loaded original function sources, and invokes both original hover methods and `GameTooltip` accessors. Party selectors listed one exact test each and failed against the no-value producer at test-seam commit `00ce7a683`; the host-selected item hover also failed against the no-value producer at test commit `1f08da4d0`. Red transcripts and CVar hashes are in the lane handoff evidence.

**VERIFIED (Retail 12.1.5.70688, WM94/R88n.1):** successful party-progress data uses top-level type 24 and quest ID; the optional title row has type 17 and the quest ID; supplied participant headings use type 18 with GUID; status/objective rows use type 8 with `completed`, with optional objective counts and progress percentage. Missing-source and failed-producer paths return exactly zero Lua values.

**VERIFIED (repository):** `QuestPartyProgressSnapshot` is empty by default. The host supplies title, participant headings, row content, colors and the participant marker consumed by `ignoreActivePlayer`; the simulator does not derive a party-progress tree, objective state or active-player identity. The shared tooltip builder serializes the supplied data. **UNKNOWN:** getter-specific native D56 color/instance parity and return arity for a successful zero-row composition are not separately proved. The simulator returns zero values when its supplied snapshot emits no rows.

**VERIFIED (R88n.3/R88n.3a):** the indexed quest resolves through quest-ID request context to a cache record; the primary special-item ID and conditional candidate IDs come from that cache record, then inventory lookup resolves an existing item object. Its tooltip request carries item ID, owner GUID and item GUID. **VERIFIED (repository):** separate empty-by-default host inputs represent index-to-quest context, cache IDs/marker, and the selected inventory object. The producer checks that the selected ID is in the primary field or enabled candidate list and validates its current bag item object before shared composition. It does not model candidate predicates or upstream writers. **UNKNOWN:** cache writers/invalidation and inventory/object creation routes, candidate predicates, and owner-GUID effects in output. Native party/objective state writers also remain UNKNOWN.

**VERIFIED (R88u, Retail 12.1.5.70688):** each pending cache entry stores `QuestRecordDataCallback`, a copied two-word request token and opaque caller context under the quest key; the original quest-log caller supplies an empty extra context and its matched token or zero. **VERIFIED (R88u):** duplicates require matching callback/context; an unmarked incoming token ignores token words, while a marked token also requires both words to match. Arrival invokes entries oldest first with the quest key, saved values and mode 0, then clears them. Unready destruction invokes oldest-first mode 1, then mode 4, and clears the record. **VERIFIED (R88u):** successful mode-0 processing queues argumentless `QUEST_LOG_UPDATE`; the callback does not directly call the tooltip getter or builder.

**VERIFIED (simulator, `tests/tooltip_quest_party_progress.rs`):** explicit host inputs mark readiness and provide record arrival/destruction; the selected `QuestObjectiveItemButtonMixin:OnEnter` consumer hides while unready, shows two distinct supplied items after arrival, queues `QUEST_LOG_UPDATE`, and clears pending callbacks on destruction without a log update. The test does not assert TooltipInfo result arity or autocomplete payload values. **UNKNOWN (R88u):** upstream cache writer, request-helper side effects, token cancellation, the other quest-state helper effects and any indirect tooltip retry remain unresolved. **INFERRED (R88u.u3/u4):** the non-ready `C_TooltipInfo.GetQuestLogSpecialItem` call returns zero values. **INFERRED (R88u.u3):** the conditional `QUEST_AUTOCOMPLETE` value is the quest ID; the simulator keeps the condition host-supplied and empty by default.

## Retail tooltip serializer field consumers

**VERIFIED (Retail cache and selected TOCs):** `Blizzard_SharedXMLGame.toc:4,9-10` selects `TooltipDataHandler.lua` for Game/mainline. `Blizzard_UIPanels_Game_Mainline.toc:5-6,33` selects the Retail MerchantFrame source. **VERIFIED (optional test):** the fixture checks game-screen discovery and original Lua-source provenance for `TooltipDataRules` and `GameTooltip:SetItemByID`.

**VERIFIED (Retail 12.1.5.70688, R88n.4b/R88p.p1):** the original rules read top-level `repairCost` and battle-pet fields, and read `price`/`maxPrice` from a type-11 line. **PRESERVATION (optional tests):** `tests/tooltip_serializer_fields.rs` passes distinct synthetic values through the selected original `ProcessInfo` rules; this does not establish a producer for those fields. **INFERRED (simulator mapping):** the selected `SetItemByID` path uses an empty-default host result for unmodeled status/flag/preview gates; only a supplied true result allows positive `ItemInfo.sell_price` to stand in for initial `price`. Missing or false results produce no SellPrice row. Exact native gate outcomes remain UNKNOWN; `maxPrice` is still supplied by the explicit prepared-quantity input.

## Retail Azerite Essence tooltip consumers

**VERIFIED (Retail 12.1.5 cache):** `data/blizzard/blizzard-ui-files/retail.txt:879-882` lists the Azerite Essence UI files, `Blizzard_AzeriteEssenceUI.toc:1-3` marks the UI load-on-demand, and `retail.txt:3447` lists `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua`. Game-screen discovery includes `Blizzard_SharedXMLGame`; the Azerite test discovers the UI addon's TOC dependency closure with that addon as an explicit LOD root. **VERIFIED (pinned API docs):** `TooltipInfoDocumentation.lua:69-95` declares `GetAzeriteEssence` and `GetAzeriteEssenceSlot`. **VERIFIED (original Lua):** `Blizzard_AzeriteEssenceUI.lua:866-869` calls `SetAzeriteEssence`; its slot hover at `1256-1265` calls `SetAzeriteEssenceSlot`; `TooltipDataHandler.lua:564-565` maps both setters to those getters.

**VERIFIED (Retail 12.1.5.70688, R88n.1/R88n.2):** successful composition requires the essence, exact selected-rank and rank-one records, preserves TooltipData type 8 and essence ID, and returns zero values on the listed missing-source/failure paths. The main block uses rank-one description only in the active major slot; the passive block uses rank-one description whenever active in any slot. Otherwise, both use selected-rank actual text. Slot zero includes both blocks; other slots omit the main block.

**VERIFIED (Retail 12.1.5.70688, R88p.p4):** the source-stage next rank is the original requested rank plus one using unsigned 32-bit arithmetic. Next rank four disables the stage; other next ranks require an exact power row. Rank one omits `SOURCE` and its row for missing or empty selected text, and otherwise emits a wrapped source row after `SOURCE`. Other next ranks keep the heading and source row, including a wrapped type-0 empty row. The original slot consumer omits this stage.

**VERIFIED (test fixture, `tests/tooltip_azerite_essence.rs`):** Game-screen discovery selects `Blizzard_SharedXMLGame`, the Azerite UI closure selects its load-on-demand addon, and the fixture loads the native GameTooltip/TooltipDataHandler source before it executes the original `Blizzard_AzeriteEssenceUI.lua` file. `debug.getinfo` checks both original `OnEnter` methods and both original accessor methods. The fixture does not load the full UI bootstrap or Azerite XML.

**VERIFIED (saved historical receipts):** the no-op producer test tree `06f389052fb109bae1e782c2050698e229c13fdb` failed the original essence and slot hover selectors against no-op base `fb8d4fe08501fe65fc9e9c24db7bc420431d2a00`. The source-stage receipt at `adf40e1152227ad2e5d4cf0aff56c8437a410033` failed at the next-rank heading assertion; it does not prove faction-source selection. **VERIFIED (historical test commit `9565e57ab`):** its selectors use distinct backed IDs/ranks/slots plus absent cases, but do not assert source rows. **VERIFIED (R88p.p4 test additions):** current original-consumer selectors assert first/second source selection through the host seam, empty-source behavior, rank-two/rank-three inline ordering, row type/wrapping/state, and the owned-essence gate. They do not assert race-to-selector mapping, the unreachable gray row, requirements, wide-slot aliases, or counter values.

**VERIFIED (repository data):** the 12.1.5.70391 Azerite exports contain 28 essence rows and 112 power rows; no power row has rank above four. **VERIFIED (Retail 12.1.5.70688, R88p.p4):** selector result zero chooses the second source field, every nonzero result chooses the first, and an empty second field or absent player uses the first. **INFERRED (70391 export):** the fields correspond to `SourceAlliance_lang` and `SourceHorde_lang`. **VERIFIED (repository state):** `RACE_DATA` carries faction labels, but the available 70783 `ChrRaces.csv` has no `FactionID` values and is not the pinned runtime export, so the simulator does not map race to selector result.

**VERIFIED (Retail 12.1.5.70688, R88p.p4):** other next-rank rows follow heading, source, major-or-gray, minor order. Inline rows use type 5, wrap, and carry `powerState`; minor rows require next rank below four. **VERIFIED (simulator source):** the producer reads generated source fields and spell-description data, and it gates inline rows on the modeled player's `unlocked` essence state. **VERIFIED (generated catalog):** no row has rank above four, so the gray branch is unreachable with current data because next rank four disables the stage. **UNKNOWN:** requirement-row expansion.

### Retail quest-tooltip consumers and host-input seams

**VERIFIED (Retail 12.1.5 cache and selected TOCs):** `Blizzard_ObjectiveTracker.toc` selects `Blizzard_ObjectiveTrackerShared.lua`; `QuestObjectiveItemButtonMixin:OnEnter` at lines 88–91 calls `GameTooltip:SetQuestLogSpecialItem`. `TooltipDataHandler.lua:536` maps that accessor to `C_TooltipInfo.GetQuestLogSpecialItem`, declared at `TooltipInfoDocumentation.lua:817`.

#### R88n.3b and R88u quest-cache callback seam

**VERIFIED (Retail 12.1.5.70688, R88u.u1–u2):** the quest key owns the pending list. Each entry saves the callback, a copy of the two-word request token, and opaque extra context. The ObjectiveTracker caller uses an empty extra context and the exact matching request token or the zero token. Duplicate checks first compare callback and context; an unmarked incoming token suppresses that match, while a marked token also requires both token words to match. Duplicate entries are skipped. Arrival calls unchanged entries oldest first with the quest key, saved token/context and mode 0, then clears the pending list. Whole-record destruction calls pending entries with mode 4; removal of an unready record first makes the mode-1 pass. The separate copy-and-remove callback list and token-specific cancellation/reissue route are distinct verified native paths.

**VERIFIED (Retail native, R88u.u1/u3):** the record's pending flag limits the initial request-helper call, not the number of pending entries; a null callback saves no entry. A not-ready lookup starts the request only when the request is not already pending. **SIMULATOR GAP:** the host seam does not model that pending flag or request-helper call/output.

**VERIFIED (simulator source):** `QuestSpecialItemInputs` now contains explicit not-ready records, request-token inputs, pending callbacks and host-supplied arrival/destruction updates. `process_host_cache_updates` is Retail-gated; it does not infer arrival or destruction from a game event. The selected ObjectiveTracker getter stores its callback on an unready record. A successful mode-0 callback queues `QUEST_LOG_UPDATE` without Lua arguments and does not dispatch it inline.

**VERIFIED (Retail native, R88u.u3):** on callback success, `QuestRecordDataCallback` also calls two quest-state helpers with the quest ID and sets an internal flag. **SIMULATOR GAP:** this lane models the notification but not those helper calls or the flag. The helper effects remain **UNKNOWN**.

**VERIFIED (optional simulator tests):** original `QuestObjectiveItemButtonMixin:OnEnter` tests use two backed quest/item pairs and an absent log index. They assert hidden not-ready hovers, duplicate suppression, the queued no-payload update after host arrival, distinct item results on re-hover, and no update or stale cache/callback state after host destruction.

**VERIFIED (Retail native, R88u.u3–u4):** the global `GetQuestLogSpecialItemInfo` returns zero values for the not-ready and missing-item paths; it does not report a separate readiness status. The ready callback queues an argumentless `QUEST_LOG_UPDATE` and makes no direct tooltip getter call. **INFERRED (native):** the initial not-ready `C_TooltipInfo.GetQuestLogSpecialItem` call returns zero values; the simulator's original-consumer test asserts tooltip visibility only, not result arity. **INFERRED (native):** the conditional `QUEST_AUTOCOMPLETE` numeric payload is the quest ID; the simulator condition is an empty-by-default host input and no test asserts the payload.

**SIMULATOR GAP:** the native copy-and-remove callback route and token-specific cancellation/reissue path are not modeled; they are separate from the pending lookup list described above. **UNKNOWN (Retail native, R88n.3b/R88u.u4):** the concrete cache writer and its arrival/destruction triggers, and whether an installed indirect listener later requests the tooltip again. The simulator keeps cache arrival/destruction host-driven and does not invent a trigger. See the [Round 7 getter contract](../../specs/tooltip-r7-getters.md) for the public behavior boundary.

### R88n.4b LFG message seam

**VERIFIED (Retail native):** the LFG reward callback receives the enclosing decoded message, not one `JamLFGLockListSlot` element. **VERIFIED (simulator source):** the reward getter reads host-supplied `LfgTooltipRewardGroup` snapshots; this seam has no decoded message or callback argument to correct. The incoming-message route remains UNKNOWN and unchanged.

## Applicable registration and standalone RED

Register consumer tests only on evidenced applicable profiles, using the established file-level `#![cfg(any(feature = "client-…"))]` pattern or `post_wrath_ui_fixture!` when its six non-Wrath profiles match the consumer. The macro is defined in `tests/common/profile_fixtures.rs`; it is not a universal applicability predicate. Never return success at runtime for an inapplicable profile: libtest reports a vacuous PASS, even if stderr says N/A.

Each independently claimed RED selector must reject a constant/no-op producer on its own. A missing-member failure alone does not establish this. In the CF-2 reviews, separate match selectors admitted constant false and constant true respectively; combining inactive/incomplete, active/incomplete and inactive/complete observations in one selector defeated both. TTS checks needed two distinct preference pairs and reopen observations to reject constant getters/no-op setters.

Empty-catalog, empty-invitation, notification-only and already-saved-marker checks can preserve useful boundaries while allowing no-op producers. Label and count them as preservation, not producer RED; keep missing native or backing-state evidence explicit.

## CF-2 selected-unit aura cleanup

[Cleanup contract](../../specs/clear-blocked-auras.md) covers the existing normal CompactRaidFrames → RaidFrame → UnitFrame closure on Retail/PTR. The C API producer removes selected-unit entries from the existing effective `_blockedAuras` table; AddBlockedAura and enumeration still share that exact table. No shadow state, vendor changes or new default aura records are introduced. Publication uses `client_profile::ACTIVE` and does not extend other profiles.

Each of the three unchanged selectors restores party201/202 while player101 stays blocked, then restores player101 while party201/202 stay blocked. A constant return/no-op cannot restore the first selection; always-party1 fails the reverse selection; always-player fails the first selection; global clear violates opposite-unit preservation. Re-blocking rules out one-shot cleanup. The separate nil selector additionally requires a callable endpoint and rejection before mutation, under the user-authorized non-native best guess. These are static contradictions, not executed mutation or RED/GREEN proof. Initial manager errors and original pool creation/event ordering remain acceptance gates; no pool is supplied by the producer.

Static producer delivery does not establish native nil/invalid/secret/taint semantics, actual PTR70493 runtime selection or stock deltas. The slot must use the authenticated lane-private 12.1.7 PTR cache; historical 12.1.5 line receipts are not current runtime proof.

The aura fixture's installed OnEvent pointer comparison was invalid: [direct_method.rs](../../../crates/sim-frames/src/lua_api/globals/create_frame/template_chain/builder_method_family/direct_method.rs#L234) creates a delegating XML method wrapper. Historical stock diagnostics show the original parent, Update and SetUnit identities match, while the installed script is that generated wrapper. The corrected setup retains original mixin provenance and observes its exact function during installed-handler dispatch. An unrelated event must preserve blocked player101; LOSS_OF_CONTROL_UPDATE must restore it while party201 stays blocked. Target assertions remain unchanged. This is not a post-load workaround overwrite; the closure fixture does not apply post-load workarounds.
## Supplied social squelch

The [squelch contract](../../specs/social-squelch.md) adds one environment-local boolean input, not an account or voice-provider policy. `SocialRestrictionsDocumentation.lua` declares the getter on Retail/PTR at line 96 and Mists at line 62. The original selected Mainline/Classic `LFGList.lua` uses it in the local find/start restriction functions.

`tests/social_squelch.rs` loads the discovered game-screen GroupFinder closure without source overrides. It checks the loaded function's Mainline/Classic provenance and uses the original XML-created CategorySelection buttons. One selector supplies false/true/false and asserts both enabled states and both restriction tooltips. Constant false fails the middle state; constant true fails the first state; a nil/no-op producer cannot satisfy the original calls. A second environment holds true while the first changes, checking isolation. Final byte-identical selectors were executed on Retail, PTR and Mists: exact discovery lists one case; producer-only RED fails at the original `IsSquelched` call (189/176/94), and GREEN passes both control states/tooltips, exact bool and environment isolation across false/true/false.

At frozen master `9a104c448`, stock maps are Retail16/18, PTR296/410 and Mists12/18 (keys/occurrences). GREEN code `2dc0a8759` yields14/16,294/408 and10/16 respectively: only each original squelch primary/reporter pair disappears, with no added keys or changed counts. All-target checks pass: Retail zero warnings, PTR/Mists only the three permitted `fast_handler_late_bind.rs` dead-code warnings. Twenty-two payloads retain unchanged original CVar stat/hash guards. Unrelated closure errors and stock residue remain recorded; no clean-startup claim is made.

## Supplied pet specialization catalog

The [supplied catalog contract](../../specs/stable-pet-spec-infos.md) keeps unknown membership distinct from an observed empty list. PTR70493 selects Standard StableUI through its standard/camelot TOC and `[Game]` substitution; the specialization dropdown at XML373 inherits the menu template's OnLoad, which invokes original Lua1203 and queries the catalog at1205. Retail's original OnLoad1221 does not query it: use Refresh1227 for producer proof. Forever selects Camelot and never consumes this getter, despite its generated declaration.

The producer returns fresh arrays/records from environment-local optional observations and raises the [contract's named unknown error](../../specs/stable-pet-spec-infos.md) when unset. Five byte-identical original-consumer selectors have executed RED/GREEN: PTR installed OnLoad1205, PTR/Retail Refresh1217/1229 and unset/clear recovery through each original entry. Empty/two/one/three cardinality transitions reject fixed-length producers; distinct supplied IDs/indexes/names and two-environment observations reject constant/no-op/global state. Four supplementary input/copy cases pass.

Refresh calls the original dropdown Hide before invoking the original method directly. All getter, iteration, selected-ID, sorting and SetupMenu errors propagate. Original DropdownButton.lua237–249 stores the generator at239 and calls GenerateMenu247 only when IsShown246 is true. Hiding defers exactly that menu generation, as Blizzard's comment specifies; no assertion depends on root descriptions, radio controls/initializers, icons, rendering or selection commands. Those are not acceptance claims, and no vendor function is replaced.

Both siblings retain the inert input scaffold with None default and a stock-unused admin setter. RED's target remains unregistered; source9584d91b9 plus that scaffold is the fresh master-equivalent baseline, not literally identical source. Source668df61c6→240956a6c yields PTR stock122/138→122/138: only the original nil-member primary/reporter become named-unknown primary/reporter, count1 each. Original OnLoad1205 emits the primary; Blizzard_ScriptErrors59,71–73 emits its reporter. Retail raw stock remains byte-identical0/0. All original CVar guards remain unchanged. All seven all-target checks at source-equivalent docs revision3cb0627e2 pass with zero Cargo JSON/plain compiler warnings. All36 runtime CVar guards and27 pinned input hashes remain unchanged; formatting/readability pass. W/M/E/A/F absence tests are compiled-not-executed here; runtime coverage is deferred to I1. Native catalog/default policy and complete menu generation remain unknown.

## Supplied modern stable active list

The [supplied-list contract](../../specs/stable-active-list.md) separates Retail/PTR observations from Forever's Camelot `stable_reads`. Re-authenticated Retail declarations are `StableInfoDocumentation.lua:15–22,193–214`; PTR 70493 uses `:19–26,215–241` and adds five loyalty/happiness/experience fields. Retail's bare StableUI TOC selects the getter at `Blizzard_StableUI.lua:447`; PTR's `[Game]` entry selects `Standard/Blizzard_StableUI.lua:458`, not the old shared line447 citation.

The producer preserves supplied list order, copies declared records and ability arrays, and has no initial observation. Admin replacement, ordinal update/append and removal are simulator inputs, not native ordering or pet movement rules. An unset observation raises an explicit `native-unknown` error; an explicitly supplied empty list is not a native-default claim. Byte-identical lane selectors execute producer-free RED at original Retail:447/PTR:458, then GREEN populated/add/update/remove/empty, two-environment isolation, fresh snapshots and invalid-input recovery. Each uses original XML slots and original Refresh/SetPet identities and observes the active loop before the secondary-pet query. Producer authorship before observed RED was explicitly authorized and reported; RED execution preceded GREEN execution.

PTR first failed at Standard Lua:11, before defining Refresh. The separately authorized five-member PetConsts prerequisite follows the [complete pinned literal/alias/arithmetic chains](../../specs/stable-active-list.md#ptr-selected-consumer-prerequisites) and is identical in both siblings. PTR stock remains 134/154 but replaces exactly the top-level nil-constant primary/reporter pair with a `StablePetSpecializationMixin:OnLoad` missing `GetAvailablePetSpecInfos` pair at:1205 (count 1 each). XML:373–378 supplies that mixin on a dropdown inheriting Mainline MenuTemplates.xml:3,30 OnLoad; ScriptErrors.lua:59,71–73 emits the reporter. The old top-level error aborted the chunk before defining this callback. There are no additional record-producer stock changes. Final Retail stock remains 8/10 with no raw-key/count changes. All seven canonical all-target checks pass with zero compiler warnings at `babc8a54e`; formatting and changed-line readability pass. All 29 runtime payloads use fresh current CVar copies and retain unchanged original stat/hash guards. The final documentation update does not change compiled inputs.

The historical deferred `api_shape_stable_active_list.rs` is absent from master e98282ab8 and remains deferred by explicit decision. Its full-closure zero-errors, full Refresh completion and secondary `GetStablePetInfo` obligations are unclaimed. PTR specialization observations are covered by the separate [catalog contract](../../specs/stable-pet-spec-infos.md), not this active-list proof; unrelated closure diagnostics are retained without filtering. This is active-list proof, not a clean StableUI claim.

## Sources

- [TOC resolver](../../../src/toc/mod.rs) and [loader selection](../../../src/loader/mod.rs) — selection rules verified against source.
- [Addon execution](../../../src/loader/addon.rs) — parsed-file execution gates.
- [Forever manifest](../../../data/blizzard/blizzard-ui-files/wowforever.txt) — synchronized inputs, not runtime selection.
- [Forever constants](../../../crates/sim-system/src/c_api/forever_finite_constants.rs) — StableUI prerequisite mismatch.
- [Profile fixtures](../../../tests/common/profile_fixtures.rs) — compile-time registration mechanism.
- [Retail Blizzard UI manifest](../../../data/blizzard/blizzard-ui-files/retail.txt) — source-file and addon selection inputs.
- [Round 7 tooltip contract](../../specs/tooltip-r7-getters.md) — API contract and bounded evidence.
- [Azerite catalog provenance](../../../data/blizzard/db2/retail-12.1.5.70391/tooltip-azerite-catalog-provenance.json) — exact-build DB2 inputs.
- [Retail CharacterCreate probe](../../../tests/glue_character_select.rs) — selected Glue TOC and original consumer preservation.
- [Texture inheritance resolver](../../../crates/sim-xml/src/template.rs) — inherited `parentArray` merge.

## See Also

- [[addon-loading]] — runtime loading and dependency closure.
- [[blizzard-ui-test-lanes]] — unit versus addon-bootstrap boundaries.
- [[lua-api]] — C API contracts and implementation boundaries.
- [[wowless-generated-wrapper-types]] — fixture metadata can give a selected Lua wrapper the wrong expected type.

## CF-2 party minimum staging

The [bounded contract](../../specs/party-min-level-scenario-availability.md) and `tests/cfactory_party_minlevel.rs` use normal dependency-closure loading with no TOC overrides. Retail selects `Blizzard_GroupFinder_Mainline.toc`; pinned PTR uses the unified `Blizzard_GroupFinder.toc` with `[Family]` and game annotations. Both parsed chains include `Shared/ScenarioFinder_Shared.lua` and `Shared/ScenarioFinder.xml`. Tests require original frame parenting, cover/label children, XML OnShow/OnEvent bindings and shared-Lua source provenance before availability. Mists is not registered in this lane's normal suite; its LFR input is a separate boundary.

Each selector independently varies member and player levels and replaces catalog level bounds while preserving IDs within an environment. Each repeats with disjoint IDs in a second normally loaded environment to reject a constant choice-ID list; the random selector also shrinks two scenario rows to one to reject a constant count. The shared Lua captures `allScenarios = GetScenariosChoiceOrder()` at file load, so fixtures seed before normal loading and later replace records under those captured IDs; do not re-execute the file to refresh that local. Threshold50→55→65 and cover transitions reject constant catalogs, while ordinary-dungeon distractors reject unfiltered projections. Mists setup diagnostics mentioning IsLFREnabled are an explicit blocker, not party-minimum RED. No Mists behavior is added.

### Static producer preparation

The explicitly authorized static GREEN stage adds `C_PartyInfo.GetMinLevel` in [the C API](../../../src/c_api/c_party_info.rs), using existing player/active-party levels. [Legacy catalog globals](../../../crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs) project existing subtype4 scenario records: specific IDs exclude random rows; random count/info retain catalog order and read live supplied fields. Both publication/filter gates use `client_profile::ACTIVE` for Retail/PTR only. No seeded values, second model or vendor change is introduced. The info projection covers the six fields consumed here; additional native outputs and argument/category/disconnected semantics remain unproven.

The RED sibling restores only those producer files to their merged staging contents. Lane tests are byte-identical. Both Retail/PTR exact selectors independently fail at original `ScenarioFinder_Shared.lua:58` (`GetMinLevel`), after original XML bindings and Lua provenance pass, then pass GREEN under both disjoint catalog-ID sets. Each profile records 24 specific and 26 random observations. Empty-catalog preservation passes in both phases/profiles. Pinned-master producer-equivalent stock changes Retail12/14→10/12 and PTR244/312→242/310, removing only each party-minimum primary/reporter pair; no additions or surviving count changes. Retail/PTR/Era all-target checks have zero compiler warnings; full workspace formatting and changed-line readability pass. Runtime calls used 28 fresh current CVar copies with unchanged-original guards. Mists remains the separate supplied `IsLFREnabled` boundary; no Mists, native-policy or full-suite claim. Empty-catalog checks are preservation, not producer RED. Static contradictions must be read per endpoint: the random selector does not independently reject an empty specific-ID projection because its random loop can satisfy availability.

## Retail token tracker startup ownership

The C inventory's old TokenTracker diagnostic used `load_addon`, which does not
perform the application's per-addon startup notification. Its missing-tracker
failure was a fixture omission, not producer RED. Current application startup
registers LoadWith declarations, discovers startup addon kinds and calls
`load_startup_addon`. Retail Full
loads dispatch ADDON_LOADED through that existing loader.

`tests/stub_c_startup_token_tracker.rs` follows that flow without a manual event,
source override, fake tracker, or post-load repair. It verifies selected Mainline
UIPanels/bare TokenUI TOCs and original manager/method source, then checks the XML
Border and OnLoad pool and calls the original capacity consumer across widths
100/250/100 (2/5/2 tokens using original XML width50). Baseline at3e5eac938 passes
one exact test with no recorded startup Lua errors. This is preservation evidence,
not RED or new native ADDON_LOADED evidence.

The Retail-only cleanup omits the stale token-tracker post-load workaround and
its compiled module. It no longer replays the handler or fabricates a bare frame
when startup is broken. Other profiles retain their existing workaround: Retail
success does not establish their lifecycle. A library guard checks the absence
of that Retail workaround registration. Final changed-source gates are recorded
separately; baseline success alone is not a final acceptance claim.

The remaining C inventory defaults are not fixed by this cleanup. TransmogUtil's
Lua-owned fallback and ContainerFrameContainer scaffold need their own selected
consumer/removal proof; legacy container tuple applicability is unproven. Native
item/spell targeting, professions, loot, merchant and transmog catalog/state
questions remain open. No native policy, vendor Lua/XML or cache bytes change.

## Retail TransmogUtil location ownership

The next C slice retains the unrelated unresolved
`GetBestItemModifiedAppearanceID` fallback but removes Retail's synthetic
`GetTransmogLocation`/`CreateTransmogLocation` and their fabricated location
methods. Other profiles retain the historical location fallback. No native slot
producer or vendor source changes; `c_transmog_outfit_info/slots.rs` still labels
its layout positions INFERRED.

The optional `stub_c_transmog_location_ownership` selector uses the application's
normal startup discovery, LoadWith registration, kind-aware load and loaded-addon
skip. It checks selected TOCs and original initializer,
helpers and mixin provenance. It does not replay the initializer or fabricate
locations: primary/secondary shoulders and both hand appearance/illusion entries
must already exist in the original initialized cache. Two passes check stable
cache identity, fresh equivalent construction, distinct equality, type/hand/
secondary predicates, and original GetCameraVariation's explicit true/false
branches (also used by original TransmogTemplates). Constants/no-op location
objects cannot satisfy all those observations.

Baseline at743765e13 passed this exact selector once with no recorded startup
Lua errors. It demonstrates existing original ownership and supports removal
preservation, not producer RED or native topology verification. Final gates use
the current merged base rather than asserting baseline source equivalence. The
Retail library boundary checks that pre-UI bootstrap does not publish either
location helper, leaves existing helpers unchanged, and separately preserves the
unresolved best-item helper. Missing native catalogs must remain blockers, not
be seeded to manufacture a passing consumer.

## Retail container parentArray ownership

The next C slice removes only the Retail bootstrap ContainerFrameContainer/
ContainerFrames table scaffold. Locale globals and legacy item-info forwarding
are unchanged; their unresolved native/legacy contracts are not settled by this
cleanup. Other profiles retain the scaffold pending independent ownership proof.

The optional `stub_c_container_frame_ownership` selector loads actual startup,
verifies selected Mainline UIPanels and original Lua enumerators, then checks the
XML owner's UIParent and all six real bag instances' parent/parentArray identities.
It calls original OnCombinedBagSettingChanged across false/true/false/true/false:
original container enumeration alternates six/seven members and original bag
enumeration alternates individual bags/combined frame. Owner and array identity
remain stable. No fake frames, membership-table mutation, native provider,
manual event or post-load repair is used. Baseline da31ffbf118 passed one exact
selector with no recorded startup diagnostics. This is original-owner/removal
PRESERVATION, not producer RED. A Retail library boundary separately proves no
bootstrap owner/array synthesis and preserves other legacy wrappers.

## Retail CharacterCreate consumer selection

**VERIFIED (Retail 12.1.5 cache):**
`Blizzard_CharacterCreate.toc:2,5-6` selects the original Lua/XML on Glue. The
`retail_character_create_transition_preserves_original_surfaces` test verifies
the TOC selected by `discover_blizzard_addons_for_screen` for
`ScreenKind::CharacterSelect`, then opens `charcreate` through
`GlueParent_SetScreen`. It confirms original Lua source for `OnLoad`,
`UpdateForwardButton`, and `SetCharacterRace`, plus four XML-created `BGTex`
textures.

**PRESERVATION:** the same consumer checks Human/Alliance and Orc/Horde as
distinct faction outputs; Pandaren/Orc and Demon Hunter/Death Knight records;
and the original 0.75/0.6/0.7/0.8 alpha results on each of the four distinct
`BGTex` children in XML order. The probe supplies the source-defined
class/race and customization `currentMode` values to the original
`UpdateForwardButton`: Back is the exact `BACK` source string in both inputs,
while Forward changes from `CUSTOMIZE` to the original `NEXT` or `FINISH` string.
It does not call `NavForward` or CreateCharacter. The full `UpdateMode`/`SetMode`
transition is not covered because the simulator reports a separate
`SetCameraZoomLevel` argument error; see the lane handoff. The second
`parentArray` resolver input and explicit override are covered by a focused
resolver test; this is not runtime Azerite consumer proof. The resolved
`parentArray="BGTex"` issue and candidate dispositions are recorded in
[Lua-owned fallback retirement](lua-owned-fallback-retirement.md#retail-character-create-fallback-retirement-queue-462).

## Retail ColorManager and C_ColorOverrides

**VERIFIED (Retail 12.1.5 cache):** `Blizzard_Colors/Blizzard_Colors.toc:3,8` sets `AllowLoad: Both` and selects `[Family]\\ColorManager.lua`. `data/blizzard/blizzard-ui-files/retail.txt:1144-1146` includes the TOC and `Mainline/ColorManager.lua`; `src/toc/mod.rs:75-80` selects `mainline` for Retail. The full-environment helper loads `Blizzard_Colors` (`tests/tooltip_full_env_helpers.rs:12,94-111`), and the regression test observes the original `ColorManager` table.

**VERIFIED (pinned Retail API documentation cache):** `ColorOverridesDocumentation.lua:5-74` declares the six `C_ColorOverrides` functions. `ColorOverrideConstantsDocumentation.lua:6-20` declares override types 0-7. `Blizzard_Colors/Mainline/ColorManager.lua:23,63-67,92-96` consumes `GetColorForQuality`, `GetDefaultColorForQuality`, and `GetColorOverrideInfo`.

**CORRECTION (VERIFIED):** the earlier claim that RED at test commit `589d1278958b6d14867abba6d6dfe6736cb91378` reached ColorManager was false. `tests/blizzard_ui_unit.rs:14` called `C_ColorOverrides.GetDefaultColorForQuality` directly before the original consumer call at line 17; the saved RED fails at that direct call. Do not use that run as consumer-bound proof.

**VERIFIED (consumer-bound RED at test-only commit `9f94060da3c33f8dc32b8474cc51da5301bb5600`):** the test adapter in `tests/blizzard_ui_unit.rs:103-107` removes only the ordinary `GetDefaultColorForQuality` method before Blizzard_Colors loads. The original `ColorManager.lua:66` call then fails with `attempt to call field 'GetDefaultColorForQuality' (a nil value)`. The test file blob is byte-identical in the RED and final GREEN trees (`c973568cd3c22fbecf56bafc2fa26b30e47add34`).

**VERIFIED (secure snapshot RED/GREEN):** the unchanged test body at commit `1f0c2605b407b9024e758bcecd812c98f3b45858` failed because the secure member set was empty, while the `origin/master` baseline at `ffc9675274b9cc21922daea9fa901c3efd1723ee` contains `GetColorForQuality` and `GetColorOverrideInfo`. At final source `779aacb1161979d930100e89a4daf8feb9b85e96`, the same test body passes after the two pre-snapshot defaults were restored. Its body SHA-256 is `a971afd72d030ce1d519cfc5e0e8f5dc000fcd0462ed46aa7b3b682e7e56fa21`.

**VERIFIED (final Retail run):** the original ColorManager consumer, bag-quality consumer, secure snapshot test, setting round-trip test, and four startup/workaround tests each list one exact test and pass. The final `wow-sim --no-addons --no-saved-vars lua-errors` run reports `Status: CLEAN`, zero unique or occurrence errors, and `[]`. PTR, Forever, Mists, Wrath compile-only, and Retail final receipts report zero warnings; see the revision-1 handoff report and manifests.

**VERIFIED (R88v.v3 and simulator round-trip):** explicit `playerColorOverrides` save/load seams store and restore active records. **INFERRED:** the JSON byte-row encoding. **UNKNOWN:** the automatic reload/logout chain, final storage step, and failed-save behavior. **INFERRED:** the native update/reset callbacks map to `COLOR_OVERRIDE_UPDATED` and `COLOR_OVERRIDES_RESET`; tests assert neither the callback mapping nor the encoding.

## Retail StoreSecure callable-producer RED

**CORRECTION (VERIFIED):** the earlier Store catalog RED removed producer registration. Several failures were missing-method errors in test-authored Lua, so that run did not prove rejection of callable wrong producers.

**VERIFIED (uncommitted hash-bound overlay):** the replacement overlay keeps every method callable. Each environment selector returns one wrong value from one producer: nil entry info, an empty currency table, false product readiness, no product entries, no dynamic-price submissions, false distribution readiness, or false purchase progress. The overlay was checked to place each selector inside its named Rust function before the Retail build.

**VERIFIED (Retail RED run):** all seven exact selections fail through selected Blizzard consumers. Two fail inside `Blizzard_Shared_StoreUISecure.lua` at lines 663 and 454. The others fail on observed results from `CatalogShopMixin:IsLoading`, `StoreFrame_DoesProductGroupHavePurchasableItems`, `StoreFrame_IsLoading`, `StoreFrame_UpdateActivePanel`, and the dynamic-price requests made by StoreFrame's product update. The tests cover two backed inputs plus an absent case for each selector family.

**CORRECTION (VERIFIED):** one intermediate readiness overlay used only three generic context lines and applied inside `has_purchase_list`. Its passing `has-product-list` run is not RED evidence. The final overlay uses function-header anchors and replaces that attempt.

## Retail Glue login consumers and pending-list cache call site (R88aa)

**VERIFIED (local Retail 12.1.5.70783 cache and runtime harness):** `Blizzard_GlueXML_Mainline.toc:6-7,33` selects Glue/Mainline `CharacterSelect.lua`. The test harness loads `ScreenKind::CharacterSelect`, checks that `Blizzard_GlueXML` is loaded, and checks that the original `CharacterSelectFrameMixin.OnShow` source is this file.

**VERIFIED (previous candidate only; hash-bound registration-removal mutation at base HEAD `54f06f0b51c2ee56b0ceb5fe0837b3d390bb5969`; patch SHA-256 `bb55a703bd45f0ed8d6c218049cef3a11dc04639301fa54c4a0f1025ff89466c`):** the older `tests/glue_login.rs` (SHA-256 `be056c477ce7cae377b1585fb52fefddc6f4f33d72609a7fd01f8cf7cd130c0c`) failed inside the original consumers at lines 211 and 697 when both registrations were removed. This is historical proof for that source version, not the current input-matrix gate.

**VERIFIED (previous candidate only; Retail GREEN at HEAD `5ca3da7dc73592df024e6f8843f584dee4c36fd9`):** the older two exact tests passed 1/1 using the same `be056c477ce7cae377b1585fb52fefddc6f4f33d72609a7fd01f8cf7cd130c0c` source SHA as their registration-removal RED. These receipts predate the current backed-input matrix and are not final GREEN evidence.

**VERIFIED (pre-fix P1 baseline RED at HEAD `1d9db8ed6f4fa79fa16622c5dc2866dbf1ca6b9c`):** the direct-screen test calls original `CharacterSelectFrameMixin.OnShow` without calling Login; the old code reports `(1, true, 1, false, false)` instead of the cleared `(1, false, 1, false, false)`. The matching receipt is preserved in `handoff/c-login/p1-red/RUNS.json` (SHA-256 `4d63b422e87d7b373f186711407a4b7efdb8a6f7bec8245333b511460573a168`).

**VERIFIED (current P1 projection mutant at HEAD `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** restoring the old `login.submitted`-only projection makes the byte-matched current direct-screen test fail with that tuple mismatch. Test-body SHA-256: `c3b7f727ec1c04d9daab70e9dc367986f65a9a67af084c098dce8bc7df7d2cd2`; RUN manifest SHA-256: `517992d460dec72df4e4a928223a04293cfd0797898d7d0b48e882ae526b8413`.

**VERIFIED (historical Disconnect no-op RED at HEAD `94e338f0cedfee6a14c88d6f5736d936ccb1fa6b`; source-equivalent to code/test candidate `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** the actual `c-login-noop-a94-{0,1,2}-run` records each exit 101. The renamed run manifest is `handoff/c-login/mutations/disconnect-noop-HISTORICAL_94_RUNS.json` (SHA-256 `4c4ec34f8737fafc7b915a9c80612a61ecb2d74e994f3010c0761463fe3c30fd`); build receipt SHA-256 is `4ca99a226af504f0b44313b0984932a3e9137cd369bf42abf67f50600461c523`; the run executable and dylib SHA-256 values are `96871fa5e7b4ce71c3f3502bc2cf344f5f5295916fbc12e768356b66ee74582b` and `94c18b7c917d307879068753ccf71047778f682d803a76c7dc65fabda78a4f7f`.

**VERIFIED (94→74 source comparison):** only `tests/glue_login.rs` changed. The diff adds the `WaitingOnQueue` VAS queue fixture and its call from `seed_two_retail_roster_records`; it does not change the three Disconnect test bodies or their helpers. The body hashes match the final source: `c3b7f727ec1c04d9daab70e9dc367986f65a9a67af084c098dce8bc7df7d2cd2`, `cc45f8aeaa6dfc29519cef5aee29d1baf7cae826bb7d7c2be33dba1841b3c6df`, and `5d0796ecd40e6eafeee90e7abfc76bc24dd3d6e70c9bbc88d93e405261793294`. `prepare_retail_disconnect_consumer` and `seed_retail_disconnect_inputs` hashes are unchanged at `92f0681f2f346c8fea4d6c06bd3027dcd719b2139be60aaa0b40e7ee88837355` and `915e043d4b8fa4e647bbe29f8d0ccc3cf06e771a6493e6e36fc9d92092aadd11`; `src/c_api/c_login/retail_lifecycle.rs` is byte-identical at SHA-256 `4dd84bdfab46b33b83f9421e9035b0338c6f022564ed0c7be41c1cb26902f88a`. The whole test-file hashes differ (`04041b57d2b46db3841cf54a42d8e76519700aec61f1eaa417d700403e2cb8fd` at 94; `e346dd6221fe173ed759228aacac0a8f85c9c8e692b0ab912ffea133de44741c` at 74) because of that queue fixture. **INFERRED:** the historical RED remains applicable to those unchanged consumers/helpers/implementation; it is not a direct 74 execution.

**VERIFIED:** no matching 74 run rows exist for the no-op build receipt. That receipt records executable SHA-256 `df19064584dc9e0282dfc7723671b17b7178836f05d6f64b71fbf8db21e2da4e`; the historical run executable is `96871fa5e7b4ce71c3f3502bc2cf344f5f5295916fbc12e768356b66ee74582b`. The dylib hashes match, but the executable hashes do not, so the 74 build receipt cannot bind those runs.

**VERIFIED (current constant-true pending getter mutant at HEAD `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** backed-roster/completion and empty-roster tests fail 1/1. Patch SHA-256: `fa3914de5e99dfc744ca28e6b626deeba0e08b55b6bed55b922374893d8ede47`; RUN manifest SHA-256: `126e8182674878e212e55195bc6ce58ecf817508849269a4cb1e3d75a9ee2af5`.

**VERIFIED (current test source SHA-256 `e346dd6221fe173ed759cf54a42a8c0a8f85c9c8e692b0ab912ffea133de44741c`):** six exact integration GREEN tests pass, including the StoreGlue replacement test built with `optional-tests`. The updated integration manifest SHA-256 is `5ba6149b6ff76964ff2710f64b29ad7405876faf73086756becc536bf039f47e`. The backed roster rows seed `WaitingOnQueue` so row rendering stays on the queue path; this fixture does not claim `IsCharacterVASLocked` behavior. **VERIFIED (HEAD `41047ceedec6b85b0af18d4138713aebf0d5991c`):** the cleanup unit passes; PTR/Forever/Mists receipts at `74ffa9d` are source-equivalent after the docs-only diff; Wrath and Retail compile with zero warnings; Retail `--no-addons --no-saved-vars lua-errors` returns `[]`. Cleanup and runtime manifests are `handoff/c-login/green/C_LOGIN_CLEANUP_RUNS.json` and `handoff/c-login/green/C_LOGIN_RETAIL_LUA_ERRORS.json`.

**VERIFIED (StoreGlue workaround retirement):** commit `78a9bbb23` removed the expected missing-Disconnect error boundary from `tests/glue_character_select.rs`. Its exact replacement test, `shared_boolean_writers_drive_original_glue_update`, passes against the synced cache in `handoff/c-login/storeglue/SELECTED_RUNS.json`; no fallback was added.

**INFERRED (R88aa, Retail 12.1.5.70688; cached Lua build equivalence UNKNOWN):** the current cache's original `CharacterSelect_OnVASCharacterQueueStatusUpdate` calls `IsCharacterListUpdatePending` at line 697, and `CharacterSelect_UpdateIfUpdateIsNotPending` calls it at line 689. These cache callers do not prove that the cache is byte-matched to native build 70688. The task's line 720 is not the line number in this local 70783 cache.


## Retail and Forever invasion, toast, and performance observations

The original World Map includes an invasion detail provider as well as its independent overlay. **VERIFIED:** The original invasion pin acquired a position before hover failed; `Blizzard_MapCanvas.lua:277–285` assigns `OnEnter` and `OnLeave` only if the frame already accepts motion input. `SharedMapPoiTemplates.xml:5` specifies `enableMouseMotion="true"` on the base template. The simulator now applies this inherited attribute separately from click input. The main toast frame advances through its XML animation completion, while the side display reads a separate level-up link list. Retail Standard selects the turn/strafe dialog; Forever Camelot does not. The pinned sources and simulator contracts are listed in [invasion details](../../specs/invasion-pin-observations.md), [event toasts](../../specs/event-toast-observations.md), [working bindings](../../specs/keybinding-working-map.md), and [performance observations](../../specs/performance-download-observations.md). R88h139 distinguishes the live hidden-quest tracking bit from the CVar seed; see [minimap filters](../../specs/minimap-filter-default.md#hidden-quest-offers).

**VERIFIED (Retail visible UI audit 8, rank 10):** Game Menu hover reached the unmodified AddOn List ratio and displayed `Average CPU: 2289%` and `Peak CPU: 5356%`. Retail paired simulated tick duration with real callback time, skipped zero-time addon samples, and summed independently recorded addon peaks. **INFERRED:** A common wall-time interval, exclusive nested callback attribution, idle samples, and a single-frame aggregate peak make the ratio a share of measured application time. See the [profiler contract](../../specs/performance-download-observations.md).

## Forever island, Sanctum and spell presentation models

VERIFIED: `Blizzard_IslandsQueueUI.toc` allows Camelot, and the original island selector, weekly quest and close mixins are selected on demand. The original preload method iterates difficulty records and requests their preview quest IDs. The tests invoke selected original frame methods without substituting globals. The normal Camelot queue updater route remains UNKNOWN.

VERIFIED: the Sanctum upgrades UI reads anima eligibility and currency from its original selected LOD addon. The same pair and boolean are declared by Retail and Forever; the prior Forever zero-pair empty scenario is preserved.

VERIFIED: the selected GamepadActionBars TOC allows Camelot; its original flyout update uses the active spell query to set both check mark and overlay. The SharedTalentUI original frame reads spell appearance IDs and ObjectAPI reads the existing spell description. INFERRED: these supplied observation contracts are not native catalog or gameplay parity.

See [island scenario](../../specs/island-queue-scenario.md), [anima display](../../specs/covenant-anima-info.md), and [spell presentation](../../specs/spell-presentation-observations.md).

## Scenario areas, anima requests, and recraft sound

**VERIFIED (R88h195, Retail 70688):** The scenario map uses separate point and polygon selectors. The original World Map depends on SharedMapDataProviders; its selected Mainline TOC includes `ScenarioDataProvider.xml:3,5`, which binds the original Lua and its scenario blob template. The [scenario presentation contract](../../specs/scenario-presentation.md) separates the host's map projection from the client's unknown eligibility rules.

**VERIFIED (R88h195, Retail 70688):** The original Sanctum button requests action `336767` when eligible; the request is not a reservoir credit. The [anima contract](../../specs/covenant-anima-info.md) keeps server completion and event order separate. The selected XML binds the button at `Blizzard_CovenantSanctumUpgrades.xml:595`.

**VERIFIED (R88h195, Retail 70688):** Ordinary item sound selection resolves an item and uses the requested group sound-kit slot. The [item sound contract](../../specs/item-sound-selection.md) records the selected Professions customer-order form and the unknown fixed-kit condition.

## Retail original quest, input, specialization, reporting and item consumers

| Name | Runtime-selected original route | Observable |
|---|---|---|
| `QuestFlagsPVP` | `Blizzard_UIPanels_Game_Mainline.toc:28` (mainline Game), `Mainline/QuestFrame.lua:570` | Ordinary offer accepted immediately; PvP offer accepted after confirmation. INFERRED flag source. |
| `AcknowledgeAutoAcceptQuest` | same TOC, `Mainline/QuestFrame.lua:574` | Both auto-accept offers reach the log and close the detail panel. INFERRED local acceptance. |
| `GetCurrentKeyBoardFocus` | `Blizzard_Game_Mainline.toc:13` (mainline Game), `Mainline/EventImplementation.lua:119` | Outside left click releases each of two focused edit boxes, right click preserves focus. INFERRED focus lookup. |
| `IsSpecializationActivateSpell` | `Blizzard_PlayerSpells.toc:6` (LOD), `ClassSpecializations/Blizzard_ClassSpecializationsFrame.xml` script, `.lua:187` | Interrupting the modeled activation spell releases overlay, unrelated spell preserves it. INFERRED spell membership. |
| `C_ReportSystem.SendReport` | `Blizzard_ReportFrameShared.toc:5–7` (Both), `ReportFrameShared.lua:233` | Friend and crafting-order request payloads retained and typed local responses delivered. INFERRED local success. |
| `SocketInventoryItem` | `Blizzard_UIPanels_Game_Mainline.toc:20–21`, `Mainline/PaperDollFrame.lua:1685` | Two equipped item slots open their own socket panel; nonsocketed control does not. INFERRED shared selection policy. |
| `C_IslandsQueue.QueueForIsland` | `Blizzard_IslandsQueueUI.toc:5–10` (standard, LOD), `Blizzard_IslandsQueueUI.lua:201` | Original queue callback retains each selected difficulty. INFERRED local request only. |
| `IsInsane` | `Blizzard_UnitFrame_Mainline.toc:41` (mainline Game), `Mainline/InsanityBar.xml:3`, `Mainline/InsanityBar.lua:16` | Supplied form activation toggles the original glow, fill and animation. INFERRED state. |
| `C_ArtifactUI.IsArtifactItem` | `Blizzard_Tutorials.toc:5,14` (standard), `Blizzard_Tutorials_Professions.lua:123` | Artifact excluded and ordinary candidate selected by original tutorial. INFERRED owned-item artifact ID classification. |
| `NotWhileDeadError` | `Blizzard_UIParentPanelManager.toc:6`, `Shared/UIParentPanelManager.lua:213` | Two disallowed panels report dead-player errors but open normally after reviving. INFERRED error dispatch. |
| `C_Transmog.ExtractTransmogIDList` (correction, not new name) | `Blizzard_TransmogShared.toc:2–5` (LOD Game), `Blizzard_TransmogShared.lua:363` | Two mixed-radix v1 lists select distinct head/shoulder appearances and preserve signed sentinel. VERIFIED 70688 immediate hex prefix; malformed-input recovery UNKNOWN. |

Declarations: `Blizzard_APIDocumentationGenerated/ArtifactUIDocumentation.lua:702`, `IslandsQueueUIDocumentation.lua:42`, `ReportSystemDocumentation.lua:126`, `GameErrorDocumentation.lua:28`, `PlayerScriptDocumentation.lua:1144`, `TransmogDocumentation.lua:26`. The other five legacy names have no matching generated declaration; their original call sites and secure publication rows establish the shape. Native questions are recorded in the lane evidence directory.

## Forever ping action and world observations

VERIFIED (70707 pinned consumer): the selected `Blizzard_PingUI.toc` loads `Blizzard_PingManager.lua`; the manager calls separate spell, category and item send methods at lines 250–271. `DeterminePingTarget` calls world selection only after the UI receiver lookup misses (144–173); `SendContextualWorldPing` calls the immediate world sender (191–202). INFERRED: host action and cursor-hit rows support these routes without claiming native acquisition policy or geometry. See [ping observation contract](../../specs/forever-ping-action-and-world-observations.md).

VERIFIED (70707 pinned consumer): `[Family]` resolves to Mainline on Forever; Channels `VoiceUtils.lua:88` resolves a voice status name from game-message data. Shared `SlashCommands.lua:509,1282` invokes enemy-player targeting and taxi benchmark setting. Mainline `UnitPopupButtons.lua:377` distinguishes an observed group member from a solo player, and selected FrameXML `PetHappiness.lua:100` reads a stable-slot diet. See [basic observations](../../specs/forever-basic-service-reads.md#additional-selected-forever-observations).


### Forever gamepad, item confirmations, and score links

VERIFIED: Forever selects Mainline item dialogs and the original merchant refund callback through `Blizzard_StaticPopup_Game.toc:3,5–7`. Camelot overrides the armor warning at `Camelot/GameDialogDefs.lua:3–5`, not the pending equip and conversion callbacks. R88h245 confirms the pending-index role and the separate conversion identity, not settlement or lock timing.

VERIFIED: `Blizzard_Gamepad.toc:5,26–27` selects the stance radial; `Blizzard_GamepadActionBars.toc:5,20,33–34` selects the ranged shortcut and interaction action. The latter writes the tap/hold choice before interaction. R88h245 distinguishes the direct gamepad Boolean from the modifier-inverts-default path.

VERIFIED: `Blizzard_UIPanels_Game.toc:145–147` selects both the dungeon-score tooltip and its chat link handler. `Blizzard_SharedXML.toc:173–174` and `Blizzard_ActionBar.toc:22,27` select the macro-ping receiver and the action button template. This proof does not require the unselected Challenges panel.

VERIFIED: R88h245 found zero rows in the Forever base MountEquipment table. Do not use the Retail mount equipment rows to prove a reachable Forever slot. See [contracts and known limits](../../specs/forever-api-gaps-26.md).


## Pet Journal, LFG reward hover, and Adventure Map inset inputs

- **VERIFIED:** Retail `Blizzard_Collections_Mainline.toc:16` selects Shared Pet Collection (card calls at 1254 and 1310); Forever `Blizzard_Collections.toc:28–31` selects Classic for Camelot (587, 594, 628–629). Handoff 1062bb1f differentiates primary species and owned instance restrictions. See [pet item and ordinary journal metadata](../../specs/pet-info-by-item.md).
- **VERIFIED:** Retail `Blizzard_GroupFinder_Mainline.toc:12–13` selects Shared LFGFrame; reward hover at 1520–1537 is distinct from proposal hover at 994. Forever `Blizzard_GroupFinder.toc:10` excludes Camelot, while VanillaStyle TOC line 5 allows it and line 24 selects listing XML. See [encounter rows](../../specs/lfg-encounter-rows.md).
- **VERIFIED:** Forever `Blizzard_UIPanels_Game.toc:213–214` selects `Camelot/PVPRankFrame.lua` (91, 134, 260). Weekly cap difference is cumulative reputation, not rank count. See [Forever panel projections](../../specs/forever-original-panel-projections.md).
- **VERIFIED:** The retained Adventure Map refresh binds eight fields (`Blizzard_AdventureMap.lua:76–78`); `Blizzard_AdventureMapInset.lua:68–91` consumes the fixed count and separate tile data. The original full map initialization in the standalone harness was not established; the test invokes the selected tile builder without changing C_Map. See [inset projection](../../specs/adventure-map-insets.md).
