## [2027-01-01] add | The simulator core is ten crates

`wow-ui-sim-core` is divided into `sim-base`, eight leaf crates and the top crate ([page](design/core-leaf-crates.md)). Document paths follow the moved files.

## [2026-12-31] add | All widget types on every client with widgets

The stock widget sets exist from the start, `A_Admin.SetUIWidgetSet` supplies any of the 32 record types, and Mists, Era and Anniversary publish all getters ([page](systems/ui-widget-manager-state.md)).

## [2026-12-28] fix | The environment cleanup stays

The simulator no longer publishes again the store, token and secure-helper names that `Blizzard_EnvironmentCleanup` removes ([audit](investigations/post-load-workaround-audit.md)).

## [2026-12-28] fix | The own valid rect decides draw, mouse and clip

A region under a parent without a point is drawn when its own targets are placed; a clipping frame without a valid rect leaves nothing (answer 445). See [unanchored frame render leak](investigations/unanchored-frame-render-leak.md).

## [2026-12-28] fix | Draw order of regions follows the last show

A region that is shown again draws on top of its layer; a show of its frame restores the attach order. `SetTexture` no longer moves a region ([spec](../specs/region-draw-order.md)).

## [2026-12-28] fix | Bytecode pack without frame IDs, index in memory

A Retail pack held 462 MiB of generated chunks that differed mostly in the frame ID. IDs and counter names are now chunk arguments, and a process keeps only the index of the pack ([investigation](investigations/bytecode-cache-growth.md), [spec](../specs/compiler-bytecode-cache.md)).

## [2026-12-27] fix | Tooltip center below textures and texts

The black fill over a Lua-owned tooltip `NineSlice` is gone, and a toplevel tooltip keeps its background below its rows ([investigation](investigations/tooltip-double-shell.md)).

## [2026-12-27] test | Remove the "legacy lookup" tests of the Classic clients

Ten test files demanded names that Retail retired between 9.0.1 and 10.0.7 to be functions on Mists (21 of them also on Era and Anniversary). None of these names is in the native list or in a stock file of the client. The older patch audits that report "Mists legacy lookup passes" describe names that the simulator made up at that time.

## [2026-12-27] fix | No garrison namespace on the Classic clients

Mists, Era, Anniversary and Wrath have no `C_Garrison` and no `GetGarrisonTalentCostString`. The native lists of Mists, Era and Anniversary have no garrison function (answer 385); for Wrath, which has no list, this is INFERRED: no stock file uses the namespace. `C_GarrisonInfo` is on no client: it is in no stock file and in no native list. The Classic map and unit menus define garrison code but do not run it. Not compiled yet when this entry was written.

## [2026-12-27] fix | Mip levels only for TRILINEAR

`LINEAR` and `NEAREST` draw level 0 of a smaller picture, as the client does (answer 367). `TRILINEAR` mixes two levels of the file. The simulator makes no levels. See [mip levels](../specs/bc-mip-levels.md) and [rendering pipeline](systems/rendering-pipeline.md).

## [2026-12-25] implementation | Eight integration test targets

The test modules compile into `integration_00` to `integration_07` from committed lists; `prefork_full_ui` needs its feature by name ([rules and commands](../remote-builds.md#integration-test-targets)).

## [2026-12-25] implementation | Native method lists for widget types

On six clients an object has only the methods that the native list of its type has ([rule](../specs/method-surface-baselines.md)). Wrath has no list and keeps its hand-written exclusions. Not compiled yet when this entry was written.

## [2026-12-24] fix | String targets of SetPoint

A string in `SetPoint` or `SetAllPoints` is one global name, looked up once; a missing name is a Lua error ([rule](../specs/string-anchor-targets.md)). The late lookup of names is gone.

## [2026-12-23] fix | XML anchor targets

An XML anchor finds its target once and is dropped with a warning if there is none ([rule](../specs/xml-load-order.md)). INFERRED for Wrath 12340: `ArenaEnemyFrame1..5Status` loses its anchor. Mists party power bar digits anchor to their siblings again: the text that names a frame is also the text that its anchors search with.

## [2026-12-23] implementation | Reputation state in Rust

No client has a Lua reputation state. Mists shows the factions of its own client table, and its `C_Reputation` has only the native members ([spec](../specs/mists-reputation-fixture.md)).

## [2026-12-23] implementation | GlobalColor rows of each client

Mists, Era, Anniversary and PTR have their own `C_UIColor.GetColors` rows. On every client a color constant that the client does not define is nil; the white default is gone ([catalog](systems/global-color-catalog.md)).

## [2026-12-23] implementation | Mists wardrobe

The Mists Appearances tab loads its vendor files and uses 5.5.4 rows ([investigation](investigations/appearances-wardrobe-api.md#mists)).

## [2026-12-23] investigation | Test loop experiments

Recorded in [test runtime optimization](investigations/test-runtime-optimization.md#test-loop-experiments--2026-12-23) what was kept, and why another memory allocator, a shared small-test environment and bootstrap bytecode were rejected.

## [2026-12-23] fix | Equipment-set locks without admin input

[Equipment-set locks](systems/equipment-set-locks.md) derive from the cursor, mail draft, trade offer and slot locks. The `native-unknown:` errors for missing observations and unknown sets are gone.

## [2026-12-23] fix | Default Edit Mode places with a saved layout

Updated [EditMode Layout](investigations/editmode-layout.md#default-places-after-a-restart-with-a-saved-layout-2026-12-23): the simulator no longer replaces `GetDefaultAnchor`.

## [2026-12-23] implementation | Named objects on all clients

The first non-nil global keeps a frame name on every client. Removed bootstrap tables and the Mists CharacterFrame preload that took names of vendor XML ([rule](investigations/duplicate-named-region-binding.md)).

## [2026-12-22] implementation | Named regions and special textures

Updated [Duplicate Named Region Binding](investigations/duplicate-named-region-binding.md): the first non-nil global keeps a region name, and XML special textures no longer call public setters.

## [2026-12-22] implementation | Edit Mode session copies

Linked the [Edit Mode crate](design/api-domain-crates.md#edit-mode) to the contract for changes kept between sessions.

## [2026-12-22] implementation | Cached textures without an install

Documented the [read-only extract-cache lookup](systems/casc-asset-cache.md#without-an-install).

## [2026-12-22] investigation | Edit Mode unset layout

Updated [EditMode Layout](investigations/editmode-layout.md): file slots are 0-based, an unset layout reads 1, and the October reading of file value 2 is superseded.

## [2026-12-22] implementation | Addon source domain

Documented the [addon file, chunk and module identity crate](design/api-domain-crates.md#addon-source) and updated the module import page and specification.

## [2026-12-22] implementation | Edit Mode domain

Documented the [Edit Mode cache and layout crate](design/api-domain-crates.md#edit-mode) and updated two specifications.

## [2026-12-22] implementation | Input domain

Documented the [input style and spatial target selection crate](design/api-domain-crates.md#input) and updated three specifications.

## [2026-12-21] implementation | Inventory domain

Documented the [borrowed inventory views](design/api-domain-crates.md#inventory) and updated the inventory specifications.

## [2026-12-21] design | API domain crates

Recorded the [game-rule model and Lua adapter boundary](design/api-domain-crates.md) and corrected the source paths in six game-rule specifications.

## [2026-12-21] implementation | XML VectorGraphics item 46

Corrected [layered VectorGraphics](systems/xml-template-system.md#layered-vectorgraphics) for parsed-but-ignored alpha and hidden attributes, Forever child color, the warning before the region cursor write, clamped draw sub-level, and default parent points.

## [2026-12-21] implementation | XML VectorGraphics

Added [layered VectorGraphics](systems/xml-template-system.md#layered-vectorgraphics) through the existing factory and added named and unnamed regions to the XML warning cursor.

## [2026-12-21] implementation | Empty FontString rectangle

Recorded [item 45](investigations/fontstring-anchor-sizing.md#empty-text-automatic-extent-item-45): empty FontString metrics are zero and the automatic raw rectangle has a nonzero floor. The text change gate does not control measurement inputs or the public empty text value. Item 47 separates stored measurements from rectangle invalidation; see the same investigation.

## [2026-12-20] implementation | Heartbeat layout demand

Recorded the [item 5 native addresses and mixed-branch fix](investigations/rect-query-validity.md#heartbeat-drain-visibility-2026-12-17). A visible dependent can settle its hidden anchor without settling an independently dirty hidden sibling. The reverse walk keeps skipped invalid dependents queued so that `Show()` can wake them, including when the skipped frame was already stored by containment. Item 44 confirms line-endpoint demand, rejects hidden button-state demand, and confirms Show requeuing of skipped dirty frames.

## [2026-12-20] implementation | CreateAnimation inherited nodes

Recorded [item 43](systems/xml-template-system.md#createanimation-inherited-nodes-item-43): missing or active entry nodes fail before append; cycles found during traversal do not undo creation. Item 43b records nonfatal missing-descendant diagnostics, nil-only ordinary global publication, and virtual `<Font>` lookup. It replaces the earlier pre-allocation rejection for missing descendants.

## [2026-12-20] implementation | Native widget ownership

Recorded the verified [Slider thumb](investigations/hybrid-scrollbar-thumb-texture.md), [EditBox-owned Font](../specs/editbox-text-font.md), [animation targets](../specs/animation-factory.md), and [Forever tooltip owner arguments](../specs/tooltip-owner-anchors.md#profile-scope).

## [2026-12-20] investigation | Wowless wrapper types

Recorded the [v2 fixture's wrapper metadata mismatch](investigations/wowless-generated-wrapper-types.md) and the pinned Retail and Forever sources that distinguish it from a simulator defect.

## [2026-12-20] implementation | AnimationGroup warning location

Updated the [XML warning cursor](systems/addon-loading.md#animationgroup-warning-location) for region, anchor, handler, and top-level dispatcher writes. Standalone top-level AnimationGroups do not emit looping warnings.

## [2026-12-20] implementation | Forbidden view review

Separated [named-view field policy](../specs/script-object-environments.md#admitted-script-methods-on-forbidden-views) from native evidence and recorded [public parent-key identity](systems/lua-api.md#native-widget-argument-and-parent-key-rules), PTR evidence limits, and the retained [Wowless-only heartbeat rules](investigations/rect-query-validity.md#heartbeat-drain-visibility-2026-12-17).

## [2026-12-20] investigation | Wowless and native behavior

Recorded native and Wowless evidence for [widget arguments and parent keys](systems/lua-api.md#native-widget-argument-and-parent-key-rules), [forbidden views](../specs/script-object-environments.md#admitted-script-methods-on-forbidden-views), [standard-library entries](../specs/lua-table-extensions.md#tablewipe), [XML compile reports](systems/addon-loading.md#inline-xml-script-compile-reports), and [immediate event removal](../specs/frame-event-removal.md).

## [2026-12-20] implementation | Region-template name matching

Updated [factory name lookup](systems/xml-template-system.md#factory-names-and-xml-declarations) after the case-insensitive validation check accepted names that the region resolver could not apply.

## [2026-12-19] implementation | Profile enums and screen queries

Updated the [Lua API system](systems/lua-api.md#profile-enum-publication-and-display-queries-2026-12-19-lane-h) with lane H's pinned Forever enum corrections, table-identity preservation, and live Rust screen-dimension bindings. Product declarations and selected Blizzard consumers supply the evidence; unobserved native constants and event behavior remain outside this change.

## [2026-12-19] implementation | XML region and animation templates

Recorded [literal Lua factory names and XML declarations](systems/xml-template-system.md#factory-names-and-xml-declarations), including enum defaults and bounds on scale-animation evidence.

## [2026-12-19] investigation | Forever module caller attribution

The generic Lua wrapper replaced module caller frames at tail calls. Recorded why [Forever uses a direct module alias](systems/addon-module-imports.md#content).

## [2026-12-19] implementation | XML script groups and Font objects

Recorded the [duplicate XML binding cause](systems/addon-loading.md#fast-xml-script-groups) and the Font object behavior in the [Lua API system](systems/lua-api.md). Correct invalid-type diagnostics now let Wowless reach its Font checks; they did not change Font methods themselves.

## [2026-12-18] implementation | TOC filename precedence

Recorded [profile suffix order and the Anniversary Vanilla exception](systems/client-profiles.md#toc-discovery-srcloadermodrs).

## [2026-12-18] implementation | Heartbeat layout visibility

Recorded [visible-frame heartbeat dirty drain](investigations/rect-query-validity.md#heartbeat-drain-visibility-2026-12-17), including deferred roots kept master-shaped in `rect_dirty_ids`, mutation-point wakeups, live highlight slot mapping, memoized ancestor visibility, and master synchronous paths.

## [2026-12-15] implementation | XML and callback boundaries

Recorded [XML identity, macro setter lifetime, and event eligibility](systems/addon-loading.md#xml-identity-and-startup-callbacks).

## [2026-12-15] implementation | Observable frame and namespace state

Recorded the [stalled hidden-anchor assertion](investigations/rect-query-validity.md#setter-invalidation-and-read-scope) and the change to [modern C namespace diagnostics](systems/addon-loading.md#missing-c-members-f0-2026-10-20).

## [2026-12-12] documentation | Session TOC locale

Recorded the [locale input and cache lifetime](systems/addon-loading.md#session-toc-locale-and-cache), including XML and secure dependency selection. The [regional locale contract](../specs/toc-regional-text-locale.md) distinguishes profile rules from pending execution proof.

## [2026-12-12] documentation | Retail UI audit 63

Recorded [the five UI changes and their evidence limits](investigations/consumer-selection-and-red-proof.md#retail-ui-audit-63-primary-stats-tooltips-and-queue-entries) from merge `2af49134fc`.

## [2026-12-10] investigation | Retail release layout timing

Recorded the timing boundaries and a cycles, cache and page-fault baseline in the [layout profile](investigations/layout-profile.md#retail-release-gate-follow-up-december-10-2026).

## [2026-12-09] implementation | Forever mail, currency, and unit-frame refresh

Recorded [Audit 50 routes and R88h248 evidence limits](investigations/forever-visible-ui-audit50.md).

## [2026-12-09] implementation | Retail equipment, Wardrobe, loot slots and mail

Recorded [Audit 50 original consumers and R88h243 evidence limits](investigations/retail-visible-ui-audit50.md).

## [2026-12-09] implementation | Forever audit 49

Recorded the [selected consumers and producer boundaries](investigations/forever-visible-ui-audit49.md) and the [supplied mirror timer contract](../specs/mirror-timer-events.md).
## [2026-12-09] implementation | Forever gamepad, item confirmations, and score links

Recorded the selected routes and R88h245 evidence limits in [[consumer-selection-and-red-proof]].

## [2026-12-09] implementation | Retail Mount Journal chat links

Recorded the [stock modified-click route](investigations/consumer-selection-and-red-proof.md#retail-mount-journal-chat-links) and the three distinct link results. R88h244 now defines ordered row acceptance and the exact-one model gate. The same entry links to the Retail pet and palette preservation cases.

## [2026-12-09] investigation | Retail and Forever EditBox text dispatch

Updated the [EditBox contract](../specs/editbox-text-position-selection.md#cursor-geometry-follow-up) and [event system](systems/event-system.md#onupdate-tick) to distinguish native R88h233 dispatch from simulator host-boundary policy.
## [2026-12-09] implementation | Retail score and Wardrobe chat links

Recorded the [Audit 49 original consumers and R88h242 limits](investigations/retail-visible-ui-audit49.md).

## [2026-12-09] implementation | Retail equip prompts, choice rewards, and graphics presets

Recorded original Game load routes, conversion popup reuse, and native evidence limits for pending-item and selector queries.
## [2026-12-09] implementation | Retail inventory, Calendar and Toy Box

Recorded [Audit 48 original consumers and R88h237 evidence limits](investigations/retail-visible-ui-audit48.md).
## [2026-12-09] implementation | Forever pet bar, possession, and portrait refresh

Recorded the [original consumer routes and R88h241 evidence limits](investigations/consumer-selection-and-red-proof.md#forever-pet-bar-possession-and-portrait-refresh).

## [2026-12-09] implementation | Retail macro, repair, keystone and merchant routes

Recorded [Audit 47 original consumers and producer boundaries](investigations/retail-macro-repair-and-merchant-cursors.md).

## [2026-12-08] implementation | Glue creation reset and Retail spatial targeting

Recorded the selected Glue and Game routes in [[consumer-selection-and-red-proof]].
## [2026-12-08] implementation | Retail display, social and local action consumers

Recorded ten selected Game consumer routes and the 70688/70783 evidence boundary in [[consumer-selection-and-red-proof]].
## [2026-12-08] implementation | Forever Black Market, repair, and bindings

Recorded the [stock consumer routes and native limits](investigations/consumer-selection-and-red-proof.md#forever-black-market-repair-and-original-bindings).

## [2026-12-08] implementation | Retail vehicle, walk and hostile-player bindings

Recorded the original ten binding routes and the 70688/70783 evidence boundary in [[consumer-selection-and-red-proof]].
## [2026-12-08] implementation | Retail companion, auction, and flight feedback

Recorded [Audit 46 original consumers and producer boundaries](investigations/retail-companion-auction-flight-feedback.md).

## [2026-12-08] implementation | Retail reward, glyph, area and movement consumers

[Original Retail routes](investigations/consumer-selection-and-red-proof.md#retail-quest-glyph-area-query-and-movement-bindings) record the R88h224 area, glyph and autorun evidence and remaining native limits.

## [2026-12-08] implementation | Retail quest, input and basic API consumers

[Selected original Retail consumer routes](investigations/consumer-selection-and-red-proof.md#retail-original-quest-input-specialization-reporting-and-item-consumers) record ten API selections, the hex importer correction, and native evidence limits.

## [2026-12-08] implementation | Forever action pings, targeting, and service reads

[Selected original routes](investigations/consumer-selection-and-red-proof.md#forever-ping-action-and-world-observations) record the original consumers and native observation limits.

## [2026-12-07] implementation | Retail tutorial, guild, listing, and collection consumers

Recorded the ten Retail API consumer routes in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Forever cast targets, realm policy, minimap, and ping controls

[Selected Forever consumers](investigations/consumer-selection-and-red-proof.md#forever-cast-targets-realm-policy-minimap-and-ping-controls) distinguish game, Glue, and load-on-demand routes.

## [2026-12-07] implementation | Game UI portraits and secure unit clicks

Recorded the routes for supplied portrait art and Rust click profiles in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Retail WoW Token confirmations

Recorded the auction quote, redemption and logout presentation boundaries in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Retail loot history

Recorded R88h210's encounter and drop keys and the supplied observation path in [[retail-loot-history]].

## [2026-12-07] implementation | Retail secure combat log

Recorded R88h206’s combat-log count, seek, publication, and refusal boundaries in [[combat-log-history]].

## [2026-12-07] implementation | Retail console, cinematics, lore, report sender, and expansion locks

Recorded pinned selected consumers and the limits of the supplied state in [[consumer-selection-and-red-proof]].

## [2026-12-07] investigation | Retail secure dependency XML names

Updated [the investigation](investigations/retail-secure-dependency-xml-replay.md) to record the inferred separation of secure name publication from ordinary XML lifecycle execution.

## [2026-12-07] implementation | Forever console, difficulty, skills, social, and referral consumers

Recorded the R88h202 behavior and selected Forever routes in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Checkout DPI, profession selection, and unit spell clicks

Recorded the R88h204 native limits and selected UI routes in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Forever trade and mail controls

Recorded the selected controls and then-open sell-price policy in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | LFG and Recruit-A-Friend consumers

Recorded the R88h197 backfill, queue and claim evidence in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Addon-chat restriction, map emotes, and name rejection

Recorded the R88h199 native limits and selected routes in [[consumer-selection-and-red-proof]].

## [2026-12-07] investigation | Atlas device setup under the lib runner

[GPU test lifetimes](investigations/parallel-gpu-test-lifetimes.md#atlas-device-creation-when-the-vulkan-hardware-icd-is-unavailable) distinguishes adapter selection from GPU lifetime overlap.

## [2026-12-07] implementation | Forever basic service reads

Recorded selected original consumers and the R88h196 evidence boundary in [[consumer-selection-and-red-proof]].

## [2026-12-07] implementation | Scenario areas, anima requests, and item sounds

[Original consumer and native boundaries](investigations/consumer-selection-and-red-proof.md#scenario-areas-anima-requests-and-recraft-sound) record the map, Sanctum, and recraft paths (R88h195).

## [2026-12-06] implementation | Forever island, Sanctum and spell observations

Recorded the original selected consumers and native limits in [[consumer-selection-and-red-proof]].

## [2026-12-09] implementation | Forever watched reputation, loot, portraits, recap and totems

Recorded original routes and their native limits in [[forever-reputation-loot-party-recap]].

## [2026-12-04] investigation | Forever visible UI audit 18

Recorded the original producer boundaries and R88h174 evidence in [[forever-visible-ui-audit18]].

## [2026-12-04] implementation | Retail task and gossip option inputs

Recorded the original mixed-choice currency ordinal, gossip option addressing and request/reply boundaries in [[consumer-selection-and-red-proof]].

## [2026-12-04] investigation | Retail visible UI audit 18

Recorded the twelve original consumer routes and the R88h171 evidence boundaries in [[retail-visible-ui-audit18]].
## [2026-12-04] implementation | Bank and merchant inventory producers

[Bank and merchant inventory](systems/bank-and-merchant-inventory.md) records the R88h168 bank-slot evidence, selected consumers, and the limits of simulated settlement.
## [2026-12-04] investigation | Forever visible UI audit 17

[Combat Log history](systems/combat-log-history.md), [hostile target selection](../specs/target-selection-history.md), and [Edit Mode layout sharing](../specs/edit-mode-layout-sharing.md) record the simulator model changes and the R88h169 native evidence boundaries.

## [2026-12-04] implementation | Virtual gamepad runtime

[Virtual gamepad runtime](systems/virtual-gamepad-runtime.md) records the modeled catalog and the INFERRED selection and output contract.
## [2026-12-04] investigation | Retail visible UI audit 17

Recorded the ranked producer boundaries and the verified initial chat routing failure in [[retail-visible-ui-audit17]].

## [2026-12-03] investigation | Grouped fixtures in production

Recorded in [test runtime optimization](investigations/test-runtime-optimization.md#grouped-fixtures-did-not-run-in-production--2026-12-03) why the grouped-fixture allowlist never reached a batch, why cost isolation defeated it, and why thread-local template registries failed most families.

## [2026-12-03] investigation | Store notices and housing observations

VERIFIED: three original Retail tests reject fixed Lua values and pass with Rust snapshots. [R88h161 evidence boundaries](investigations/store-and-housing-observations.md).

## [2026-12-03] investigation | Retail visible UI audit 13

Documented five producer registration gaps and the model and native evidence limits in [[retail-visible-ui-audit13]].

## [2026-12-03] investigation | Forever visible UI audit 13

Recorded the five producer findings and linked their separate contracts in [audit 13](investigations/forever-visible-ui-audit13.md).

## [2026-12-03] implementation | Forever outfit models

Extended the shared [outfit model](systems/transmog-outfits.md) to Forever applied/viewed selection, sheathe choices and linked-slot topology; documented native evidence limits.

## [2026-12-02] implementation | LFG party, map labels and combat messages

Documented the original Retail Queue Status association, Forever area label, and Retail/Forever combat-log message publication and storage in their system pages and linked contracts.

## [2026-12-02] investigation | Retail pet tooltips and Inspect talents

Updated [[retail-visible-ui-audit8]] with the original parser failure and the 70783 effect catalog. Added the read-only remote tree to the [Inspect reply contract](../specs/inspect-specialization-cache.md).

## [2026-12-02] investigation | Retail visible UI audit 10

Recorded [Retail audit-10 causes](investigations/retail-visible-ui-audit10.md), event boundaries, and the correction to the currency observation.

## [2026-12-02] implementation | Guild rewards list

[Guild rewards](systems/guild-rewards-list.md) records the original Guild Benefits list, item metadata join and separate request and notification boundaries (R88h155).

## [2026-12-02] implementation | LFG ready-check observations

[LFG ready checks](systems/lfg-ready-check.md) records the original Retail prompt, independent battleground list and local reply boundary (R88h155).

## [2026-12-02] investigation | Camelot visible UI audit 9

Recorded [original Camelot consumers and their producers](investigations/forever-visible-ui-audit9.md), with separate evidence for pinned behavior and simulator rules.

## [2026-12-02] investigation | Aggregate test targets

Recorded the [folded target names and matched compile measurements](investigations/compile-bin-lockwatch.md#aggregate-test-targets), including the opposite results of the two Forever blocks.

## [2026-12-02] implementation | Garrison talent and tree reads

Linked [Garrison talent reads](systems/garrison-talent-reads.md) to the Sanctum feature selector, the pinned Retail data and the host progress input. Recorded the Order Hall currency and tier reads, completion boundary, and inherited XML FontString `parentArray` defect.

## [2026-12-02] investigation | Retail visible UI audit 9

Recorded [six producer fixes and their original consumers](investigations/retail-visible-ui-audit9.md) with the known limits of the R88h154 request and spell-data evidence.

## [2026-12-02] investigation | Retail visible UI audit 9

Recorded [Retail audit-9 original-consumer boundaries](investigations/retail-visible-ui-audit9.md) and separated observed request results from inferred simulator settlement.

## [2026-12-01] investigation | Camelot visible UI audit 8

Recorded [seven Camelot original-consumer producer boundaries](investigations/forever-visible-ui-audit8.md) and R88h149 evidence limits.

## [2026-12-01] implementation | Retail War Mode and rated PvP observations

Added [War Mode and ratings](systems/pvp-war-mode-and-ratings.md), including the selected original consumer contracts and pending R88h150.

## [2026-12-01] implementation | Covenant Sanctum catalog

Added the [Sanctum feature catalog and cost-derived currency types](systems/covenant-sanctum-catalog.md) from R88h151.

## [2026-12-01] implementation | Required guild rename

Added the [required rename flag](systems/guild-rename-requirement.md) from R88h151 and the original Communities alert test.

## [2026-12-01] investigation | Retail visible UI audit 8

Traced [seven ranked failures](investigations/retail-visible-ui-audit8.md) to API/model or XML producers and reconciled R88h144 and R88h147.

## [2026-12-01] investigation | Camelot visible UI audit 7

Recorded the [original Camelot routes and producer contracts](investigations/forever-visible-ui-audit7.md).

## [2026-12-01] investigation | Invasion, toast, binding and performance consumers

[Original consumer selection](investigations/consumer-selection-and-red-proof.md#retail-and-forever-invasion-toast-and-performance-observations) distinguishes the two invasion providers, the separate toast lists, and the Retail-only RPE dialog (R88h146). It records the Retail profiler sample mismatch from visible UI audit 8.

## [2026-12-01] implementation | Quest and transmog control producers

Replaced the selected Retail [quest-session controls](systems/quest-session-controls.md), [campaign-header refresh](systems/campaign-data.md) and [weapon sheathe choices](systems/transmog-outfits.md#weapon-sheathe-choices) defaults with host-backed models. Documented unknown client rules separately from R88h138/R88h144 findings.

## [2026-12-01] investigation | Retail visible UI audit 7

Recorded [the base replay and original-consumer producer boundaries](investigations/retail-visible-ui-audit7.md), with native evidence limits from R88h142.
## [2026-12-01] investigation | Quest map observations

Added [Retail and Forever quest map consumer selection](investigations/consumer-selection-and-red-proof.md#retail-and-forever-quest-map-observations), compared the RED failure boundaries, and linked the supplied-input contract.

## [2026-12-01] investigation | Camelot visible UI audit 6

Recorded the [Camelot producer boundaries](investigations/forever-visible-ui-audit6.md) and linked the existing Paladin stance note to the profile-specific roster.

## [2026-11-30] investigation | Retail visibility, color and error audio

Added [Retail consumer selection and evidence limits](investigations/consumer-selection-and-red-proof.md#retail-visibility-color-and-error-audio) for frame visibility, combat-log colors (R88h138) and vocal error sounds (R88h135).
## [2026-11-30] investigation | Retail map highlights, LFG incentives and client scenes

[Retail map and service observations](investigations/retail-map-and-service-observations.md) ties three original UI outcomes to Rust model inputs and records the scope of R88h140.

## [2026-11-30] investigation | Chromie Time title geometry and supplied service panels

[Center and edge constraints](systems/layout-system.md#center-and-edge-constraints-on-an-unset-axis) records the verified zero-width Chromie Time title and INFERRED solver rule (R88h129). [Interaction input contracts](../admin-api/interactions.md) and [housing bulletin inputs](../admin-api/housing.md) distinguish supplied service state from unknown native policy. Macro title draw ordering remains UNKNOWN (R88h130); no NineSlice policy change.
## [2026-11-30] investigation | Camelot taxi maps and Chat Channels

Added the [Camelot follow-up](investigations/retail-visible-ui-audit6.md#camelot-follow-up-taxi-maps-and-chat-channels) for the original panel routes and native evidence R88h137.

## [2026-11-30] investigation | Retail visible UI audit 6

Added [Retail visible UI audit 6](investigations/retail-visible-ui-audit6.md) with the original-consumer root causes, inferred host-input contracts, and Covenant drawing-order residual.
## [2026-11-30] investigation | Retail callback data

Recorded the [Covenant Sanctum and Inspect Guild failures](investigations/retail-callback-inputs.md). The callback input failures are VERIFIED; native no-guild return values and timing remain UNKNOWN.

## [2026-11-30] investigation | Forever starter class spellbooks

Updated [Forever Camelot catalog isolation](investigations/forever-camelot-catalogs.md#starter-class-spellbook-and-action-fixture) with exact 70707 class ability and icon records, the inferred starting-fixture policy, and R88h121 limitations.

## [2026-11-30] investigation | Compact raid and Retail class spellbook

[Compact raid layout mode replay](investigations/raid-layout-mode-replay.md) records the verified Boolean/index mismatch and the missing original Edit Mode group-mode callbacks. [Spellbook follow-ups](investigations/spellbook-r88m4-followups.md#retail-class-selection-audit-5) records the verified single-Paladin catalogue defect, exact 70783 source rows, and INFERRED class membership and notification rules.

## [2026-11-30] investigation | Inline coin paths and regionless tooltip rows

Updated [rendering pipeline](systems/rendering-pipeline.md#inline-icons-in-text) with the original LFD reward and Mythic+ affix screenshot controls. R88h109 leaves texture path limits UNKNOWN; full path retention is INFERRED. The simulator paint-width disagreement is VERIFIED.

## [2026-11-29] investigation | Westfall map canvas occlusion

Updated [rendering pipeline](systems/rendering-pipeline.md#scroll-child-group-outer-ordering) with the baseline screenshot isolation and R88h104 scroll-child outer-key rule. Retail native ordering is VERIFIED; the matching Forever group path is INFERRED.

## [2026-11-29] implementation | Minimap radius, threat palette and store visibility

Updated the [minimap contract](../specs/minimap-filter-default.md), [combat host inputs](../admin-api/combat.md) and [StorePublic model](systems/store-public-eligibility.md). INFERRED: the original HybridMinimap and UnitFrame read supplied radius/palette observations; the store inbound interface sends visibility notifications. Native initial values and remote store effects remain unknown.

## [2026-11-29] investigation | Retail money labels and inherited region keys

Updated [layout system](systems/layout-system.md#fontstring-minimum-paint-height-and-inherited-xml-keys) with original consumer evidence and R88h102 uncertainty; no native parity claim for the clipped Delves reward label.

## [2026-11-29] investigation | Camelot catalog migration regressions

Updated the [Camelot catalog investigation](investigations/forever-camelot-catalogs.md) with profile startup selection, explicit quest scenarios, exact exploration overlays, verified 70707 talent-icon byte recovery and the inferred class-stat model (R88h101: native coefficients UNKNOWN).

## [2026-11-29] investigation | Bag title occlusion and Edit Mode grid

Updated [the rendering pipeline](systems/rendering-pipeline.md#deferred-text-and-nested-wrappers) with isolated bag-title/NineSlice captures and the original Edit Mode translucent border.

## [2026-11-28] investigation | Equal-level region ordering

Updated [the rendering pipeline](systems/rendering-pipeline.md#deferred-text-and-nested-wrappers) with the Professions parchment overlap and shared render-group ordering. The DFS order remains available to splice repairs; render buckets interleave ordinary region slots at equal owner strata and level. Native provenance: R14 Q1–Q5, R88h78.

## [2026-11-29] investigation | Content-key texture caches and Forever stats pane

Updated [CASC asset cache](systems/casc-asset-cache.md) and [Forever atlas data](../specs/forever-atlas-data.md). **VERIFIED:** stale Retail campsite bytes differ from the installed build; the Forever original ScrollBox provider has 31 entries but a zero visible extent because its anchor references an atlas element absent from the old export. Use content-key extracts/crops and atlas metadata from the selected UI build. Preserve unverified bytes when the Forever root is nonresident; no Blizzard Lua or stat computation changes.

## [2026-11-28] investigation | Intrinsic region sizes and wrapped labels

Updated [the layout system](systems/layout-system.md#intrinsic-region-sizes-and-wrapped-text) with the Retail visible-panel investigation. Original consumer RED/GREEN evidence distinguishes intrinsic dimensions, atlas sizing, and animation enumeration from wrapping and line-budget semantics inferred from public UI code. No Blizzard UI code was changed.

## [2026-11-28] investigation | Retail secure dependency XML replay

Updated [the investigation](investigations/retail-secure-dependency-xml-replay.md) with the final-code result and pending R88h4 question. **VERIFIED (exact final Retail run at 373c970dd):** the AutoComplete secure-dependency test still fails after the CreateFrame change, while six selected Glue tests pass. **INFERRED (R88g.1, R88t.t1/t2):** the cited evidence does not establish XML replay for an already ordinary-loaded dependency, so the loader rule remains unchanged.

## [2026-11-27] investigation | Forever hero icon and Camelot spellbook regressions

Updated [the hero icon investigation](investigations/hero-spec-icon-bug.md) and [Camelot geometry](systems/forever-camelot-spellbook.md#first-open-geometry-forever-70707). **VERIFIED (simulator and selected XML/Lua):** render buckets consumed stale layout, atlas replacement retained the old numeric texture ID, and the old GPU reference excluded real overlapping solid and multi-quad draws. Forever first opens the Camelot spellbook minimized and uses one view; the new geometry lock follows the selected XML/Lua and the passive test clicks to Protection page two. No vendor UI changes.

## [2026-11-26] implementation | Documented API surface audit

Added the [API surface audit contract](../specs/api-surface-audit.md) and marked the `data/blizzard/wow-client-diff` function/namespace diffs as stale in [their README](../../data/project/wow-client-diff/README.md). **VERIFIED (exact Retail and Forever runs):** Retail has 2,802 documented functions without a raw runtime function or with only a temporary Lua workaround; Forever has 2,453. Each is listed with a category in `tests/data/api_surface/<profile>-missing.txt`. The test fails on a new gap, on a stale entry, and on a wrong workaround label.

## [2026-11-26] investigation | Restricted environment item helper bindings

Added [the restricted-environment investigation](../investigations/restricted-env-item-helpers.md). **VERIFIED (current simulator):** the tainted Retail full-UI consumer and the Forever selected-addon closure each expose `IsHelpfulItem`, `IsHarmfulItem`, and `HasAction` through the original secure snippet. **UNVERIFIED:** the cause of the earlier nil-call report; no simulator producer was changed.

## [2026-11-25] investigation | Hidden CurrencyTransfer EditBox startup notification

Added [the CurrencyTransfer/EditBox investigation](investigations/currency-transfer-hidden-editbox-startup.md) and linked it from the [EditBox contract](../specs/editbox-text-position-selection.md). **VERIFIED (cached UI source and simulator loader):** the menu is constructed hidden, its `OnLoad` resets the amount input before currency selection, and the loader drains after the complete top-level frame. Exact Retail and WoW Forever startup regressions pass; both final stock captures return byte-exact `[]`, exit 0. Strict nil-ID Usage behavior remains unchanged. **INFERRED — R88g8 (native evidence pending):** retain hidden EditBox text notifications until a visible host boundary.

## [2026-11-25] investigation | ObjectiveTracker dirty startup-shaped fixture

Added [the investigation](investigations/objective-tracker-dirty-fixture.md). **VERIFIED (Retail and Forever exact tests):** the startup-shaped tracker fixture now loads the original SplashFrame provider and renders seeded quests 80000 and 80001 after watch events, timer drains, and OnUpdate ticks. The prior failure was the omitted provider causing the first original update to error before quest enumeration; no timer drain or vendor source changed.

## [2026-11-25] implementation | Frame-level delta and Forever Settings canvas

Updated the [frame-level propagation contract](../specs/frame-level-propagation.md) and the [Settings startup investigation](../investigations/addon-startup-settings-and-item-load.md). **VERIFIED (R14 Q6, `pr46-49-decomp-answers.md:2225-2239`):** `SetFrameLevel` shifts same-strata descendants by the parent's delta, including fixed-level children, and skips different-strata subtrees. **INFERRED (R15; native evidence pending):** Forever's original Settings canvas registration and category selection need no post-load visibility wrapper. **VERIFIED (Retail):** all 45 selected frame-level/strata tests pass, including the connected talent-edge update. **VERIFIED (Forever):** the focused frame-level, fixed XML child, talent-edge, and original Settings canvas tests pass. **VERIFIED (builds):** the requested Forever, Mists, Wrath, Retail and PTR profile checks report zero warnings. **VERIFIED (Retail/Forever lua-errors):** both runs exit 1 with the same two baseline errors after normalization of only the template-method-handler digest.

## [2026-11-25] implementation | Retail/Forever MapCanvas wrapper retirement

Updated the [post-load workaround audit](investigations/post-load-workaround-audit.md). **VERIFIED (simulator source and exact profile tests):** Retail and WoW Forever use original MapCanvas methods and modeled map state; the scroll-container, zoom-query, and viewport-scale wrappers are no longer registered on those profiles. Other profiles retain the legacy wrapper.

## [2026-11-24] implementation | Retail hooksecurefunc dispatcher taint

Updated the [taint system](../systems/taint-system.md#retail-hooksecurefunc-dispatcher). **VERIFIED (Retail exact prefork test and full-addon run):** the `securecall` factory keeps the AuraContainer hook dispatcher secure, the target secret-texture error count is zero, and no new errors appear; direct tainted secret-string rejection remains enabled.

## [2026-11-24] implementation | Retail/Forever supplied owned-house replies

Updated the [Lua API system](systems/lua-api.md) and [M5 service contract](../specs/c-factory-m5-services.md); documented `A_Admin.SetPlayerOwnedHouses` in [admin API housing inputs](../../admin-api/housing.md). **VERIFIED (pinned Retail/PTR UI caches):** the standard-game Housing Dashboard TOC selects a `GetPlayerOwnedHouses()` consumer and the API documentation defines `HouseInfo` fields and the `PLAYER_HOUSE_LIST_UPDATED` payload. **VERIFIED (Forever TOC and simulator game-type filter):** Forever excludes `standard`, so it does not select this consumer. **INFERRED (R88fj; native evidence pending):** Retail requests queue one event per call for a later timer tick; PTR retains its temporary empty-list response.

## [2026-11-23] implementation | Retail/Forever Kiosk session input

Added [the Kiosk session system page](../systems/kiosk-session.md) and [admin API contract](../../admin-api/kiosk.md). **VERIFIED (pinned caches):** Retail and Forever generated API docs have no Kiosk/C_Kiosk declaration; Blizzard_Kiosk assigns fields to an existing Kiosk namespace. **INFERRED (R88fd (native evidence pending)):** the empty-session defaults and host-supplied fields are simulator scenario behavior. **VERIFIED (simulator):** exact Retail original LFD consumer test passes 1/1; its startup emits the existing CurrencyTransfer required-argument error.

## [2026-11-23] investigation | Forever Encounter Journal selection

Updated [addon loading](systems/addon-loading.md#addon-discovery-and-toc-parsing). **VERIFIED (simulator selection logic and pinned TOCs):** Forever's Encounter Journal root TOC is restricted before its Mainline entries load; Retail selects the Mainline TOC and boss-list consumer.

## [2026-11-23] implementation | Forever Player Spells outfit list

Updated the [Forever outfit contract](../specs/forever-camelot-spellbook.md), [shared catalog contract](../specs/outfit-catalog-lookups.md), and [outfit model](systems/forever-camelot-spellbook.md). **INFERRED (R88ex; native evidence pending):** an empty Forever outfit catalog returns no values, matching `MayReturnNothing` and guarded `GetOutfitsInfo() or {}` consumers. **VERIFIED (simulator):** exact Player Spells toggle proof passes with an empty catalog and with two AddNewOutfit records after A_Admin capacity input; Retail compile passes with zero warnings.

## [2026-11-23] investigation | Clicked first-install saved variables

Added [the investigation](investigations/clicked-first-install-savedvariables.md) and linked it from the Mythic+ startup comparison. **VERIFIED (same Retail simulator binary and addon root):** two Clicked errors with SavedVariables disabled; zero with the current ClickedDB loaded in an isolated session. **INFERRED (bundled AceDB and Clicked source):** first-profile callback order reaches blacklist refresh before its local config is initialized. No simulator change was made.

## [2026-11-23] implementation | Script bucket throttle

Updated the [throttle contract](../specs/script-bucket-throttle-limits.md) and linked it from the [watchdog system](../systems/script-execution-watchdog.md). **VERIFIED (R88bn):** Retail/Forever registered CVar defaults and Retail refill behavior. **INFERRED (R88bn; native evidence pending):** restricted charging pauses during the existing startup watchdog phase and starts at burst capacity after it ends; tainted addon code uses a per-addon bucket, and Forever mirrors Retail refill. Normal-bucket execution classes and native balance ownership remain unknown.

## [2026-11-23] investigation | Mythic+ map request reentrancy

Added [the investigation](investigations/mythic-plus-map-request-reentrancy.md) and linked it from the [request contract](../specs/mythic-plus-map-info-request.md). **VERIFIED (same-root Retail runs after merging master `e6407a379`):** both revisions discovered 78 addons and loaded 49; master recorded 10 unique errors / 159,423 occurrences, while the branch recorded 7 / 7 with no recursion, stack-overflow, instruction-budget, or watchdog error. AllTheThings loaded on both; only master reported its instruction-budget errors. The branch still reports one `Blizzard_ChallengesUI` nil-map-row error and two `Clicked` errors; their scope and evidence labels are in the investigation.

## [2026-11-23] implementation | EditBox host-boundary notifications and currency transfer queries

Updated the [event system](systems/event-system.md), [Lua API system](systems/lua-api.md#retailforever-account-currency-transfer), and [EditBox contract](../specs/editbox-text-position-selection.md#cursor-geometry-follow-up); the [currency transfer contract](../specs/currency-transfer-eligibility.md) now covers amount/source queries. **VERIFIED (simulator):** text-change handlers can drain at host return separately from cursor layout. R88h233 leaves that native timing UNKNOWN. **VERIFIED (simulator):** the exact Retail TokenFrame amount-selector path passes after real ScrollBox layout; the Retail/Forever startup captures contain only the approved CurrencyTransfer required-argument error and its ScriptErrors echo. Startup is not clean.

## [2026-11-22] system | Script execution watchdog

Added [the watchdog system page](../systems/script-execution-watchdog.md) and updated the simulator contract and diagnostics docs. **VERIFIED (R88bn, Retail/Forever):** no native instruction-count quota; the VM polls elapsed time every 10,001 dispatch steps and raises `script ran too long`. **INFERRED (R88bn):** millisecond thresholds are 19,000 through initial world entry and 200 afterwards. Current runtime proof is tracked in the lt-50f6 handoff.


## [2026-11-21] implementation | Retail/Forever transmog set relations

Updated the [Wardrobe API investigation](investigations/appearances-wardrobe-api.md) and [relation contract](../specs/transmog-set-relations.md). **VERIFIED (simulator):** the exact loaded `WardrobeSetsDataProviderMixin` test passes on Retail and Forever with two supplied records and distinct primary appearance IDs; both no-addons/no-saved-vars `lua-errors` runs return `[]`, and Forever→Mists→Wrath→Retail compile receipts report zero warnings. **INFERRED (R88cs pending):** catalog relation semantics beyond the tested consumer projection remain provisional; the temporary Lua body is byte-identical.

## [2026-11-20] implementation | Trilinear mipmapped RGBA GPU atlas

Added per-cell RGBA mip chains down to 1×1 and cell-clamped trilinear sampling to reduce aliasing on downscaled icons. Generated mips retain premultiplied RGB through filtering to avoid dark fringes at transparent edges; mip 0 retains straight alpha for magnification. See [rendering pipeline](systems/rendering-pipeline.md).

## [2026-11-20] correction | Secure dependency replay rule

Updated [addon loading](systems/addon-loading.md#secure-dependency-replay-and-library-allowlist). **VERIFIED (simulator source):** Forever replay membership now follows enabled secure TOC dependency closure; secure dependency passes skip XML for already ordinary-loaded dependencies instead of naming `RaidWarning.xml`. **INFERRED (R88cj pending):** the dependency-closure selector matches native behavior; evidence is pending. Exact private-aura, secure-replay and secure-XML tests pass on Retail and Forever; stock no-addons/no-SavedVariables scans return `[]`.

## [2026-11-20] implementation | Secure XML mixin environment

Updated [addon loading](../systems/addon-loading.md#secure-dependency-replay-and-library-allowlist). Retail's original PrivateAura OnEnter failed because secure XML resolved a stale public `GameTooltipDataMixin` without its late-added accessor. XML resolution now follows the active secure-addon context; Forever also replays `Blizzard_SharedXMLGame` to provide `TooltipDataHandlerMixin.ProcessInfo`; secure loads skip duplicate `RaidWarning.xml`. Exact original hover tests pass on both profiles, and stock no-addons/no-SavedVariables lua-errors scans return `[]`. **INFERRED (R88cd):** native secure XML mixins resolve from the active addon environment.

## [2026-11-20] implementation | Shared Retail/Forever outfit catalog

Updated the [outfit catalog contract](../specs/outfit-catalog-lookups.md), [Forever spellbook contract](../specs/forever-camelot-spellbook.md), [Forever spellbook model](systems/forever-camelot-spellbook.md), and [tooltip contract](../specs/tooltip-outfit.md). `SimState.transmog_outfit_catalog` is now the sole outfit-record store; Forever retains a three-state list marker, not duplicate rows. Proof is recorded in the lane handoff.

## [2026-11-20] implementation | Retail/Forever combat-log history

Updated the [history contract](../specs/combat-log-history-state.md) and [system page](../systems/combat-log-history.md). **INFERRED (fixture parity):** Rust now owns the Retail/Forever history, cursor, settings and filter-settings handle; host input supplies records and no events are synthesized. **VERIFIED (simulator):** the selected original processor's empty and two-record refilter test passes on Retail and Forever. Native return details, filter rules, event ingestion and lifecycle remain UNKNOWN. The required profile compiles pass; Mists and Wrath each report two known `tooltip_for_cost_currency` dead-code warnings.

## [2026-11-19] investigation | Forever spell action-bar status

Added [the investigation](../investigations/forever-spell-action-bar-status.md). **VERIFIED (Forever generated docs and exact full-UI test):** C_Spell passive/ranged API shapes, C_ActionBar slot-query shape, and passive/slotted/unslotted/ID-0 results. **INFERRED:** Forever uses the Retail host passive-mask model. **VERIFIED (simulator source):** `setToSearch` filtering remains unmodeled.

## [2026-11-19] implementation | Retail gamepad addon queries

Updated the [gamepad system](../systems/gamepad-mapped-state.md#retail-device-queries) and [contract](../specs/forever-gamepad-enabled.md). **VERIFIED (Retail generated docs):** the signatures and return shapes. **INFERRED (simulator mapping):** with no device input, `GetAllDeviceIDs` returns an empty table, `GetDeviceRawState` returns nil, and `IsEnabled` reads the existing CVar; no physical-device model was added.

## [2026-11-19] implementation | Supertracked item text

Updated the [SuperTrack system](../systems/super-track-state.md#supertracked-item-text) and [contract](../specs/super-track-state.md). **VERIFIED (Retail declaration):** `GetSuperTrackedItemName` may return no values; a present result contains two strings. **INFERRED (simulator mapping):** the empty item-text input returns no values. Its native writer remains UNKNOWN.

## [2026-11-19] investigation | Retail AllTheThings name lookups

Added [the investigation](../investigations/retail-allthethings-name-lookups.md). **VERIFIED (Retail 12.1.5.70783 DB2):** full readable SpellName and AreaTable name indexes remove the original ATT nil-name errors. **VERIFIED (slot-3 trace):** the residual PLAYER_LOGIN callback consumes 9,200,201 instructions and calls neither name lookup; three later ADDON_LOADED errors begin at the exhausted limit.

## [2026-11-19] design | Compact Retail name indexes

Updated [the generated-data design](../design/generated-data-crates.md#retail-db2-name-indexes) with compact binary format, pinned provenance, data sizes, warm compile comparison, and 44 ns steady lookup timing.

## [2026-11-18] implementation | Sliced mask textures

The [rendering pipeline](systems/rendering-pipeline.md#sliced-mask-textures) records **INFERRED (ordinary texture slice semantics):** a MaskTexture with slice margins keeps its margins and stretches its centre; no native MaskTexture slice evidence was found. **VERIFIED (simulator unit tests):** quads split at slice lines, corner and centre UVs match the expected mapping, texture requests move with the split quads, and no-centre masks use whole-stretch behavior. **INFERRED (consumer code):** EllesmereUI's rounded tooltip corners depend on the kept margins. Masks larger than their region (native corner shrinking) remain unmodelled.

## [2026-11-18] correction | Retail SellPrice gates

Corrected the broad host gate in the [tooltip contract](../specs/tooltip-data-serialization.md) and [Lua API page](systems/lua-api.md#retail-sellprice-line-r88pp1). **VERIFIED (R88aw):** supported routes have distinct preview and instance-status inputs, and known ItemSparse flags decide exclusion. **INFERRED (simulator mapping):** generated metadata drives those known flags; host inputs remain only for unavailable bag status, calculated prices, and prepared quantities.

## [2026-11-18] implementation | RegisterUnitEvent unit scan

Updated the [event-system record](../systems/event-system.md#frame-registerunitevent-unit-scan-r88aj) and [contract](../specs/register-unit-event-units.md). **VERIFIED (R88aj):** four-position scan rules are established for Mists, Retail and Forever; Mists rejects the documented unknown `boss6`–`boss8` tokens. **VERIFIED (Mists simulator):** 3/3 original-consumer/boundary cases and 2/2 unit-scan cases pass. Retail/Forever secret-state and forbidden-aspect inputs remain UNKNOWN and empty by default.
## [2026-11-18] investigation | Panel triage A

The [panel triage](investigations/master-test-fixture-triage.md#panel-triage-a-lt-d032-2026-11-18) records original startup-owner omissions, the source-backed geometric achievement assertion correction, and intentional profession RED. Scope is Retail only with four compile gates; provisional non-Retail fallback restorations were removed.

## [2026-11-18] implementation | Retail role and friends settings

The [social settings investigation](../investigations/retail-social-settings.md) separates the verified R88ap.3–4 Boolean rules from inferred host type tags/settings bytes and unknown writers/events. Original UnitPopup and FriendsFrame consumers supply regression coverage.

## [2026-11-18] implementation | Retail cinematic summary

The [cinematic summary investigation](investigations/retail-cinematic-summary.md) separates the verified R88ap.1 ID lifecycle and nil/string contract from inferred host data and argument admission. The original MovieFrame dialog is the regression consumer.

## [2026-11-18] implementation | Retail social-UI policy

The [social-UI policy investigation](investigations/social-ui-policy.md) records the R88ap.6 one-Boolean contract, explicit empty-default host input, selected FriendsFrame consumer, and unknown writers/events. Other profiles retain their existing behavior.

## [2026-11-17] system | Retail Guild faction group

Added the [Guild faction group system page](systems/guild-faction-group.md) and [contract](../specs/guild-faction-group.md). **VERIFIED (R88ap.2):** player-object absence returns zero values; otherwise race-linked faction flags follow 4→0, 2→1, 1→0, else -1, with no guild test. **VERIFIED (simulator source):** the raw per-race flag input is empty by default. **UNKNOWN:** raw Retail DB2 rows and native object-unavailable conditions. **INFERRED (DB2 export build 70448):** the contract records classification outputs as context only; the simulator does not seed them. **VERIFIED (Retail runtime):** the byte-identical GuildNews consumer test and callable-wrong overlay controls pass; the three focused API cases pass, including guild-membership independence.

## [2026-11-18] investigation | Retail bag tracker fixture lifecycle

The [panel fixture investigation](investigations/showuipanel-toggle-fixture-owners.md#retail-bag-tracker-lifecycle-lt-c0e6) records the missing per-addon completion event. Original TokenUI creates the bag tracker after `ADDON_LOADED`; assertions and vendor code remain unchanged.

## [2026-11-17] verification | Mists Glue chat placeholder and movie flow

Updated the [investigation](investigations/mists-glue-intro-movie-login.md) and [Glue login contract](../specs/glue-login-flow.md). **VERIFIED (source at `e9ec1c669`):** the shared loader already rejects the Game-only chat add-ons; `chat_window_defaults` created the synthetic frame before screen selection. Bootstrap now skips that placeholder only on Mists Glue and does not hide it. **VERIFIED (Mists integration run):** login boot passes 1/1, edit-box focus passes 1/1, and the focused movie/API tests pass 16/16; the build reports zero warnings. **INFERRED (R88ar, 70631 applied to cached 70268):** the original Mists Glue login does not load the Game-only chat add-ons.

## [2026-11-17] investigation | Mists Glue intro movie login

Added the [investigation](investigations/mists-glue-intro-movie-login.md). **VERIFIED (Mists 5.5.4.70268 cache):** the selected original GlueParent/MovieFrame path hides AccountLogin and its edit boxes. **VERIFIED (R88ao, Mists Classic 5.5.4.70631):** cursor global scope and movie return/finish semantics. **INFERRED:** first launch applies the 70631 default/display values to the 70268 cache. **UNKNOWN:** offline StartMovie outcome; its host input stays empty by default.

## [2026-11-17] verification | Mists MovieFrame Missing Rec mapping

Updated the [investigation](investigations/mists-glue-intro-movie-login.md) and [Glue login contract](../specs/glue-login-flow.md). **INFERRED (simulator mapping):** absent Movie records return `(false, 2)` while explicit host outcomes remain available. **VERIFIED (Mists simulator at source `7158e98de`):** original login boot passes 1/1 with AccountLogin visible, edit-box focus passes 1/1, and `glue_login::mists_` passes 15/15. **VERIFIED (Retail 12.1.5.70783 at the same source):** `cinematic_summary` passes 2/2. **VERIFIED (profile gates at source `f420c5c15`):** Forever, Mists, Wrath, and Retail compile-only targets pass with zero warnings.

## [2026-11-17] verification | Retail PerformanceBar tooltip

**VERIFIED (final source):** Retail's byte-identical RED/GREEN original-consumer test passes 1/1; constant-`(1,1)` protocol and bandwidth-from-`GetNetStats` mutants fail at their tooltip assertions. PTR, Forever and Mists fallback-preservation tests pass 1/1. The final five-profile all-targets no-run matrix has zero warnings; Wrath remains compile-only. See the [PerformanceBar contract](../specs/performance-bar-queries.md) and handoff for hashes.

## [2026-11-17] system | Retail PerformanceBar network queries

Added the [PerformanceBar query system page](systems/performance-bar-queries.md) and linked it from [[lua-api]]. **VERIFIED (R88ap.7/.8):** Retail 12.1.5 returns bandwidth zero and two ordered protocol codes. **INFERRED (simulator mapping):** absent host input maps to `(0,0)`. **INFERRED (70783 tooltip):** codes 1/2 display as TCP/UDP; live endpoint values and their update path remain UNKNOWN.

## [2026-11-17] implementation | Retail call-pet flyout spell results

Updated the [call-pet contract](../specs/call-pet-spell-info.md) and [Spellbook follow-ups](investigations/spellbook-r88m4-followups.md#retail-call-pet-flyout). **VERIFIED (Retail simulator):** the original ActionBar flyout keeps named and unmapped spells, hides empty/missing names, and rejects a callable-wrong producer. **UNKNOWN:** same-build spell-ID rows and the runtime pet-info writer remain empty-default host inputs.

## [2026-11-17] verification | Retail mask-2 original CooldownViewer consumer

**VERIFIED (Retail 12.1.5.70783 simulator run):** the callable-wrong sum-then-divide RED failed at count 6 versus expected 5; the byte-identical original-consumer GREEN passed 3/3, including empty and ±1 candidate fallbacks. **UNKNOWN:** native property identity and decoding.

## [2026-11-17] implementation | Retail mask-2 alternate reagent division

**VERIFIED (Retail 12.1.5.70688, R88p.p3):** mask 2 selects per-item division only for qualifying signed values, then sums without a second division. The [spell-count investigation](investigations/spell-count-r88p.md) records the empty-default candidate seam; native property identity and decoding remain UNKNOWN.

## [2026-11-17] verification | Mists GlueGameLogo current-mode consumer

**VERIFIED (Mists 5.5.4.70268 simulator, target `0f35a8833`):** the original consumer regression passes 1/1 and records a no-payload update. Broader CharacterSelect/Login selectors remain gated after separate simulator failures outside R88ak; their native behavior is not claimed.

## [2026-11-17] implementation | Mists current-mode record from R88ak

Updated the [Glue login contract](../specs/glue-login-flow.md) and [fixture-triage investigation](investigations/master-test-fixture-triage.md). **VERIFIED (Mists Classic 5.5.4.70631):** the getter returns one current mode ID or nil at -1. **UNKNOWN:** the runtime writer was not identified. **INFERRED (Mists 5.5.4.70268):** the simulator applies that getter to the selected GlueGameLogo consumer through the existing CVar input.

## [2026-11-17] investigation | Master test fixture and profile triage

Added the [investigation](investigations/master-test-fixture-triage.md). **VERIFIED (Retail 12.1.5.70783):** several exact failures came from partial fixtures that omitted selected Blizzard owners. **UNKNOWN (Mists 5.5.4.70268):** `GetCurrentGameModeRecordID` return data and lifecycle await R88ak.

## [2026-11-17] investigation | Questie login coroutine bit library

Added the [investigation](investigations/questie-login-bit-library.md) and [contract](../specs/bit-library.md). **VERIFIED:** Lua count-hook sampling put 97.7% of Questie's login-thread instructions in the simulator's Lua `bit` fallback; the native `bit` library returns byte-identical results on a 40,056-call corpus and cuts Mists timer 12 from 12.96–21.92 s to 0.67–1.02 s (longest callback 286–378 ms → 49–101 ms). rilua per-call closure-taint lookups and per-read slot-taint key copies remain; they are proposed, not changed.

## [2026-11-17] fix | Parse each addon TOC once per UI session

Updated the [investigation](investigations/addon-metadata-lookup-performance.md#repeated-toc-parsing-fixed-lt-498d) and added the [TOC session cache contract](../specs/toc-session-cache.md); fixed three lt-45c1 doc nits. **VERIFIED:** stock Blizzard startup and fixture addon lists, metadata, enable state, load traces and `lua-errors` are identical before and after on PTR, Forever, Mists and Retail; Mists Questie third-party pre-load 2.81–4.17 s → 0.33–0.58 s and peak `VmHWM` about −310 MiB.

## [2026-11-17] investigation | Addon metadata lookup performance

Added the [investigation](investigations/addon-metadata-lookup-performance.md) and [contract](../specs/addon-metadata-lookup.md); updated [[addon-loading]]. **VERIFIED:** `GetAddOnMetadata` reads drop from 892–2,408 µs to 0.47–1.62 µs on the QuestieDB Mists TOC, and Mists startup with Questie completes instead of timing out at 90 s. Case-variant duplicate keys now resolve to the last TOC line instead of random hash order.

## [2026-11-16] revision | Retail StoreSecure consumer RED and notifications

Updated the [StoreSecure contract](../specs/store-secure-catalog.md), [system page](systems/store-secure-catalog.md), and [RED proof record](investigations/consumer-selection-and-red-proof.md#retail-storesecure-callable-producer-red). **VERIFIED (R88ad.1):** product override colors use a new `ColorMixin` table with RGB fields only. **VERIFIED (R88ad.2):** purchase-list responses queue and coalesce a zero-payload update. **INFERRED (simulator policy):** the update flushes at the next `fire_on_update_timed` boundary before frame OnUpdate handlers. **VERIFIED (Retail RED):** seven callable wrong-producer selectors fail through original StoreUI or CatalogShop consumers.

## [2026-11-16] implementation | Retail StoreSecure catalog inputs

Added the Retail catalog state contract and system page. **VERIFIED (R88ad.1/R88ad.2, Retail 12.1.5.70688):** catalog readers, availability/list writers, currency lookup, and request limits have explicit native behavior. **VERIFIED (simulator source):** unknown runtime rows remain empty host inputs, and only Retail selects the new model; uncovered profiles retain bootstrap behavior. The pinned 12.1.5.70783 StoreUI and CatalogShop consumers remain unchanged. The verified `GetEntryInfo.alreadyOwned` snapshot behavior is recorded in the [contract](../specs/store-secure-catalog.md) and [system page](systems/store-secure-catalog.md).

## [2026-11-17] fix | Retail flag-3 Lua closure taint

Updated the [taint system](systems/taint-system.md#dual-lua-environment), [load-phase contract](../specs/addon-load-phases.md#r88y-verified-secure-publication), and index. **VERIFIED (simulator source at `0f5ada40a`):** the Retail publisher copies a Lua closure's taint stamp to its distinct clone with rilua's public taint API and leaves an unstamped clone unstamped. **VERIFIED (simulator test at `f68ef3fbc`, 28/28):** ordinary and secure calls return equal secure-state and stack-taint results. **VERIFIED (overlay RED):** the exact taint test fails when the copy step is removed; the logged mismatch is in the handoff report.

## [2026-11-17] verification | Retail R88n.11b flag-3 function identity Evidence: pr46-49-decomp-answers.md, sections R88n.11b.

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and [load-phase contract](../specs/addon-load-phases.md#r88y-verified-secure-publication). **VERIFIED (simulator source at `0710907`):** the generic publisher creates a distinct `LuaClosure` with the same prototype, captured upvalue references, and function environment; Rust closure handling is unchanged. **VERIFIED (simulator tests at `0710907`):** 31 existing namespace producers and 3 `C_Texture` producers have distinct ordinary/secure functions, while the 14 unimplemented members remain absent; representative color-conversion and atlas-query results match.

## [2026-11-17] system | Secure environment profile scope (decision A)

Updated the [taint system](systems/taint-system.md#dual-lua-environment), [add-on loading](systems/addon-loading.md) and the index row. Retail 12.1.5 keeps the evidence-based strict model; PTR, Mists, WoW Forever, Wrath, Era and Anniversary keep master `4f073e8ea` behaviour through temporary `secure_env_global_snapshot.rs` and `string_format_legacy.rs`. Runtime gate results are recorded in the lane REPORT. **UNKNOWN:** native secure publication outside Retail 12.1.5.

## [2026-11-16] investigation | Limited listfile reproducibility

Added the [investigation](investigations/limited-listfile-reproducibility.md) and [contract](../specs/limited-listfile-reproducibility.md). Current-master generation is byte-identical from the recovered, checksum-matching 202611141741 source; source/override/request/output drift now fails before writing. The coordinator confirmed the PR33 report did not retain row texts or source identity: the six original rows are UNRECOVERABLE and unpinned input drift is an INFERRED cause, distinct from the verified pinned-source reproduction.

## [2026-11-16] investigation | Retail master Unit secure route

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and [add-on load-phase contract](../specs/addon-load-phases.md#r88ac-globalstrings-secure-publication). **SOURCE-DERIVED (VERIFIED simulator source at master `725fb6e3a`):** the profile-tagged table records 173 distinct Unit-prefixed globals; Retail copies 153 compatibility entries, while the six VERIFIED R88y Unit rows use the publisher only on Retail and remain compatibility entries on uncovered profiles. The supplied R88ac supplement has no VERIFIED Unit-prefixed rows. The new profile guard checks `_G` registration, not secureenv membership. **UNKNOWN (R88ac.ac1, R88af.1/.2):** native secure publication. Master controls pass; candidate consumer and Retail Lua-errors proof is pending.

## [2026-11-15] verified | Retail LE_GAME numeric secure publication Evidence: pr46-49-decomp-answers.md, sections R88ac.ac3.

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and [add-on load-phase contract](../specs/addon-load-phases.md#r88ac-globalstrings-secure-publication). **VERIFIED (R88ac.ac3; supplement SHA-256 `107dad291c11c9a80949d7063e02d849bb394155663870db0631c96c54d9659b`):** the native numeric setter writes each Game `LE_GAME_*` name and ordinal to both destinations. **VERIFIED (simulator source/data intersection):** all 42 currently modeled `GAME_ERROR_STRINGS` names occur in the supplement; the code mirrors only those existing values. **UNVERIFIED:** targeted runtime and original-consumer results are pending.

## [2026-11-16] inferred | Retail legacy numeric secure mirror

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and [add-on load-phase contract](../specs/addon-load-phases.md#r88ac-globalstrings-secure-publication). **VERIFIED (R88ac.ac3):** native code has a separate Game/Glue initializer that publishes 335 distinct numeric globals to both environments. **INFERRED (simulator source):** Retail mirrors its other existing integer definitions because the supplement does not give a per-name inventory for the shared set. No new constants are added, and no test asserts this inferred row set.

## [2026-11-15] inferred | Retail GlobalStrings secure mirror

The [taint system](systems/taint-system.md#dual-lua-environment) and [add-on load-phase contract](../specs/addon-load-phases.md#r88ac-globalstrings-secure-publication) record R88ac.ac2. **VERIFIED (native Retail 12.1.5.70688):** accepted GlobalStrings records write to both `_G` and the shared secure table under the Game/Glue Flags mask. **INFERRED (simulator source):** the Retail PHF map omits Flags, so its current rows are mirrored; no per-name flag claim is made, including for `RAID_TARGET_1`. No test asserts this inferred row set.

## [2026-11-15] system | Retail Constants.* secure publication

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and [add-on load-phase contract](../specs/addon-load-phases.md#r88t-secure-dependency-and-named-publication-routes). **VERIFIED (native Retail 12.1.5.70688, R88t.t2):** `Constants.*` tables use a no-flag secure-publication route. **VERIFIED (simulator source, commit `49e4d091d`):** Retail publishes generated constants data to secureenv while keeping missing and compatibility datasets ordinary-only. **UNVERIFIED:** the new `InventoryConstants` consumer test and final gates on this commit.

## [2026-11-15] correction | R88y flag-3 function identity Evidence: pr46-49-decomp-answers.md, sections R88y.

Updated the [taint system](systems/taint-system.md#dual-lua-environment) and the [R88y load-phase contract](../specs/addon-load-phases.md#r88y-verified-secure-publication). **RETRACTED:** the prior shared-identity conclusion came from simulator value copying and did not establish native identity. **VERIFIED (R88 series, Retail 12.1.5.70688 decomp line 13165):** flag-3 native C functions use separate zero-capture closures with the same handler. **VERIFIED (R88y.y2):** copied standard-library function values retain shared identity. **UNVERIFIED:** identity after later script replacement or deliberate aliasing; current tests do not claim it.

## [2026-11-15] system | Retail C_ColorOverrides R88y publication Evidence: pr46-49-decomp-answers.md, sections R88y.

Updated the [color-overrides system](systems/color-overrides.md) and its [feature contract](../specs/color-overrides.md). **VERIFIED (pinned CSV and simulator source at `5cd3cc29e`):** the six modeled members have VERIFIED flag-3 rows; Retail now uses the generic publisher, with the temporary fallback methods and custom bridge retired. The old two-member baseline was a pre-R88y preservation guard. The exact merged-head secure member-set test remains pending.

## [2026-11-15] investigation | Retail R88y string.split alias collision Evidence: pr46-49-decomp-answers.md, sections R88y.

[Post-load workaround audit](investigations/post-load-workaround-audit.md#retail-r88y-stringsplit-alias-collision) and [taint system](systems/taint-system.md#dual-lua-environment) record the verified native alias, the simulator's late overwrite and its Retail-only exclusion. RED/GREEN receipts are in the secure-env-shared handoff.

## [2026-11-15] system | Retail R88t dependencies and R88v source attribution Evidence: pr46-49-decomp-answers.md, sections R88t, R88v.

Updated the [add-on load-phase contract](../specs/addon-load-phases.md) and [taint system](systems/taint-system.md#dual-lua-environment). **VERIFIED (Retail 12.1.5.70688):** R88t dependency order and named publication; R88v.v4 shared source-exclusion state, suffix matching, and `CreateTexture`/`GetSourceLocation` output. **VERIFIED (simulator test at `adf8d25f9`):** the one-file source consumer passes through the secure registration object and ordinary `CreateTexture`, returns a saved `file:line`, and does not rescan an existing texture after exclusions change. At that earlier handoff, the full `C_ColorOverrides` stateful model was deferred; it is now integrated through R88y (see the current entry above). Ordinary-request failure-independence remains VERIFIED but untested; transitive copying remains UNKNOWN.
## [2026-11-15] fix | Retail Blizzard UI cache provenance

Updated the [cache system page](systems/casc-asset-cache.md#blizzard-ui-source-cache) and [CASC loading contract](../specs/casc-loading.md#pinned-blizzard-ui-source-cache). **VERIFIED (source and tests):** Retail and PTR share one exact provenance comparison against their active pin; mismatch excludes the cache and normal startup follows the existing sync path. Synthetic temp-cache tests cover matching 70783, stale 70575, and missing provenance. Other profiles retain their existing selection behavior.

## [2026-11-16] verification | Retail Glue login verifier remediation

Updated the [consumer-selection investigation](investigations/consumer-selection-and-red-proof.md), [lifecycle system page](systems/glue-login-lifecycle.md), [Glue login contract](../specs/glue-login-flow.md), and this index. **VERIFIED (code/test source `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** P1 projection and constant-true pending-getter mutants fail in direct 74 runs; the no-op Disconnect mutant fails in historical runs at `94e338f0cedfee6a14c88d6f5736d936ccb1fa6b`. Its three test bodies, disconnect fixture helpers, and production implementation are byte-identical through 74, so the RED is source-equivalent, not direct 74 execution. Six exact integration tests and the cleanup unit pass. The five-profile compile matrix completes with zero warnings; Retail `lua-errors` returns `[]`. **UNKNOWN:** native cancellation initialization/reset and native initial completion-state value.

## [2026-11-16] system | Retail Glue login lifecycle — previous candidate evidence

Created [the Retail Glue login lifecycle page](systems/glue-login-lifecycle.md). **VERIFIED (previous candidate, Retail 12.1.5.70783 runtime):** the original CharacterSelect consumers passed with their producers and failed inside original calls under a registration mutation; the full state-cleanup unit test passed; the five-profile compile matrix had zero warnings; and the StoreGlue missing-Disconnect expected-error boundary was replaced by a passing exact consumer test. This older test source does not replace the current verifier remediation gates. Native 70688 cache equivalence and the initial completion-state value remain UNKNOWN.

## [2026-11-15] revision | Retail Blizzard UI 70783 CDN metadata

Updated the [selected Retail target record](../updating-blizzard-ui-to-a-new-patch.md#retail-70783-metadata-refresh--november-15-2026), [client profiles](systems/client-profiles.md#runtime-cache), and [Glue Login contract](../specs/glue-login-flow.md#r62-retail-chat-evidence-boundary). **VERIFIED (local Retail CASC):** build key `bc493ecb2898766c0f8947a99b4b3d65` now selects CDN key `3363ac656da5f261cdc675ab28b2744c`; the 4,026-path manifest is byte-identical, and only the CDN key plus one PlayerChoiceOptionBase archive/offset changed. The three Retail patch-API cache hashes remain identical. **VERIFIED (70783 root and original TOC/Lua):** FDID `8547105` has no root-resolution row; the TOC selects `Shared/FloatingChatFrame.lua` and its Mainline family source, where the shared file defines `AllowChatFramesToShow` as true, while GlueParent's login policy returns false. **VERIFIED (70575 versus 70783 cache bytes):** the relevant addon TOC, shared/mainline FloatingChatFrame Lua/XML, and GlueParent Lua are byte-identical. **UNKNOWN:** which definition is live at the original consumer and the final native visibility result; follow-up `lt-0de8` owns that question.

## [2026-11-15] revision | Keystone selector proof and modifier-17 default

Updated the [Round 7 getter contract](../specs/tooltip-r7-getters.md) and [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation). **VERIFIED (R88z.z1 and simulator test):** absent modifier 17 uses key zero; a supplied map record selects its title, a confirmed miss uses the generic title, and unsupplied key zero remains neutral. **VERIFIED (selected-item test):** the title keeps the item's supplied quality. **INFERRED (simulator color mapping):** qualities 4 and 7 produce distinct colors; their exact numeric RGB mapping remains unknown. **VERIFIED (Retail integration executable SHA `2b63b54928c6a545e8fba95e07e0193de77e212c28c31d161c4193c98443c2e4`):** nine contract cases pass through the original ChallengesUI `OnEnter`; one separate test checks the INFERRED quality-color distinction. **VERIFIED (isolated RED/GREEN):** eight single-defect producer mutations fail at their matching consumer assertions. The generic-title formatter and found-empty-name filter have separate RED runs; test-source hashes are byte-identical across RED and GREEN.

## [2026-11-15] implementation | Retail slotted-keystone tooltip rows

Updated the [Round 7 getter contract](../specs/tooltip-r7-getters.md) and [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) with R88z.z1. **VERIFIED (Retail 12.1.5.70688):** map/generic title, power, optional resilient level, modifier heading and affix-name row selectors, formats, colors and relative order. **VERIFIED (simulator source):** all unavailable map/floor/condition/affix records use an empty-default host input; no catalog values or native writers are invented. **INFERRED:** rows append after common item rows and use the shared item-quality color mapping. **VERIFIED (Retail integration test SHA `0b681a9c80e852303c60f30aa431344a8f88788c`):** eight exact-listed original-consumer cases passed at that earlier revision. **VERIFIED (RED):** map/power, generic title, resilient level, and all-zero affix cases failed at the missing-title assertion after the original `OnEnter`; the class mismatch preservation case passed. Two affix-name RED runs first exposed a Lua table-string syntax error, fixed before GREEN.

## [2026-11-14] investigation | Retail secure tooltip color route — merged catalog

Updated [taint system](systems/taint-system.md#dual-lua-environment) with the merged catalog state. **VERIFIED (simulator source at `a941395885655f56edfcc1f57cac3fa1f0c853c7`):** the generated Retail catalog contains `TOOLTIP_DEFAULT_BACKGROUND_COLOR`, and `C_UIColor.GetColors` is registered through flag 3. **UNVERIFIED at that SHA:** the fallback-disabled PrivateAuras acceptance has not yet run against this data.

## [2026-11-14] investigation | Retail secure tooltip color route — pre-merge

**VERIFIED (simulator at `7f81a8853`):** `Color.lua` ran in secureenv, `GetCurrentEnvironment()` returned its `_G`, and the old `C_UIColor.GetColors()` payload lacked the tag used by `SharedTooltipTemplates.lua:57`; the fallback-disabled test was RED. **UNVERIFIED at that pre-merge SHA:** whether Retail's `GlobalColor` export contained `TOOLTIP_DEFAULT_BACKGROUND_COLOR`. No direct publication or guessed catalog row was added. Evidence: pr46-49-decomp-answers.md, sections R88g.2, R88n.9.

## [2026-11-13] system | Secure environment and dependency replay

Updated [taint system](systems/taint-system.md#dual-lua-environment) and [addon loading](systems/addon-loading.md#secure-dependency-replay-and-library-allowlist) with R88g/R88i and the fixed 39-name secure base. **VERIFIED (Retail simulator test, fallback cleared):** secureenv receives the original `TooltipDataProcessor`, `CopyTable`, and `GetFrameMetatable`; the next observed boundary is `TextureUtil.lua:122` (`Constants` nil), followed by `PrivateAurasUI.lua:1398` (`TextureKitConstants` nil). R88i.1 verifies the native pair-list route for `GetFrameMetatable`. `geterrorhandler` dual publication now follows BASELINE-39 membership. The Retail tooltip fallback remains until all cited consumers pass.
## [2026-11-15] implementation | Retail negative map assignments

Updated the [Retail map-world-position investigation](investigations/patch-8-0-1-api-audit.md#retail-map-world-position) and [contract](../specs/map-world-position.md). **VERIFIED (R88x):** negative `MapID` rows look up `AreaID` in AreaTable, skip a row on lookup failure, and accept a resolved unsigned-16 value of zero. **VERIFIED (12.1.5.70783 export):** AreaID 14620 has value 2444; AreaID 0 is absent from the complete table. **INFERRED:** the native u16 is DBD `ContinentID`; maps 1408/2311 remain unresolved with the committed 70783 data. Retail tests at source SHA `0e9b548b1d6e92939ccc3f4e84d48157ef3c89c3` resolve map 2147 and distinguish two input points. **VERIFIED (70783 rows and simulator HBD-style probe):** the no-world Zone set below map 3000 is 997, 1158, 1408, 1523, 2107, and 2311; maps 1408/2311 have only AreaID 0 rows, which the complete AreaTable export cannot resolve. **VERIFIED:** the full c_map_api run had 65 passes and only `test_ui_map_point_create_from_coordinates` and `test_ui_map_point_create_from_vector` failed. **UNVERIFIED (per task brief; no master comparison):** those two failures predate this lane.

## [2026-11-15] revision | Recipe-rank cache and keystone tooltip boundaries

Updated the [Round 7 getter contract](../specs/tooltip-r7-getters.md) and [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation). **VERIFIED (R88n.4a and simulator source):** recipe-cache insertion retains duplicate entries and makes distinct keys queryable; no native node layout is claimed. **VERIFIED (R88n.4/.4a):** keystone selection state, notification request, item-object lookup and shared item producer inputs are represented. **UNKNOWN:** whether recipe ranks use Azerite specialization wording; its exact question remains in the contract. R88z answered the earlier keystone-row question; see the implementation entry above. The four wording keys belong to the Azerite requirement path and were not applied to recipe ranks.

## [2026-11-15] revision | Retail C_ColorOverrides verification corrections

Updated the [spec](../specs/color-overrides.md), [system page](systems/color-overrides.md), and [consumer-selection record](investigations/consumer-selection-and-red-proof.md#retail-colormanager-and-c-coloroverrides). **CORRECTION (VERIFIED):** the earlier RED at `589d127` failed at a direct API call, not inside ColorManager. **VERIFIED (revision-1 tests):** the corrected RED fails at original `ColorManager.lua:66`; the secure snapshot matches the two master member names; explicit `playerColorOverrides` seams round-trip and replace stale records. Five final profile builds report zero warnings. **INFERRED:** setting encoding, event mapping, and local GlobalColor projection. **UNKNOWN:** automatic lifecycle triggers and final storage.

Updated the [spec](../specs/color-overrides.md), [system page](systems/color-overrides.md), and [consumer-selection record](investigations/consumer-selection-and-red-proof.md#retail-colormanager-and-c-coloroverrides). **CORRECTION (VERIFIED):** the earlier RED at `589d127` failed at a direct API call, not inside ColorManager. **VERIFIED (revision-1 tests):** the corrected RED fails at original `ColorManager.lua:66`; the pre-R88y secure snapshot matches the two master member names (a preservation guard before R88y); explicit `playerColorOverrides` seams round-trip and replace stale records. Five final profile builds report zero warnings. **INFERRED:** setting encoding, event mapping, and local GlobalColor projection. **UNKNOWN:** automatic lifecycle triggers and final storage.

## [2026-11-15] implementation | Retail C_ColorOverrides state

Initial implementation; see the revision entry above for the corrected RED attribution and the completed `playerColorOverrides` setting seam. **VERIFIED (implementation commit `2d1a14c8049ae890fdb28fdfc1752de88d3409b3`):** its exact consumer GREEN tests passed and its five-profile compile receipts reported zero warnings. The 70783 catalog projection and event mapping remain **INFERRED**; automatic reload/logout persistence remains **UNKNOWN**.

## [2026-11-15] implementation | Store Glue R88w

[Store Glue native contracts](../specs/store-glue-r88q.md) now include the non-consuming sorted shared-error reader, verified copy/event gates, zero-payload state notifications and bounded symbolic GUID parsing. UNKNOWN parsing seams remain neutral; PTR/Forever applicability remains separately INFERRED.

## [2026-11-15] implementation | Retail Store Glue R88q

[Store Glue VAS state](../specs/store-glue-r88q.md) records native returning paths, explicit host receive seams, original Glue consumers and bounded fallback retirement.

## [2026-11-15] investigation | ShowUIPanel toggle fixture owners

[Toggle fixture owners](investigations/showuipanel-toggle-fixture-owners.md) records independent achievement/housing fallback-retirement boundaries, original TOC owner loading and untouched out-of-scope panel failures. No guessed fallback restored.

## [2026-11-15] implementation | Retail quest-cache callbacks

Updated [consumer selection and RED proof](investigations/consumer-selection-and-red-proof.md#retail-quest-tooltip-consumers-and-host-input-seams) and the [Round 7 getter contract](../specs/tooltip-r7-getters.md). **VERIFIED (R88u):** the quest-log callback saves the request token/context, deduplicates pending entries, invokes mode 0 on arrival and modes 1/4 on unready destruction, and queues argumentless `QUEST_LOG_UPDATE` on success. **VERIFIED (simulator):** the selected ObjectiveTracker hover test covers two distinct items, an absent index, host arrival/destruction, and no stale pending state. **INFERRED:** TooltipInfo's non-ready zero-result path and the conditional autocomplete quest-ID payload; tests assert neither return arity nor that payload.

## [2026-11-15] implementation | Retail LFG reward writer

[LFG reward writer](../specs/lfg-reward-writer.md) records the verified enclosing-message writer, replacement readiness/groups/tiers, event ordering, original hover proof and transport/clear-route boundaries.

## [2026-11-15] implementation | Retail bag repair-cost projection

[Bag repair cost](../specs/bag-repair-cost.md) records R88n.4b positive-only top-level publication, empty host quotes, narrow ordinary-bag routing and original repair-mode money-line RED/GREEN. No price calculation, sell-price or battle-pet changes.

## [2026-11-15] fix | Retail CharacterCreate fallback retirement

Updated the [consumer-selection record](investigations/consumer-selection-and-red-proof.md#retail-charactercreate-consumer-selection), [fallback inventory](investigations/lua-owned-fallback-retirement.md#retail-character-create-fallback-retirement-queue-462), and [post-load workaround audit](investigations/post-load-workaround-audit.md#retail-glue-charactercreate-fallbacks). **VERIFIED (Retail 12.1.5 cache and test):** Glue selects the original CharacterCreate Lua/XML; inherited `BGTex` registration works; the Retail-only fallback exclusion uses `client_profile::ACTIVE`. The preservation test checks Human/Alliance and Orc/Horde, all four ordered and unique XML texture identities, four alpha results per selection, and original navigation outputs in two modes without submission. A second resolver test covers the Azerite `Plugs` parentArray and instance override; it does not claim runtime Azerite coverage. Non-Retail wrappers and the auth, default-parent, and Submit boundaries remain unchanged.

## [2026-11-15] implementation | Forever item-cooldown publication

[Forever item cooldown](../specs/forever-spell-item-cooldown.md) records matching pinned PTR/Forever declarations, narrow INFERRED publication, original Collections cooldown RED/GREEN and no-added-error proof. Retail absence and existing supplied-state policy remain unchanged.

## [2026-11-15] implementation | Spell-count R88r and Forever

[Spell-count corrections](investigations/spell-count-r88p.md) records verified numeric-path replacement bypass and accepted-secret conversion, with inferred Forever applicability through original selected CooldownViewer Lua. Forever count defaults are retired; metadata-source guards and property decoding remain unmodeled.

## [2026-11-15] correction | Retail tooltip sell-price contract

Updated the [tooltip serialization contract](../specs/tooltip-data-serialization.md) and [Lua API](systems/lua-api.md#retail-sellprice-line-r88pp1). **VERIFIED (R88p.p1):** an initial zero price omits type 11; emitted rows have empty text, default color, and `maxPrice` initialized to -1. The original Retail `SetItemByID` test checks two distinct backed prices and a zero-price item. **INFERRED:** `ItemInfo.sell_price` proxies the native unit-price calculation and the native masks map to ItemSparse column names. **UNKNOWN/unmodeled:** flag/status/preview and prepared-quantity inputs are absent from `ItemInfo`.

## [2026-11-15] revision | Possession writer evidence boundary

Updated the [Round 7 contract](../specs/tooltip-r7-getters.md) and [Lua API](systems/lua-api.md#possession-state-writer-r88o2-q5). **VERIFIED (R88o.2-q5):** the candidate-selection and write/event core is separate from object association. **INFERRED (R88o.2-q5:13009–13010, 13016; R88n.4a:12570–12571):** current-player ownership and exact two-part identity matching project the native object-resolution path. Each of the five effect selectors now checks an absent input and two distinct spell IDs.

## [2026-11-14] implementation | Retail possession state writer

[Round 7 contract](../specs/tooltip-r7-getters.md) and [Lua API](systems/lua-api.md#possession-state-writer-r88o2-q5) record R88o.2-q5. **VERIFIED (Retail 12.1.5.70688):** local setter/rescan/clear order, change-only `UPDATE_POSSESS_BAR` requests, candidate filters and first-match selection. **VERIFIED (simulator source):** host/admin object and candidate inputs start empty; only spell-presence checks use the existing spell catalog. **INFERRED:** the candidate collection belongs to current-player state. **UNKNOWN:** external triggers, object acquisition, cooldown and number-display inputs remain unmodeled. **VERIFIED (RED at base `528080463b7052da0fe9f56bfba6fe0e2f8c7a7f`; test-only commit `e573c0d71b777eb621ed8ca42b64a1c06910ebb1`):** the original-consumer selector failed because `A_Admin.SetPossessionObject` was absent. **VERIFIED (GREEN at `458beb9e5da674428a975e07f05b8d84a38ca650`):** all 24 `tooltip_r7_selected` tests pass. **VERIFIED (compile receipts at the same implementation/test source):** Retail, PTR, Forever, Mists and Wrath `--lib --test integration --no-run` builds each report zero warnings.

## [2026-11-15] revision 2 | Item-interaction parser boundary

[Round 7 tooltip getters](../specs/tooltip-r7-getters.md) and the [Lua API](systems/lua-api.md#pending-item-lifecycle-r88o2-q4) record the R88n.1 TooltipData boundary and R88o.2 q4 Retail lifecycle. **VERIFIED (R88n.1):** absent selections and failed kind-2/4 producers return zero values; unsupported resolved kinds return one empty-lines table. The original ItemInteraction UI reaches the getter through `GameTooltip:SetItemInteractionItem`. **VERIFIED (Retail original-consumer tests):** lifecycle cases cover flyout selection, replacement and rejection, same-object behavior, cursor/lock/event order, tooltip output, initialization, reset, and CloseUI; manager cases cover mapped-close-before-hide order and payload type. **VERIFIED (Retail R88s.s1):** no public present location that resolves to no item reaches the shared setter; it raises the Usage error before notification, lock or cursor handling. **VERIFIED (Retail 12.1.5.70688, R88s.s1):** the pending parser gives numeric-like equipment fields priority, otherwise reads numeric-like bag/slot fields, truncates finite signed-32 values toward zero, maps -2/-3 to equipment entries 101–105, maps -4 through -2147483647 to player-inventory entries, and maps bags 6–11 to container slots 101–105. Bag availability/count uses `BagInfo.num_slots`; the pending parser is separate from the item-upgrade reader.

**VERIFIED (RED, test source commit `482c8e67eab9134c8934645b662406a537ec4c81`, source SHA-256 `ebb1d119e1a0d0cc67d545315ba1cf4616d2be58298f449d78246fbf8b6999e8`):** nine exact parser tests failed against the pre-parser producer. The temporary pre-parser patch SHA-256 and build dirty digest are both `be35176e7b809dc803c9fecb5498a08639961179c2d01cebd3b4e48adf152e89`; run receipts bind the patch to the binary, dylib, and copied CVar.

**VERIFIED (GREEN, optional Retail exact tests at the same test source):** all nine parser tests and both CloseUI selection/inactive tests passed. Build receipt `pending-r2-green-final` reports zero compiler warnings and errors. See the [R88s contract](../specs/tooltip-r7-getters.md) and `receipts/revision-2/RUN-MANIFEST.jsonl` for the remaining input coverage.

**INFERRED (simulator commit `8f53394bd`):** equipment and negative player-inventory forms use `PlayerState.present` as a proxy for native inventory-object availability. R88s.s1 confirms a player requirement for equipment but does not establish this field's identity with the native object. **VERIFIED (optional Retail exact tests, source commit `f8616a3f5`, source SHA-256 `53435b79bc9e58b7dc713e27582a1761cfa2e9d38c10e95a4bcf0fd319ddda1f`):** separate equipment and negative-bag cases assert Usage and unchanged selection/lock/event/cursor state when the proxy is false; the inferred mapping is not presented as native parity.

**SIMULATOR GAP:** general inventory-count and inventory-mode state remain absent, so native equipment/direct-inventory count bounds and conditional availability for slots 64–69/101–105 are not modeled. No count or mode fields were added.

**SIMULATOR GAP:** general player inventory count, the inventory-mode availability state, and a proven mapping from `PlayerState.present` to the native inventory object are absent. Do not claim native equipment/direct-inventory count or conditional special-slot availability for 64–69/101–105. **UNKNOWN:** separate CloseUI selection cleanup and complete external lifecycle routes; PTR/Forever lifecycle parity is not proved. Kind-2/3/4 predicate tables remain unbacked and reject by default.

## [2026-11-15] revision 3 | Shared R88s ItemLocation reader

The [Round 7 contract](../specs/tooltip-r7-getters.md) and [item-upgrade contract](../specs/item-upgrade-eligibility.md) record this change. **VERIFIED (Retail 12.1.5.70688, R88s.s1):** numeric-like fields, equipment priority, truncation, bag mappings, count bounds, and mode-dependent special-slot availability. **VERIFIED (simulator source):** `item_location::read_r88s_item_slot` serves `C_ItemInteraction` and `C_ItemUpgrade`; reuse for item-upgrade APIs is simulator policy, not separate native proof. **SIMULATOR UNKNOWN INPUT POLICY:** `R88sInventoryInputs` has no producer; missing required count/mode/availability stays UNKNOWN and rejects. `CanUpgradeItem` returns false for well-formed unavailable locations, while malformed shapes keep the simulator argument error. **INFERRED:** `PlayerState.present` remains an availability proxy, not a proven native inventory-object identity. `C_Item.IsLocked` and `C_ChallengeMode.CanUseKeystoneInCurrentMap` keep the integral-number reader.

## [2026-11-14] implementation | Achievement eligibility and tracker colors

[Achievement eligibility](../specs/achievement-eligibility.md) records R88o.1's Retail argument/Boolean contract, missing record/group versus null tree, and supplied cache comparisons. Original tracker #6 uses the zero-visible branch; positive visible counts use a different per-criterion getter. PTR/Forever binding is inferred from their selected original Lua. New simulator input stays empty by default; no event substitutes or live cache writer claims.

## [2026-11-14] investigation | Screen-clamp state and evidence gaps

[Screen-clamp suppression](investigations/screen-clamp-suppression.md) records the pre-edit R88n.5r-q1/q2 gap table, unambiguous model corrections, and pending native propagation/unit/notification questions. No movement-to-suppression alias is inferred.

## [2026-11-14] investigation | Spellbook R88m.4 boundaries

[Spellbook follow-ups](investigations/spellbook-r88m4-followups.md) records eleven API dispositions, Retail census-absent alias retirement, verified arity/input boundaries, explicit pet/link/selection/cooldown seams, and original consumer PRESERVATION versus API RED proof. Follow-up review requires each decisive Find/AutoCast/LoC selector to include contrasting outcomes independently; narrow validation and no-data cases are labelled limited boundary evidence.

## [2026-11-14] correction | Inventory name-adapter evidence

[Inventory/purchase getters](investigations/inventory-purchase-getters.md) separates the INFERRED one-based host slot-name adapter from VERIFIED numeric/packing tests. Retail publications use ACTIVE profile checks; state comments and GUID-kind predicate documentation are corrected.

## [2026-11-14] implementation | Inventory candidates and purchase records

[Inventory/purchase getters](investigations/inventory-purchase-getters.md) records R88k.1/.2 packed-key publication and refund records, empty host seams, selected consumer tests and explicit remaining VM limits.


## [2026-11-14] test | GameTooltip method contracts (pre-review-fix)

**VERIFIED (Retail code SHA `4969fe0214412988f0131ae96a9f4a14c9229012`):** the original minimum-width arity/default/round-trip, pair-storage/`NumLines` separation, and conversion-error tests passed; the selected `GameTooltip_InsertFrame` preservation test passed. **PRESERVATION:** its scalar selector observes only the first getter result. These tests predate the review correction that gates producer probes as optional and removes unproved bad-self decoration assertions.

## [2026-11-14] evidence boundary | GameTooltip method security

**VERIFIED (R88n.7, Retail 12.1.5.70688):** the getter's conditional result secrecy and diagnostic/access effects, and the AddFontStrings parent-change/secret-aspect checks. **VERIFIED (simulator model):** the Retail method checks ChangeParent, the six inherited aspects and RemoveSecretAspects before storage. **UNKNOWN (simulator parity):** the getter's call-state secrecy/diagnostic effects and AddFontStrings' saved-call secret-state transition remain unmodeled because their required runtime state is not represented.

## [2026-11-14] implementation | GameTooltip minimum width and font strings

Updated the [GameTooltip method contract](../specs/game-tooltip-methods.md), [Lua API](systems/lua-api.md#game-tooltip-minimum-width-and-font-strings), and [consumer-selection investigation](investigations/consumer-selection-and-red-proof.md#gametooltip-minimum-width-consumer) with R88n.7. **VERIFIED (Retail 12.1.5.70688):** `GetMinimumWidth` returns the stored number and forced boolean; `AddFontStrings` appends a pair, resets count-aligned state, and returns zero values without adding a `NumLines` entry. **VERIFIED (simulator history, `b6a107994`):** non-Retail profiles keep their pre-lane behavior. **PRESERVATION:** the selected `GameTooltip_InsertFrame` selector reads only the first getter result. **INFERRED:** pair retention across ClearLines/Hide and copying through CopyTooltip. **UNKNOWN:** later pair use and the unmodeled call-secret effects.

## [2026-11-14] correction | GlobalColor test oracle

Updated the [catalog contract](../specs/c-ui-color-get-colors.md) and [system page](systems/global-color-catalog.md). The API test now uses literal snapshot expectations instead of the generated catalog as its oracle. **VERIFIED (pinned Retail 12.1.5.70783 CSV):** the eight sample tag/packed values are pinned source facts. **INFERRED:** count 361 follows the snapshot under the inferred feed/dedup rules; applying native 12.1.5.70688 behavior to 70783 remains inferred, and cursor exclusions remain unknown.

## [2026-11-14] system | Retail GlobalColor catalog

Added [GlobalColor catalog](systems/global-color-catalog.md) and the [Retail API contract](../specs/c-ui-color-get-colors.md). **VERIFIED (local CASC Retail 12.1.5.70783):** FileDataID 4328468 contains 367 decoded rows with no unreadable records. **VERIFIED (native Retail 12.1.5.70688, R88o.3):** `GetColors` uses flag 3, ignores arguments, copies `ColorMixin`, decodes ARGB with f32 reciprocal multiplication, keeps first tag collisions, applies no empty-tag/flag filters, and exports in tag-byte order. **VERIFIED (simulator generated catalog):** the static export has 361 tags. **VERIFIED (CSV exporter):** the CSV omits invalid-index and excluded-row state. **UNKNOWN (70783 cursor mapping):** native 70688 evidence identifies no corresponding 70783 row IDs. **INFERRED (70688 rules applied to 70783):** native output matches only if no additional cursor skips apply. **PRESERVATION:** hand-set Retail colors remain until every consumer's load order is proved. **UNKNOWN:** live cache contents and update schedule.

## [2026-11-14] implementation | Forever tooltip getter publication

Updated the [modified-appearance](../specs/tooltip-appearance-item.md), [merchant-cost](../specs/tooltip-merchant-cost-item.md), [outfit](../specs/tooltip-outfit.md), and [PvP talent](../specs/tooltip-pvp-talent.md) contracts, plus the [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation), with R88n.8. **VERIFIED (Forever 1.60.1.70707):** the four getters register; all five targeted optional tests pass, including the selected SpellBook consumer. That consumer result is **PRESERVATION**, since populated source rows are absent. **INFERRED:** `SimState.forever_outfits` supplies saved names. **UNKNOWN:** native writers, populated appearance/PvP data, and merchant availability/filter inputs.
## [2026-11-14] correction | Retail Azerite Essence tooltip selection

This earlier R88n-only note is superseded by the R88p.p4 update below. **VERIFIED (Retail 12.1.5.70688, R88n.2/R88n.4):** original-consumer selectors and builder timing remain. **VERIFIED (Retail 12.1.5.70688, R88p.p4):** source fallback/selector-result behavior, empty-source handling, and inline row order/type/state. The [Round 7 contract](../specs/tooltip-r7-getters.md), [Lua API](systems/lua-api.md#azerite-essence-tooltip-selection-r88n2), and [consumer-selection evidence](investigations/consumer-selection-and-red-proof.md#retail-azerite-essence-tooltip-consumers) now record the updated boundary.

## [2026-11-14] implementation | Retail selected tooltip getters

Updated the [Round 7 contract](../specs/tooltip-r7-getters.md) and [tooltip-data system](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation). **VERIFIED (Retail 12.1.5.70688, R88o.2 q1/q2/q3):** unresolved conversion output shape, SlotKeystone cursor-clear/selection/event order and map/modifier rejection, plus RemoveKeystone Boolean/category guards. **INFERRED (simulator representation):** bag cursor fields project native GUID/source fields, `PlayerState::present` proxies opaque-context availability, and selected item-ID/location caches preserve lookup/staging state. **SIMULATOR GAP:** native error code 1013 publication/text, mode/associated GUID, full item-data/resource notifications and later lock effects, and the original `OnKeystoneSlotted` consumer's `GetSlottedKeystoneInfo` dependency remain unmodeled. the verified q4 `SetPendingItem` lifecycle was not modeled at the time of this earlier entry; q5 external possession routes and other item-interaction routes remain UNKNOWN. Selected tests use host inputs.

## [2026-11-14] investigation | Retail tooltip serializer boundary

Updated [tooltip data serialization](../specs/tooltip-data-serialization.md), [Lua API](systems/lua-api.md#retail-tooltipdata-field-boundary-r88n4b), and [consumer selection](investigations/consumer-selection-and-red-proof.md#retail-tooltip-serializer-field-consumers). **VERIFIED (R88n.4b):** repair and battle-pet fields are top-level; `price` and `maxPrice` belong on type 11. **INFERRED:** Retail projects positive `ItemInfo.sell_price` to `price`; `maxPrice`, repair cost and pet values remain unmodeled. Quest-cache callbacks and the LFG whole-message callback have no matching simulator route to fix.

## [2026-11-14] correction | Merchant builder evidence boundary

[Merchant item links](investigations/merchant-item-link.md) now requires explicit host item payloads. Missing data remains an INFERRED unresolved/no-text seam. Synthetic serializer fixtures are not complete native link evidence; the original consumer explicitly compares distinct results. Shared formatter behavior is unchanged.

## [2026-11-14] implementation | Merchant item-link publication

[Merchant item links](investigations/merchant-item-link.md) records R88l.2 Retail validation, arity, shared link formatting and explicit host-selected offer seams. Native raw-row ordering/writers remain unknown; no non-Retail publication is added.

## [2026-11-14] fix | Retail screen clamping

Updated [layout-system](systems/layout-system.md#screen-clamping) and the [layout reference](../layout-system.md#screen-clamping) with R88n.5r. **VERIFIED (Retail 12.1.5.70688):** generic rect resolution uses scaled insets before rect storage/notification on queued and synchronous routes; GameTooltip inherits its enable bit from `SharedTooltipTemplate`; row setup creates no per-row clip. The original consumer selector failed at test commit `bcb35d79a` and passed at implementation commit `3a27c7d52`. **UNKNOWN:** suppression-state identity, setter-only cache invalidation, exact rounding, oversized-frame behavior, and order relative to snapping.

## [2026-11-14] investigation | Forever tooltip cached lines

Updated the [tooltip lifecycle investigation](investigations/tooltip-owner-lifecycle.md#r88n5-forever-clearlines-cache-boundary) and contract with R88n.5. **VERIFIED (Forever 1.60.1.70707 native):** ClearLines resets cached left/right text for active rows, not inactive cache entries. **VERIFIED (simulator):** the optional full-UI test was RED at `3ffa60125` because existing XML FontStrings were not recorded on Forever; it passes after `2a87492b8` adds that registration. The selected original `TooltipDataHandler.ProcessInfo` preservation test passes. PTR applicability for Retail layout facts remains INFERRED; clipping, order, nonzero extra-inset writers and clamping remain UNKNOWN.

## [2026-11-14] investigation | Retail quest tooltip consumers

Updated [consumer selection and RED proof](investigations/consumer-selection-and-red-proof.md#retail-quest-tooltip-consumers-and-host-input-seams) and the [Round 7 getter contract](../specs/tooltip-r7-getters.md). **VERIFIED (Retail 12.1.5.70688, R88n.1):** both getters return exactly zero Lua values on missing-source and failed-producer paths. **VERIFIED (R88n.3/R88n.3a):** the special-item getter resolves the indexed quest through request context and cache fields before selecting an inventory object. Cache/invalidation, inventory/object and party/objective writers remain UNKNOWN and use empty host inputs. Native return arity for a successful party query with no rows also remains UNKNOWN; the simulator emits no values for that host-supplied empty result.

## [2026-11-14] fix | Original character and store lifecycle ownership

[Lua-owned fallback retirement](investigations/lua-owned-fallback-retirement.md#j-original-character-labels-and-titles) records the separately proved Retail CharacterFrame bridge and StoreUI escape guard removals, real equipment/reopen/attribute consumers, and unchanged non-Retail/native-unknown boundaries.

## [2026-11-14] implementation | Retail spell count and query routes

Updated [Lua API](systems/lua-api.md#retail-1215-spell-count-visibility-and-ranged-id-routes) and the [spell count contract](../specs/spell-count-outputs.md) for R88k/R88m. **VERIFIED (Retail 12.1.5.70688):** cast count uses Spell-store membership and the first eight eligible reagent limits; display selects cast mode before charges using its distinct reagent selector; ranged-ID comparison, metadata-mask writer, equal-ID clear, and visibility success/failure arity are recorded. **INFERRED:** A_Admin LearnSpell/UnlearnSpell wiring and active-player context default. **UNKNOWN:** dispatcher meanings, SpellReagents field mapping, alternate inventory modes/inclusion, visibility tables, and context lifecycle. **VERIFIED (optional tests at code SHA `438ec83e8`):** selected original consumers and API-level tests pass; five profile compile receipts have zero warnings; Retail `lua-errors` returns `[]`.

## [2026-11-14] implementation | Retail map world positions

Updated the [map world-position contract](../specs/map-world-position.md) and the [implementation investigation](investigations/patch-8-0-1-api-audit.md#retail-map-world-position) with R88i.41. **VERIFIED (R88i.41, Retail 12.1.5.70688):** both functions' signed-ID parsing, plain-table positions, exact Usage strings, forward result arity, inclusive UI bounds, epsilon rejection, nearest-center selection, and outside extrapolation. **INFERRED:** 70783/70575 data parity, the swapped/reversed forward formula, positive `MapID` output, and CSV-order ties. **VERIFIED (repository):** the generator reads 22,780 rows and emits only the fields used by the forward vector. **VERIFIED (targeted generator tests):** all three changed assignment-parser cases pass. **VERIFIED (repository model):** `AreaInfo` lacks `ContinentID`; negative-`MapID` fallback remains unimplemented. Native inverse assignment ranking and parent promotion remain out of scope.

## [2026-11-14] investigation | AdventureGuideUtil original availability

[AdventureGuideUtil availability](investigations/adventureguide-original-availability.md)
records the Retail original MicroMenu consumer and narrow bootstrap boundary.
The default-state selector is PRESERVATION, not native availability or RED.

- L follow-up: retain AdventureGuide availability on Retail Glue; prove Game
  owner precedes ItemRefHandlers and disclose unsupported pre-owner hyperlink
  calls, per coordinator #962. See [[adventureguide-original-availability]].

## [2026-11-13] system | User waypoint supertracking

Updated [SuperTrack state](systems/super-track-state.md#user-waypoint-supertracking), [C_Map waypoint system](systems/c-map-user-waypoint.md#original-consumer-boundary), and both contracts with R88i.3/R88j.5/R88j.6. **VERIFIED (Retail 12.1.5.70688):** separate quest/content/map-pin flags, content ID-zero presence, direct setter/clear effects, corpse preservation, aggregate user-waypoint inclusion, and ClearAll selection/flag reset are recorded. **VERIFIED (optional Retail tests):** original WaypointLocationDataProvider click and pin consumers pass; focused flag transition tests pass. **INFERRED:** getter flags match selections from a consistent start. **UNKNOWN:** two getterless flags, exact return arities, named-event effects, and SetSuperTrackedMapPin/SetSuperTrackedVignette acceptance (R88j.8 pending).

## [2026-11-13] fix | Inline icon right-edge advance

Updated [Rendering pipeline](systems/rendering-pipeline.md#inline-icons-in-text) with R88f.L.2's absolute-right-edge snap and the tooltip boundary. A fractional scaled-edge `GetStringWidth` test exercises snapped cursor advance.

## [2026-11-13] system | C_Map user waypoint

Added [the user waypoint model](systems/c-map-user-waypoint.md) and its [API contract](../specs/c-map-user-waypoint.md). **VERIFIED (Retail 12.1.5.70688):** the original Retail provider uses the six C_Map methods and accepts the tested normalized-point/replacement contract. **VERIFIED (Retail prefork test):** HandleClick stores the point, then reaches the separate missing C_SuperTrack method at line 101. **INFERRED:** session-only state, same-map-only position lookup and nonzero-ID map eligibility. **UNKNOWN:** persistence, cross-map projection and callback/event identity. Profile docs declare the methods for Retail/PTR/Forever, not Mists; Wrath remains compile-only.

## [2026-11-13] fix | EllesmereUI AuraKit secret texture error

Updated [full third-party startup](investigations/full-addon-startup-2026-10-10.md#aurakit-secret-texture-error-r88c-2026-11-13) and the [secret aura contract](../specs/secret-auras.md) after the R88c call-shape trace. **VERIFIED (Retail code SHA `39ca0bc72d9539563288b79e622feeeb4a9282bb`):** the 20-addon run is clean and the five requested profile builds report zero warnings. **INFERRED:** revoked numeric input and tainted secret nil are accepted by `SetTexture`; nil clears the texture. Getter and render parity remain open.

## [2026-11-13] implementation | Garrison landing-page visibility

Updated [full third-party startup](investigations/full-addon-startup-2026-10-10.md#garrison-minimap-button-visibility-r88e1-2026-11-13) and the [Retail garrison contract](../specs/garrison-landing-page-type.md) with R88e.1. **VERIFIED (Retail 12.1.5 build 70688):** missing records return false, non-111 records return their flag, type 111 uses PlayerCondition 105386 and nonzero player state, and lookup uses the low byte without an enum check. **VERIFIED (20-addon Retail run at simulator SHA `2a03dbee7`):** one AuraKit secret-access error remains (70 occurrences); the Minimap error is absent. **INFERRED:** the player-state value is the covenant ID; the simulator's 105386 result is a false-default host input.

## [2026-11-13] correction | Inline texture and atlas icon evidence

[Rendering pipeline](systems/rendering-pipeline.md#inline-icons-in-text) separates VERIFIED Retail 12.1.5.70688 R88d/R88e.6/R88e.7 parser, measurement, line-height and row-layout findings from INFERRED Forever explicit sizes. Runtime scale inputs, caller-metric identity, vertical-mode defaults/mapping, snap operand/advance effect, tooltip snap use, and oversized single-icon wrapping remain UNKNOWN. Tests cover parser rules, FontString scale division, accepted width and GameTooltip left-region row heights.

## [2026-11-13] system | Mandatory host category camera zoom

[Lua API](systems/lua-api.md#host-category-camera-zoom-r83d) records R83d's
verified signed32 numeric publication, explicit zero, and original-consumer
clamp coverage. RF host inputs only; no collector or PTR category changes.

## [2026-11-13] system | PTR character-creation camera evidence

[Lua API](systems/lua-api.md#ptr-character-creation-evidence-boundary) separates
verified R78/R83 argument/state behavior from droppable inferred catalog and
return bridges. The unseeded collector and end-to-end submit remain distinct.

## [2026-11-13] investigation | EditMode Frame method ownership

Added [the method-surface investigation](investigations/frame-editmode-method-surface.md)
and corrected the earlier Mists claim that these methods belong on every Frame.
VERIFIED: the Mists pre-change and current `frame_positions` runs fail the same
four unrelated cases; the managed Paladin frame passes with mixin-scoped methods.

## [2026-11-13] investigation | EllesmereUI core API boundary

Updated [full third-party startup](investigations/full-addon-startup-2026-10-10.md#r88a-api-boundary-follow-up-2026-11-13) with R88a behavior, the lane's exact tests, and the post-fix 20-addon result. **VERIFIED (Retail run at code SHA `bc01ba60c`):** 20/20 add-ons loaded with zero load-time errors; two post-startup blockers remain, including `C_Garrison.IsLandingPageMinimapButtonVisible` and AuraKit. **INFERRED:** the neutral garrison input starts at zero. **UNKNOWN:** the visibility predicate and secret/restriction policies.

## [2026-11-12] correction | FontString anchor-width evidence

Updated [FontString anchor sizing](investigations/fontstring-anchor-sizing.md) with L1c labels. **VERIFIED (code):** the inferred stored-width rewrite and `SetPoint()` measurement refresh are removed so native-UNKNOWN wrapping is not modeled. **VERIFIED (test code):** default tests observe rectangle edges and SetWidth priority; **INFERRED (test code):** GetWidth and single-anchor assertions are optional; **UNKNOWN:** renderer wrapping width and text-cache invalidation remain unmodeled.

## [2026-11-12] investigation | EllesmereUI native contracts and runtime result

Updated [full third-party startup](investigations/full-addon-startup-2026-10-10.md#retail-ellesmereui-v98-load-reproduction-2026-11-12) with G1/G1c classifications and the post-fix load. **VERIFIED:** 20/20 installed addons loaded; `lua-errors` reported three unique post-startup errors across 72 occurrences. **INFERRED:** CVar-window behavior and pre-load catalog seeding. **UNKNOWN:** whether native tables include addon files.

## [2026-11-12] investigation | Retail EllesmereUI v9.8 load boundary

Updated [full third-party startup](investigations/full-addon-startup-2026-10-10.md#retail-ellesmereui-v98-load-reproduction-2026-11-12) with the original enabled-addon reproduction and issue #22 symptom limits; its former nil-global and asset rejection were baseline failures, not current results.

## [2026-11-12] system | Secure delegate global

Updated [Lua API](systems/lua-api.md#secure-delegate-global) and linked the [secure-helper contract](../specs/secure-helpers.md). Recorded S4s7b's emulated construction/invocation boundary, simulator inference labels, six-profile exact tests, and the separate optional Retail duration-object failure.

## [2026-11-12] implementation | Retail currency tooltips

Updated [Tooltip data](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) and the [R84/R84b contract](../specs/tooltip-currency.md). VERIFIED: Retail by-ID, quest, loot and currency-link consumers share the populated producer; source results and display values are explicit inputs. The verified type-0 rows are restored after the shared color remapper misclassifies them against placeholder colors. Retail passes 2264 library tests and 17 exact integrations; PTR and Forever pass zero-warning compile builds and eight exact integrations each. UNKNOWN resolver misses, conditional error row, balance formula and runtime number mode remain unmodeled.

## [2026-11-12] review | Contributor font evidence and path containment

The [font-source contract](../specs/font-sources.md) records canonical AddOns-root containment and explicit missing-font test failures. The [EditBox contract](../specs/editbox-text-font.md) separates the XML model from UNVERIFIED contributor native observations; those assertions remain optional pending independent profile evidence. Combined-tree compilation and runtime proof are pending slot availability.

## [2026-11-12] investigation | EditBox text font and insets

[EditBox text font, insets and justification](investigations/editbox-text-font.md) records the client checks, the three loader gaps and their fix, and the unmodeled font of `InputBoxInstructionsTemplate`'s instructions region.

## [2026-11-12] docs | Addon fonts and pinned fallback

[Rendering pipeline](systems/rendering-pipeline.md#font-sources) records addon font loading on first use and `WOW_SIM_FALLBACK_FONT`; tests live in `src/render/font.rs`.

## [2026-11-12] investigation | Inline XML tooltip operands

[Inline XML method arguments](investigations/xml-inline-method-arguments.md) records the zero-vararg parser misclassification, source-faithful parameter-prefix installation, and the separately approved RaidFrame AddLine fixture correction.

## [2026-11-12] investigation | Forever integration fixtures

Updated [Forever startup gaps](investigations/forever-startup-gaps.md#forever-70707-integration-fixture-differences) with the source-grounded fixture corrections, supplied item-overlay publication and independent eager-order audit for `forever-touched-15`. The original 15 exact failures were reproduced; targeted and final cross-profile proof is recorded in the private lane report.

## [2026-11-12] correction | Bag fixture stages and insecure TOC screens

Updated [frame-position investigation](investigations/frame-position-baseline-drift.md#bag-bar-test-application-stages--2026-11-12) with source-derived late-registration versus applied-preset anchors. Updated [addon loading](systems/addon-loading.md#screen-qualified-dependency-declarations) with VERIFIED R13 insecure-parser behavior and INFERRED third-party input-mode mapping; corrected the discovery expectation without changing the producer.

## [2026-11-12] correction | R80 ordinary item tooltip stats

The [item tooltip contract](../specs/tooltip-item-r80.md) records the VERIFIED admitted native stat helper without wiring it to the UNKNOWN ordinary item-mod producer. Shared item builders now omit unsupplied stats and accept final host amounts and optional top-level metadata. Retail 639 tooltip-related integration cases and all 2263 lib cases pass in bounded partitions, including unchanged standalone-Lua and serializer regressions. PTR/Forever exact proofs are recorded separately in the lane report.

## [2026-11-12] implementation | R81 spell tooltip composition

Updated [tooltip data](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) and the [contract](../specs/tooltip-spell-composition.md). VERIFIED R81 outer conditions use host-supplied helper outputs; fixed cooldowns, aura time and binding mapping are removed. VERIFIED: five original-consumer tests reject the base producer and pass with the change. Retail passes 2263 lib / 641 tooltip integration cases; PTR passes 81 integration / 10 lib touched cases; Forever passes 23 / 10 available touched cases. Final profile builds have zero warnings. UNKNOWN formulas and native build limits remain explicit.

## [2026-11-11] correction | Addon loading phases and LoadWith followers

Updated [[addon-loading]] and the [phase contract](../specs/addon-load-phases.md) with R64 phases and R64b/c follower behavior, plus R70 PTR phase/mask evidence. Retail and Forever resolve followers without enable-state filtering and submit them through the generic loader; target `ADDON_LOADED` precedes follower requests, and one follower failure does not stop later submissions or change target success. PTR parser-to-child-list linkage remains UNKNOWN, so the simulator applies the INFERRED resolver model and tests a pre-populated child list only. R70 models cached PTR `CharacterCreate` as an INFERRED phase-two Glue root, loads its required chain before its files, and makes no relative-order claim against PTRFeedbackGlue.

## [2026-11-12] validation | PR54 second review corrections

The [login contract](../specs/glue-login-flow.md#second-review-corrections-comment140) records forbidden-object resolver enforcement, removal of remaining unsupported assertions, and exact PTR diagnostic matching with negative tests. Changed-test gates pass Retail32/32, Forever41/41 and PTR22/22 with zero warnings.

## [2026-11-12] validation | PR54 review revisions after m36

The [login contract](../specs/glue-login-flow.md#review-validation-after-m36) records targeted Retail48/48, Forever60/60 and PTR38/38, plus Era/Anniversary/Wrath integration-target compile checks, all without warnings. Shared loader files match master. PTR retains exactly two named R64 diagnostics under coordinator approval; no other error allowance or loader workaround.

## [2026-11-12] review | Bound PR54 contracts and profile scope

The [login specification](../specs/glue-login-flow.md#pr54-review-corrections-comment132) records coordinator review corrections: restore shared-loader ownership and legacy behavior, distinguish login/credits diagnostics, clear inactive signed-int32 queues without events, and remove unsupported conformance assertions. Validation is pending on the revised source.

## [2026-11-12] validation | Observe empty-roster transition

The [login contract](../specs/glue-login-flow.md#m35-integration-validation-2026-11-12) records coordinator #124’s approved passive ScreenChanged snapshot. Retail submission tests pass 3/3; Forever full glue is 169 passed with only three confirmed master-baseline setup failures. Original OnShow still runs and later errors remain diagnostics. No vendor override or blanket error allowance.

## [2026-11-12] integration | Merge m35 login dependencies

Updated the [login contract](../specs/glue-login-flow.md#m35-integration-validation-2026-11-12) and [startup investigation](investigations/forever-login-startup.md) with m35 merge resolutions, green Retail/PTR gates, successful real Enter/button submission on Forever, and the explicitly bounded character-create baseline/transition work still pending. The coordinator now owns the final all-profile gate.

## [2026-11-12] implementation | Credits FileDataID validation

Updated the [login contract](../specs/glue-login-flow.md#r65-credits-text-input-and-publication) and [startup investigation](investigations/forever-login-startup.md#r65-credits-validation-2026-11-12) with R65 validation, direct host file lookup and exact Forever string/empty/nil publication. PTR and Forever cached glue regressions retain only recorded baseline/cleanup failures; the original credits consumer passes. No network-backed file resolver or native fresh catalog is invented.

## [2026-11-12] clarification | Retail LoadWith evidence

Updated the [login contract](../specs/glue-login-flow.md#r62-retail-chat-evidence-boundary) and [startup investigation](investigations/forever-login-startup.md) with comment115's Retail70688 reverse follower-list and post-own-file general-loader traversal. Forever/PTR and other startup requests for LOD targets remain unknown. Shared-loader code remains owned by the coordinator's separate lane; no implementation or test changes.

## [2026-11-11] implementation | Host credits and video capability bytes

Updated [Forever login startup](investigations/forever-login-startup.md#r63-host-credits-and-video-bytes-2026-11-11) with R63 host catalog/text policy, profile registration, verified field publication and separately labelled inferred capability projections. Retail glue is green; PTR retains only confirmed baseline failures; Forever awaits coordinator cleanup. Original credits/graphics consumers pass. R65 text validation remains unknown, and shared-loader corrections belong to a separate lane.

## [2026-11-11] implementation | Shared Glue game-mode display

Updated [Forever login startup](investigations/forever-login-startup.md#r60-display-and-capability-replacement-2026-11-11) and the [login contract](../specs/glue-login-flow.md) with R60 shared CVar/host-row selection, bounded override lifecycle, display callback, and read-only PTR/Forever texture capability. Corrected the retracted Retail chat pin diagnosis; native visibility remains pending R62. Profile regression counts and remaining native/bootstrap gaps are recorded without an acceptance claim.
## [2026-11-11] investigation | Lua rectangle-query validity
VERIFIED (R48/R59 native evidence): geometry queries follow anchor targets, and PTR 12.1.7.70668 and Retail 12.1.5.70688 share the dirty/clean target-use gate. VERIFIED (simulator commits): `faf99f277` adds cached validity, `edf70955b` skips clean-target layout resolution, and `45fae8c13` resolves dirty anchor dependencies before dependents; `IsRectValid` reads only cached validity. INFERRED: ancestor/dependency propagation maps to effective target dirtiness in the simulator. UNKNOWN: native behavior outside Retail/PTR, full mixed-anchor fallback, callbacks, cycles and exact return-list arity. VERIFIED: the Retail library/integration build at HEAD `0834e5438` includes code commit `45fae8c13` and has zero warnings; all 12 geometry tests and two cached-validity loader tests pass. UNVERIFIED: PTR tests, profile selectors and PTR full-suite proof remain pending.
## [2026-11-11] implementation | PTR/Retail Store API availability
Added the separate server-mirror model, API queries, event routing, and focused tests from R38. VERIFIED: Retail GameMenu uses OR and PTR uses AND; GameMenu tests pass 13/13 on both, Store API/StorePublic/CatalogShop structure tests pass on both, and Retail full-UI CatalogShop tests pass 4/4. INFERRED: defaults (false, true) show the Retail button and hide the PTR button. The [contract](../specs/store-api-availability.md) and [implementation notes](systems/store-api-availability.md) preserve UNKNOWN behavior.
## [2026-11-10] implementation | PTR/Retail merchant cursor
Updated [Lua API](systems/lua-api.md#cursor-modes-and-actionbar-transitions) to link cursor ownership to the [contract](../specs/cursor-model.md). VERIFIED (PTR): focused R37 selectors pass; UNKNOWN (R37): owned-item and same-item outcomes remain unmodeled. UNVERIFIED: the full profile matrix remains open.
## [2026-11-12] system | PvP talent tooltip catalog

Updated [Tooltip data](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) and its [contract](../specs/tooltip-pvp-talent.md) with the generated Retail catalog. **VERIFIED:** local installed CASC build 12.1.5.70783 yields 407 PvpTalent rows and three category rows with zero unreadable records; exact catalog/accessor tests pass. **UNKNOWN:** alignment with selected build 12.1.5.70575; selected-slot state awaits R73.
## [2026-11-11] correction | Forever PTR feedback Glue selection

Updated [Forever login startup](investigations/forever-login-startup.md#r26-toc-admission-correction-2026-11-11). **VERIFIED (native R26):** `OnlyBetaAndPTR` uses build classification. **VERIFIED (shipped cache TOC; exact build unknown):** `Blizzard_PTRFeedbackGlue.toc` carries that directive. **INFERRED:** normal Forever startup excludes this addon. **VERIFIED (simulator test at `83d7e3998`, 1/1):** the startup fixture checks its absence from Login startup; customization add-on loading is not asserted there. API absence in all environments remains UNVERIFIED.
## [2026-11-11] system | Character select screen data

Added [profile-scoped class/race select-screen data](systems/chr-select-screen-data.md), the feature contract, pinned WoWDBDefs schemas, and a local-DB2 generator. **VERIFIED:** Retail and Forever each pass three exact targeted tests; the PTR no-data branch passes; Retail/Forever test builds and PTR/Mists/Era/Anniversary/Wrath all-target checks complete with zero compiler warnings (`wow_ui_sim` fresh=false). Exported builds are Retail 12.1.5.70783 and Forever 1.60.1.70888. **UNKNOWN:** Retail pin 70575 rows, Forever pin 70707 rows, and PTR rows. `lt-a667` owns the native API and roster consumer. See the [handoff report](../../handoff/r52-select-screen-data/REPORT.md) for receipt hashes.
## [2026-11-11] implementation | Character-create trial boost level

Added the R61-backed [`C_CharacterCreation.GetTrialBoostStartingLevel`](systems/character-create-trial-boost-level.md) model and its [contract](../specs/character-create-trial-boost-level.md). **VERIFIED:** Retail 12.1.5.70783's 13-row export yields level 100 for selector 2, and seven Retail tests pass through the original tooltip consumer. Forever ships no rows because its local table payload is encrypted; registration and empty-row tests pass. The direct original Camelot tooltip consumer test passes with the empty-table level-0 result. Three broad Forever startup filters still fail before that consumer at `SetInCharacterCreate`. **VERIFIED:** the PTR zero-fallback test passes on Game and Glue; native PTR availability remains UNKNOWN. The [lane report](../../handoff/r61-trial-boost-level/REPORT.md) records data provenance, RED/GREEN receipts, exact failures, and lane acceptance limits.

## [2026-11-10] fix | Mists frame-position residuals

Updated the [frame-position investigation](investigations/frame-position-baseline-drift.md#mists-frame-residuals--2026-11-10) and [profile contract](../specs/frame-position-profile-baselines.md) with pinned-source Mists bag, aura, action-bar, status-bar and WatchFrame-managed right-container geometry. The simulator no longer synthesizes ObjectiveTrackerFrame on Mists, where the selected Blizzard UI has no producer; the test asserts absence. VERIFIED at `3c36dab15`: Mists `frame_positions` passes 25/28; `micro_menu`, `micro_menu_container` and `casting_bar` remain open.
## [2026-11-10] system | ScriptObject full lockdown

Created [ScriptObject full lockdown](systems/script-object-full-lockdown.md) and its contract. R18's full-lock predicate, scoped XML default, creation-time inheritance, `IsForbidden` union and five measured API consumers are separate from ordinary forbidden, aura restrictions and combat protection. Retail and Forever integration filters pass 7/7 each; six-profile all-target checks plus Wrath, Retail/Forever library suites, Retail filters and manifest bin tests pass with zero compiler warnings. The [lane report](../../handoff/full-lockdown-model/REPORT.md) records proofs and UNKNOWN edges.
## [2026-11-10] implementation | Mists R21 Classic API contracts

[Mists R21 Classic API behavior](investigations/mists-r21-classic-apis.md) now includes the watched-faction request: the same 1-based backing positions map to a supplied signed reputation slot, while index 0 and indices at least `N+2` request -1. **VERIFIED:** the new direct watched-slot regression passes, and the nine existing reputation, TokenUI and bag tests plus engraving tests pass. All six profile builds have zero warnings and all six library suites pass; Mists `spell` and `frame_position` failure-name sets match base `origin/master` `93125f591`. `N+1`, native player/connection gating, current-slot deduplication and Era/Anniversary native behavior remain UNKNOWN or unmodeled.
## [2026-11-10] implementation | Round 7 tooltip getters

Added the [Round 7 contract](../specs/tooltip-r7-getters.md) and linked it from [Lua API tooltip data](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation). The new getters follow Retail/Forever and PTR registration evidence, use no-value misses when backing state is absent, and reuse the item builder for owned runeforge instances. Socket input secrecy is enforced for tainted callers; native result-tag conditions remain UNKNOWN.

## [2026-11-09] correction | PTR 12.1.7 FrameXML removed-symbol runtime rows

Corrected the [Patch 12.1 FrameXML symbol inventory](investigations/patch-12-1-framexml-symbol-inventory.md): the full-load PTR 12.1.7 probe found 93 of 99 historical removed-symbol paths not callable, four `RaidNotice_*` aliases still published by `Blizzard_DeprecatedRaidWarning`, and `getglobal`/`setglobal` as Lua built-ins. These are simulator-runtime observations, not proof of native absence; the acceptance test now checks only the four current source publishers.
## [2026-11-09] implementation | Forever frame-position residuals

[Frame-position baseline drift](investigations/frame-position-baseline-drift.md#forever-residual-derivation--2026-11-09) now uses source-derived Camelot fixture geometry for BagsBar `(1088,1153,315×45)`, StatusTrackingBarManager `(204,1183,1192×17)`, and RightManagedFrameContainer `(1335,260,260×844)`. New input checks preserve bag-registration, manager-anchor and managed-child preconditions. The acceptance RED at 5c06b7ca7 confirmed only these three old Retail expectations fail; final gates are pending.
## [2026-11-10] verification | Classic frame-position residuals

[Frame-position baseline drift](investigations/frame-position-baseline-drift.md#verified-residual-results--2026-11-10) records source-derived Era/Anniversary expectations, Mists/Era/Anniversary ObjectiveTracker absence, and the final six-profile failure-name matrix. Era/Anniversary library tests pass; all six profile all-target checks and Wrath compile have zero warnings and compile `wow_ui_sim` with `fresh:false`. The checked-in patch-manifest test passes.

## [2026-11-08] investigation | GUI CASC cache preparation

## [2026-11-09] fix | Mists unit-frame Edit Mode replay ordering

Updated the [frame-position investigation](investigations/frame-position-baseline-drift.md#mists-unit-frame-startup-replay--2026-11-09) and its [profile contract](../specs/frame-position-profile-baselines.md): the startup action-bar replay now initializes the native StanceBar state before the Classic dynamic-background-art refresh that reads it. The Mists `frame_positions` run passes all six unit-frame cases and ChatFrame1 at its source-derived managed position; 11 residual names remain from 17 RED. Native C layout-event timing remains UNKNOWN; see the lane report for proof and remaining gates.

Updated [frame-position baseline drift](investigations/frame-position-baseline-drift.md) and its [contract](../specs/frame-position-profile-baselines.md) with source-derived Era/Anniversary micro-menu, aura, action-bar, status-bar and empty managed-container rectangles. The selected Mists/Era/Anniversary sources omit ObjectiveTrackerFrame, so the simulator no longer creates its generic placeholder in those profiles and the harness asserts absence. Bags and chat remain unresolved until native startup inputs are established.
## [2026-11-09] update | Classic consumer fixture applicability

Updated the [classic fixture design](design/classic-consumer-applicability.md) with per-profile Blizzard file counts, narrowly gated Mainline TimerunningUtil/POIButton discovery assertions, the selected UIPanels_Game dependency check and the unresolved `GetNumFactions` native-evidence gap. Fresh 75038d409 name sets are available; final profile comparisons remain open.

## [2026-11-09] investigation | Reconcile profile frame-position baselines

Updated [frame-position baseline drift](investigations/frame-position-baseline-drift.md) and its [contract](../specs/frame-position-profile-baselines.md) with profile-native minimap, Classic party/cast/raid/chat, PTR/Forever dock and micro-menu expectations, source-absent frame tests, and PTR/Forever ObjectiveTracker top padding. Final targeted runs preserve Retail 28/28 and reduce every non-Retail failure-name set below master; unresolved simulator/input cases and native questions remain explicit in the lane report. No production layout code changed.

## [2026-11-08] investigation | GUI CASC cache preparation

Recorded that the selected Era encoding key was absent from the inspected supported-format local indices. The [investigation](investigations/gui-casc-cache-preparation.md) separates that install observation from resolver behavior and records deterministic fixture coverage plus the `optional-tests` live smoke.

## [2026-11-08] design | Classic consumer fixture applicability

Recorded the [classic fixture design](design/classic-consumer-applicability.md), historical first-error ranking, pinned TOC evidence and pre-implementation acceptance cases. No GREEN or fresh-baseline claim is made.


## [2026-11-08] investigation | Mists spellbook button size

Recorded the [XML parent identity failure](investigations/mists-spellbook-size.md) and its parser and consumer coverage.

## [2026-11-08] correction | Native R13 addon dependency semantics

[Addon loading](systems/addon-loading.md#screen-qualified-dependency-declarations) now records the native result: unannotated required cross-screen dependencies fail with `DEP_WRONG_ACTIVE_INTERFACE`; `[AllowLoad ...]` filters a whole header line before dependency splitting; Both targets remain required; optional failures are ignored; and loadability queries skip screen checks. The 2026-11-06 TOC-only inference is superseded. Evidence boundaries distinguish Retail 70688 from partial Forever and unknown PTR annotation grammar.

## [2026-11-08] process | Evidence trees removed from the repository

`data/patch-api/evidence` and `data/project/test-perf/evidence` are removed and ignored. They were agent proof receipts, not product data. Proof receipts now live untracked under `~/.local/state/wow-ui-sim`. A patch-audit manifest that must cite a removed receipt uses a `git:<commit>:<path>` reference, which `wow-cli audit-api` resolves from Git history. The factory tests keep their minimal fixtures under `tests/data/patch-factory/`. The receipt re-checking Python validators were retired with the trees.

## [2026-11-07] investigation | WowForever insecure SetForbidden no-op

[SetForbidden restriction](../specs/set-forbidden-restriction.md) extends the tainted-call no-op gate to `client-wowforever`: the pinned WowForever `1.60.1.70707` `SimpleFrameScriptObjectAPIDocumentation.lua` is byte-identical to the Retail and PTR copies (`:287-295`, `HasRestrictions = true`), and its `Blizzard_RestrictedAddOnEnvironment/RestrictedExecution.lua:397-400` reaches `MakeForbidden` only under `issecure()`. No native WowForever probe covers the method (`handoff/native-evidence-70707`), so the case stays INFERRED. The existing `protected_frame_enforcement` case failed on Forever before the change and passes after it.
## [2026-11-07] investigation | Mists engraving mode native default

The November 7 [engraving-input investigation](investigations/mists-engraving-inputs.md#supplied-input-boundary) treated all three bag-flow defaults as inferred. **VERIFIED** Mists R21 evidence now establishes mode=false and the synchronous setter event; **INFERRED** defaults for availability=false and current rune=nil remain open. See [Mists R21 Classic API behavior](investigations/mists-r21-classic-apis.md). The unchanged bank and mail storage-flow tests still reach original `ContainerFrame_Shared.lua:315` without a Lua error.

## [2026-11-07] investigation | Forever C_Scenario.ShouldShowCriteria

[Challenge run](systems/challenge-mode-run.md#original-criteria-initialization) records native evidence from decompilation `623b7b8c`: Forever 1.60.1 and Retail 12.1.5 register the same nine `C_Scenario` members in the same order, `ShouldShowCriteria` pushes one boolean from a process-wide cached flag whose static default is true and which no scenario state resets, and the generated documentation omits the whole namespace. The producer now registers on Forever, and the other eight members are inventoried in [the spec](../specs/challenge-mode-run.md#scenario-criteria-visibility).

## [2026-11-06] system | Collections collected-only journal tabs

Created [Collections collected-only journal tabs](systems/collections-collected-only.md) for the `onlyShowCollectedItemsInJournal` contract the [spec](../specs/collections-collected-only.md) already linked: CVar default and scope, the three PTR/WowForever predicates over supplied journal state, and both original consumers (`CollectionsJournal_ValidateTab`, `CollectionsUtil.IsJournalDisabled`). PTR slot-1 proof: the `IsJournalDisabled` consumer test passes in 36.05s and the ValidateTab test in 6.16s, with zero compiler warnings.

## [2026-11-06] investigation | Screen-qualified TOC dependency lines

The 2026-11-06 entry recorded a shipped-TOC inference, not native dependency behavior. The 2026-11-08 [R13 correction](systems/addon-loading.md#screen-qualified-dependency-declarations) below records the superseding client evidence and contract.

## [2026-11-05] maintenance | Agent skills location and single instruction file

Moved the flamegraph skill to [`.agents/skills/flamegraph/SKILL.md`](../../.agents/skills/flamegraph/SKILL.md), the cross-tool Agent Skills location that pi discovers, and removed the legacy `CLAUDE` instruction symlink so `AGENTS.md` is the only tracked instruction file. Live user-facing references in `AGENTS.md`, `docs/` and `tests/` now name `AGENTS.md` and `.agents/skills/`; historical evidence and baseline capture records keep their original paths.

## [2026-11-04] measured proof | NECESSARY Retail native timeout inventory

[Runtime optimization](investigations/test-runtime-optimization.md#native-timeout-inventory-and-complete-budget-proof--2026-11-04) records the passing 1146.645s source-identified budget proof, zero failed cases against master, the ordinary-shard critical path and regenerated 672-name scheduling data. The 600s target is not met; no fixture optimization is adopted.
## [2026-11-04] correction | Forever library and WM98

Reconciled the [Forever publication contract](../specs/forever-lib-publication.md)
and [WM98 spell costs](../specs/spell-tooltip-cost.md). The historical audit now
links the superseding native evidence limits; generated group-9 attributes retain
70391 provenance without unrelated record changes. Library proof remains distinct
from native parity and final all-profile acceptance.
## [2026-11-04] investigation | Forever tooltip baseline

Updated [Forever compatibility](investigations/forever-addon-startup-compatibility.md#tooltip-baseline-fixtures-and-producers)
and [talent state](systems/forever-talents.md#loaded-combat-configurations) with
source-selected fixtures, supplied-query publication and WM99–102 proof. The
original tab-switch tooltip passes; unknown native acquisition policies remain explicit.
source-selected fixtures, supplied-query publication, WM99–101 proof and the
remaining trait-currency gap.
## [2026-11-04] investigation | Tooltip widget sizing boundaries

Updated [tooltip layout timing](investigations/tooltip-layout-timing.md) with rejected empty/ownerless Show, first-title pooled text synchronization and the explicit UTF-8 append-cap seam. Original ProcessInfo tests distinguish these failures from backpack preservation coverage; final integration proof remains separate.

## [2026-11-04] investigation | PTR Edit Mode preset fixtures

Recorded the [seven-failure reconciliation](investigations/editmode-layout.md#ptr-preset-and-startup-fixture-reconciliation--2026-11-04): five preset-count fixtures, one cast-bar Show lifecycle fixture and one missing declared quest query. Linked current contracts, native limits and bounded PTR/Retail proof.

## [2026-11-04] investigation | Parallel GPU test lifetimes

Recorded six reproduced SIGSEGVs and three timeouts in ten concurrent GPU runs; linked the [shared lifetime boundary](investigations/parallel-gpu-test-lifetimes.md). The same regression passed 50 GREEN runs; integration caller modules passed five runs and library GPU subsets passed ten runs.
## [2026-11-04] bounded proof | WM93 counted combat range

The [PTR tooltip investigation](investigations/ptr-tooltip-residue.md) records the
now-GREEN original OnEnter selector, separate counted registrations, explicit
supplied-result monitor and source-bound slot test execution. Native scheduling,
target selection and security remain named UNKNOWN seams.

## [2026-11-04] investigation | PTR tooltip residue

Recorded [WM92 producers and remaining consumer boundary](investigations/ptr-tooltip-residue.md).
Kept the 70668/70493 mismatch, unknown-policy seams, discriminating direct proof,
consumer preservation limits and visibly failing WM93 selector explicit.

## [2026-11-04] implementation | D56 tooltip serialization

Updated [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation)
and the [serialization contract](../specs/tooltip-data-serialization.md): copied
markup now reaches original consumers unchanged; presentation owns internal color
runs. Packed RGB, supplied-side colors, populated nonzero IDs and generic nested
identity publication have direct tests. Getter-specific nested eligibility and
native miss publication remain unknown; scenario float-to-byte packing is emulated.

## [2026-11-04] correction | Publication gap expectations

Reconciled four current sweep fixtures with existing producers; linked current [10.0.2](../specs/patch-10-0-2-publication-sweep.md#current-reconciliation--2026-11-04), [10.1.0](../specs/patch-10-1-0-publication-sweep.md#current-reconciliation--2026-11-04), [8.1.0](../specs/patch-8-1-0-publication-sweep.md#current-reconciliation--2026-11-04) and [8.1.5](../specs/patch-8-1-5-publication-sweep.md#current-reconciliation--2026-11-04) contracts from the audit pages. Preserved historical evidence.

## [2026-11-04] implementation | Forever ordinary talent query

[Forever talents](systems/forever-talents.md) documents WM90 grid lookup,
supplied character state, original TalentFrame consumer proof and native limits.

## [2026-11-04] bounded proof | Tooltip data and merchant cursor

[Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) links
supplied loot/buyback getters, populated-only instance counters and separate
merchant cursor presentation. Retail tooltip/library tests pass. PTR failures
match the source-matched master baseline. D56 text/color/nested publication,
custom cursor assets and native listener timing remain open.

## [2026-10-31] implementation | Taint and secret error text

Added the [taint error text](../specs/taint-error-text.md) spec (native S9 templates, best-guess site mapping) and updated [taint system](systems/taint-system.md) for the fixed forbidden-object text.

## [2026-10-31] implementation | Dungeon score rarity selection

[Dungeon score rarity](systems/dungeon-score-rarity.md) records the 70688 scan, decoded condition gates, best-guess snapshot and Retail original-consumer RED/GREEN.

## [2026-10-31] bounded proof | Group member counts

Updated [Lua API](systems/lua-api.md#group-member-counts) with build 70688 evidence, selected-consumer proof, and remaining state-model gaps.

## [2026-10-31] implementation | TOC game-type masks

Updated the [token reference](reference/toc-game-type-tokens.md#native-game-type-masks) with supplied native behavior and known gaps.

## [2026-10-30] implementation | Supplied voice audio devices

[Voice settings access](systems/voice-settings-access.md) now links the [device catalog contract](../specs/voice-audio-devices.md). Retail, PTR and Forever publish `GetAvailableInputDevices`/`GetAvailableOutputDevices` from host-overridable state, initially one selected "System Default" device as a researched best guess. On upstream `35b3578d` the original Retail InitVoiceSettings failed at Audio.lua:179; with the catalogs it completes, and its device dropdowns read supplied, empty and nil catalogs. Mists/Era/Anniversary declarations were not checked and stay unpublished.

## [2026-10-27] investigation | UI capture fidelity

Created [UI capture fidelity](investigations/ui-capture-fidelity.md) for the render fixes ported from the capture comparison, and documented `--quality`, `--ui-scale` and `WOW_SIM_HIRES_ATLASES` in [CLI commands](reference/cli-commands.md#screenshot).

## [2026-10-27] implementation | Minimap quest-blob observations

[Containment input and Retail consumer](investigations/minimap.md#supplied-quest-blob-containment) link the scenario contract. Retail, PTR and Forever RED/GREEN and paired Retail/PTR stock are proven; seven all-target checks have zero compiler warnings. The paired publication sweep retains the same pre-existing LFG failure.

## [2026-10-27] bounded proof | Wrath talent rendering

[Original show-path proof](investigations/wrath-spell-panels-f10.md) links the [supplied tab and row contract](../specs/wrath-talent-tabs.md). RED reaches the original nil query; GREEN renders supplied tab and talent states, including a rank-dependent prerequisite. Stock comparison and remaining profile checks are pending.

## [2026-10-27] implementation | Target spell and flyout inputs

Reconciled the [historical target-spell boundary](investigations/forever-startup-gaps.md#historical-startup-packet-and-unknown-consumers) with the [scenario contract](../specs/spell-target-flyout.md). PTR original consumer RED/GREEN and Forever target/secret cases pass. All seven profile checks have zero compiler warnings; PTR stock removes two missing-API error keys, and Retail/Forever stock is unchanged. Native no-target behavior remains unknown.

## [2026-10-27] implementation | Retail UiMap catalog

[Lookup scope and provenance](systems/lua-api.md#retail-uimap-catalog) link the catalog contract. Retail stock and cross-profile proof are tracked separately from this implementation record.

## [2026-10-27] bounded proof | Monk specialization ordering

[Class specialization order](systems/specialization-mastery-spells.md#class-specialization-order): two CLI-driven original content-frame cases exposed swapped Monk identities and pass with ordered lookup. Profile verification remains pending.

## [2026-10-26] implementation | Spectating UI scenario

[Scenario and consumer evidence](systems/spectating-ui.md): state-backed query with a user-authorized false default. Retail consumer RED/GREEN and unchanged Retail/PTR stock are proven; seven all-target checks have zero compiler warnings.

## [2026-10-27] bounded proof | Wrath glyph and talent inputs

[Wrath F10 boundaries](investigations/wrath-spell-panels-f10.md) record the supplied glyph and point selectors, the corrected native comparison, and the separate `GetTalentTabInfo` failure. Wrath and Retail stock are unchanged at 0/0. Seven all-target checks have zero compiler warnings; PTR uses source-equivalent pre-follow-up code.

## [2026-10-26] implementation | Wrath setup inputs

[Wrath retained fixtures](investigations/wrath-retained-fixtures.md#shared-setup-boundaries) records the original container and target consumers and links their supplied bag, leadership and tap contracts. Full F15/F18 acceptance remains separate; exact 3.4.x native semantics are unknown.

## [2026-10-26] bounded proof | Shared ammo requirement observation

[Original slots and exact error probes](investigations/forever-startup-gaps.md#shared-ptrforever-ammo-observation): both PTR/Forever XML-bound RED/GREEN pairs and two existing Forever preservation cases pass. The asserted-failure xpcall follows `mists_scenario_minlevel`, with false status, exact message and original frame assertions. Stock PTR122/138→122/138 and Forever26/26→44/44 has complete per-key attribution, not clean startup. All seven full-feature all-target checks have zero Cargo JSON/plain compiler warnings;23 CVar guards and10 pinned-input hashes are unchanged. No native ammo default or derivation is inferred.

## [2026-10-26] implementation | Shared transmog supplied input

[Model and bounded proof](systems/transmog-availability.md) link the [contract](../specs/transmog-availability.md): the Mists Option<bool> is shared with Retail/PTR and replaces all three modern scalar reads. All eight exact Retail/PTR producer-only RED/shared-producer GREEN pairs pass with byte-identical tests; seventeen legacy cases and both original Mists selectors pass. Paired raw stock stays Retail0/0 and PTR122/138; all74 launch CVar guards are unchanged. All seven full-feature all-target checks pass with zero Cargo JSON/plain compiler warnings; later proof documentation does not change executable inputs. A pre-existing transmog bootstrap nil call is disclosed, not repaired by this lane.

## [2026-10-26] bounded proof | Supplied pet specialization catalog

[Final supplied-catalog proof](investigations/consumer-selection-and-red-proof.md#supplied-pet-specialization-catalog): five original-consumer RED/GREEN pairs, four supplementary GREEN cases, PTR122/138 with only two attributed unknown-state replacements and byte-identical Retail0/0. Seven all-target checks have zero compiler warnings; formatting/readability,36 CVar guards and27 pinned input hashes pass. Other-profile absence is compiled-not-executed; I1 owns its runtime coverage. No native default/catalog or menu-generation claim is added.

## [2026-10-26] runtime proof | Supplied pet specialization catalog

[Bounded original callbacks](investigations/consumer-selection-and-red-proof.md#supplied-pet-specialization-catalog): five RED/GREEN pairs and four supplementary GREENs pass; PTR stock122/138 replaces only the nil-member primary/reporter with named-unknown keys, Retail stays0/0. Hidden Refresh skips exactly original GenerateMenu247, not getter/options/SetupMenu execution. Seven all-target gates remain pending; other-profile absence runtime is deferred to I1.

## [2026-10-26] staged | Supplied pet specialization catalog

[Consumer investigation](investigations/consumer-selection-and-red-proof.md#supplied-pet-specialization-catalog) links the supplied-list contract and records the strict unknown default. The input scaffold passes its targeted test. Getter delivery follows observed original PTR OnLoad1205/Refresh1217 RED; supplied GREEN, Retail and final gates remain pending.

## [2026-10-26] implementation | Supplied voice settings access

[Model and original callback](systems/voice-settings-access.md) record the six-profile declaration-backed query, unknown-state error and host-supplied observation. All 18 exact original-consumer GREEN/producer-free RED pairs pass with byte-identical tests; Wrath preserves absence. Seven all-target checks have zero warnings, all seven paired raw stock maps equal the supplied master baselines, and 98 final launch CVar guards are unchanged. No native readiness default, device catalog, complete initialization, timer cancellation or unsupplied forecast readiness is inferred.

## [2026-10-26] implementation | Era/Anniversary supplied engraving availability

[Bounded availability contract](investigations/era-engraving-availability.md) retires only the temporary false query, reusing Mists' environment-local Option<bool> and named missing-input error. Both profiles' exact original XML selectors reject constant false and pass supplied true/false, unset recovery and isolation. False-input settings remains preservation. Each stock map changes0/0→2/2: original OnLoad unset error plus ScriptErrors echo, individually traced to the removed shim. Seven all-target checks have zero JSON/plain warnings. Other25 members, bags and full LoD UI remain excluded.

## [2026-10-26] implementation | Mists transmog supplied input

[Contract and selected display branch](systems/mists-transmog-enabled.md): byte-identical selectors fail producer-free RED at original line4 and pass GREEN for both real-control branches, isolation, transitions and unset recovery. The supplied-state query publishes only on Mists; no default is inferred. Bound stock is unchanged6/12; all seven all-target checks have zero warnings. Full settings, modern native-default policy and the Forever query remain outside this bounded proof.

## [2026-10-26] investigation | Mists engraving supplied inputs

[Selected original consumers](investigations/mists-engraving-inputs.md) now have three exact corrected-input GREEN cases and producer-free RED with byte-identical tests. At this historical bag-lane checkpoint, seven Mists-only members projected supplied state; later [shared availability and settings proof](investigations/mists-engraving-inputs.md#shared-availability-and-input-supply) supersedes the publication inventory and display-settings blocker below. Original bag slot IDs and the established GetTexture fileID contract corrected fixture assumptions without changing vendor/texture behavior. Stock stays 6/12; old storage remains a named-boundary failure. Settings was blocked at the earlier missing IsTransmogEnabled call; the linked successor resolves it. All seven full-feature all-target checks pass with zero JSON/plain warnings; no other-profile runtime parity is claimed.

## [2026-10-26] proof | Supplied equipment-set locked items

[Original equipment consumers](systems/equipment-set-locks.md#original-consumer-proof) and the [contract](../specs/equipment-set-locks.md#bounded-proof--2026-10-26) close the supplied-state slice on R/P/F/M: 24 exact GREENs, 12 intended producer-only REDs, four zero-warning all-target checks and unchanged raw stock maps. Inputs are item-ID observations, not native lock criteria; W/E/A and item upgrades remain excluded.

## [2026-10-26] implementation | Equipment-set supplied lock query

[Saved-set projection](systems/equipment-set-locks.md) replaces the constant-false path on R/P/F/M, with explicit native-unknown errors and strict boolean admin inputs. Original Retail equipment/membership/error REDs and the nil-observation RED were observed before the producer change. Final four-profile acceptance is pending; W/E/A and item upgrades remain excluded.

## [2026-10-26] staged | Supplied equipment-set lock inputs

[Item-ID observations](systems/equipment-set-locks.md) back simulator admin supply/clear methods on R/P/F/M. The missing-admin Retail RED was observed; original-consumer query RED/GREEN and four-profile gates remain pending. No native lock/default policy is claimed.

## [2026-10-26] proof | Supplied StorePublic eligibility

[Final proof and limits](systems/store-public-eligibility.md#final-proof-2026-10-26): GREEN `23eb582af` and RED `ec6ab6a76` integrate master `17baa3e9a` with identical tests. Six original-helper/direct-input pairs, Wrath absence, preserved defaults, seven unchanged raw stock pairs and seven zero-warning all-target checks pass. All 68 protected runtime invocations preserve host CVar bytes/stat. Missing input is distinct from false; native policy and working storefront remain unclaimed.

## [2026-10-26] proof | Complete PTR Mainline preset construction

[Original preset proof](investigations/ptr-edit-mode-declarations.md#complete-original-mainline-preset-construction) records declared EndCap/SwingTimer indices and metadata, first-read RED/unchanged whole-file GREEN, concrete settings/anchors and shared maps. Stock134/154→130/148 has no added keys; original ClearBlockedAuras remains missing, and the stateful original SetUnit replay explains why fewer event-route errors do not prove an API repair. Newer aura stock124/140 is a different production base. Seven separate all-target receipts have zero JSON/plain compiler warnings; formatting/readability and all nine current-byte CVar guards pass.

## [2026-10-26] bounded proof | Challenge run clock

[Final scoped evidence](systems/challenge-mode-run.md) records original timer/icon RED/GREEN, six-profile criteria query state, all seven clock/check profiles, protected stock equality and both InTimeBL modes. The two invented-default probes now use strict absence or supplied map metadata without dropping unrelated assertions. Original criteria initialization is BLOCKED at undeclared ShouldShowCriteria; no exception is swallowed. Inactive key shape remains unknown, and forecast voice/ambient errors remain visible.

## [2026-10-26] implementation | Legacy tutorial request recorder

[Consumer investigation](investigations/invented-query-defaults.md#legacy-tutorial-request-boundary) records the four legacy profiles, the already-selected TutorialFrame listener, and the absent native global. Original Mists storage-flow RED remains unchanged; bounded state recorder adds no event/flag/UI policy. GREEN advances past976 through all Lua assertions, but the test still fails its collected-error gate (C_Engraving:315 next). Four-profile state/publication tests pass, stock maps are byte-identical, and all seven canonical all-target checks have zero warnings.

## [2026-10-26] proof | Modern stable active-list observations

[Original active-slot RED/GREEN](investigations/consumer-selection-and-red-proof.md#supplied-modern-stable-active-list) proves Retail/PTR supplied transitions, isolation and snapshots through original XML slots. The [contract](../specs/stable-active-list.md) records finite PTR prerequisite chains and the explicit historical deferral. PTR stock remains 134/154 with a traced two-key replacement; Retail remains 8/10 without raw changes. All seven canonical all-target checks have zero compiler warnings, formatting/readability pass, and all 29 runtime payloads retain unchanged original CVar guards.

## [2026-10-26] feature | Exclusive addon test roots

[CLI reference](reference/cli-commands.md#run-tests-addon) and [contract](../specs/exclusive-addon-paths.md) document repeatable CLI roots and environment-only isolation. Candidate discovery, explicit addon loading and test lookup share the selected roots; bundled TestFramework is located explicitly. Ordinary loader/CLI RED, nine targeted GREEN cases, three full CLI acceptance assertions and all seven zero-warning canonical all-target checks pass. Retail stock remains exactly 8 raw keys / 10 occurrences. Both InTimeBL runs pass 10 unit, 4 generator and 4 simulator assertions; exclusive discovery loads only InTimeBL rather than 66 candidates. The observed missing C_ChallengeMode.GetActiveChallengeMapID remains report-only, outside the CLI feature.

## [2026-10-25] investigation | Aura XML event identity

[Fixture boundary](investigations/consumer-selection-and-red-proof.md#cf-2-selected-unit-aura-cleanup) identifies the installed XML delegating wrapper, not a changed Blizzard mixin. The corrected event proof retains target assertions and observes original body dispatch plus event-specific aura visibility. Execution remains pending.

## [2026-10-24] static producer | CF-2 selected-unit aura cleanup

[Consumer and contradiction proof](investigations/consumer-selection-and-red-proof.md#cf-2-selected-unit-aura-cleanup) links the [contract](../specs/clear-blocked-auras.md): Retail/PTR clear the existing effective unit block set in place; three unchanged original-consumer selectors discriminate constant/no-op/wrong-unit/global clears. Nil rejection stays a separate authorized non-native policy. No build, test, slot or native-parity proof.
## [2026-10-26] proof | Complete PTR Edit Mode display-info

[Complete original-file proof](investigations/ptr-edit-mode-declarations.md#complete-original-display-info-initialization) links the [contract](../specs/ptr-edit-mode-declarations.md):16 declaration-backed read members, exact producer-only RED/GREEN for the whole file and original LossOfControl OnLoad, PTR stock214/280→134/154 with four individually traced additions. The separate preset remains blocked. PTR/Retail/Era each have an accepted all-target receipt with zero warnings; formatting and readability pass.

## [2026-10-26] proof | Supplied item-upgrade eligibility

[Final six-profile proof](systems/item-upgrade-eligibility.md#final-proof--2026-10-26) closes the [supplied-location contract](../specs/item-upgrade-eligibility.md): original generic ItemUtil RED/GREEN, independent inputs, movement/removal, diagnostics, isolation and the reproduced SetReagentCount recreation regression. All seven all-target checks have zero JSON/plain warnings; six raw stock maps are unchanged. The three Mists/Era/Anniversary bag-helper preservation cases remain explicitly BLOCKED at the existing incompatible Blizzard_POIButton TOC, before the seed/query. The fixture supplies a shown-frame context, not an original upgrade window.

## [2026-10-26] implementation | PTR SwingTimer declarations

[Original SwingTimer constructor](investigations/ptr-edit-mode-declarations.md#swingtimer-declaration-boundary) reaches the exact Scale RED at800/801. Both pinned declaration families and metadata pass unchanged full-constructor GREEN through the existing runtime-only PTR gate. Exact master/GREEN stock stays216/282, with both new raw keys traced to the absent SwingTimer system map key at797. That next boundary remains unfixed. PTR/Retail/Era all-target checks have separate accepted receipts and zero warnings; formatting/readability pass.

## [2026-10-26] proof | Forever temporary CVars

[Single overlay and original listener identity](systems/forever-temporary-cvars.md) records original Gamepad/TargetLogic RED, persisted-file protection, authenticated normal/secure replay listeners, and the explicit unmodelled nil diagnostic. Four exact Forever GREEN cases pass at 70e4d148b. Stock remains byte-identical at 26/26→26/26, formatting passes and all seven canonical all-target checks have zero warnings at 6f50f3002. Accepted TTS bytes and historical nil deferral are unchanged.

## [2026-10-26] implementation | Supplied active loss of control

[Model and final proof](systems/lua-api.md#active-loss-of-control-state) link the [contract](../specs/active-loss-of-control.md). Byte-identical Retail original-display RED/GREEN, explicit overlay fixture, and positive Wrath absence pass. All seven raw stock maps are unchanged; all seven separate all-target checks pass with zero compiler warnings. PTR consumer proof was deferred at this checkpoint; the [later restored proof](systems/lua-api.md#restored-ptr-original-consumer-proof-2026-10-26) follows the merged display-info repair without fixture replacement.

## [2026-10-26] implementation | Mists supplied LFR availability

[Original PVEFrame and optional availability](systems/mists-lfr-availability.md): original-line missing-function RED is observed; the separate C API module publishes only on ACTIVE Mists, returns supplied booleans and raises an approved named missing-input error when unset. The revised byte-identical pair passes GREEN with ten observations and fails RED at line229. A line observer proves LFR state before the exact out-of-scope scenario error. Stock remains 6/12 with two missing-input key replacements and unchanged survivors. Mists/Retail/Era all-target checks have zero warnings; formatting and changed-line readability pass.

## [2026-10-26] proof | Supplied query catalogs

[Audit and contracts](investigations/invented-query-defaults.md) record pinned declarations, selected original Mists bank and Retail/PTR/Forever RAF RED/GREEN, byte-identical producer-only RED tests, unchanged stock maps, seven zero-warning all-target checks and formatting/readability. The fresh RAF assertion now expects zero and an explicit one-version sibling preserves its old checks. Transmog stays unresolved and unchanged. The old Mists storage flow still fails before the bank assertions at the same missing TriggerTutorial boundary on base and GREEN; no assertion is weakened.

## [2026-10-25] proof | Mists supplied map display

[Original group-provider proof](investigations/map-display-info-model.md#mists-original-onload-consumer--2026-10-25) passes exact corrected RED and supplied-state GREEN plus return-arity preservation. Stock 10/16→8/14 has no additions. Mists/Retail/Era/Anniversary all-target checks pass with zero warnings; formatting and readability pass. The actual OnLoad boundary precedes post-load fog-pin mutation; the separate defect is recorded, not fixed.

## [2026-10-25] proof | PTR completed module imports

[Original consumers and shared registry](systems/addon-module-imports.md#ptr-original-consumers--2026-10-25) link the [module contract](../specs/addon-module-imports.md#ptr-original-module-consumers): each exact selector rejects constant/no-op imports, original Utility identity and behavior pass, Forever preservation passes, and all seven all-target checks have zero warnings. The checkpoint separates traced raw stock-key replacements, cfg-equivalent proof carry-over and unsupported-profile runtime limits.

## [2026-10-25] Retail/PTR proof | CF-2 party minimum

[Original consumers](investigations/consumer-selection-and-red-proof.md#cf-2-party-minimum-staging) pass both exact RED→GREEN selectors on R/P; stock12/14→10/12 and244/312→242/310 has no additions/count changes. Lane tests remain isolated from removed TTS tests. Private fixture/producer imports and PTR TOC selection are repaired. R/P/Era all-target checks have zero warnings; formatting/readability and all 28 original-CVar guards pass. Mists remains deferred.

## [2026-10-24] static producer | CF-2 party minimum

[Producer and proof limits](investigations/consumer-selection-and-red-proof.md#static-producer-preparation) update the [contract](../specs/party-min-level-scenario-availability.md): Retail/PTR supplied roster minimum and subtype/random-filtered scenario projections, no new defaults or test edits. Producer-only RED child prepared for future slots; no runtime or compiler proof. Mists remains blocked on IsLFREnabled.

## [2026-10-25] repair | Fog pin workaround scope

[Template-only refresh](investigations/world-map-fog-of-war-overlay-model.md#post-load-workaround-scope) removes the provider.pin scan that copied fog callbacks onto unrelated pins. Original WorldMap group and highlight RED/GREEN pass on Retail, Mists and Era; original Retail fog refresh preservation passes. Stock maps remain exactly 12/14, 8/14 and 0/0, with no additions. All seven all-target checks have zero warnings; formatting and readability pass. Native SetUiMapID callback dispatch remains missing, so the fog refresh substitute stays.

## [2026-10-25] proof | Supplied social squelch

[Original listing controls](investigations/consumer-selection-and-red-proof.md#supplied-social-squelch) pass the final three-profile false/true/false and isolation selector against byte-identical producer-only RED tests. Stock removes only the squelch pair on each profile; all-target, formatter and readability evidence is complete. Native account defaults and voice-provider policy remain excluded.

## [2026-10-25] proof | Forever explicit gamepad capability

[Capability state and wrapper proof](systems/gamepad-mapped-state.md#explicit-enabled-capability) links the [contract](../specs/forever-gamepad-enabled.md): existing GamePadEnable CVar input, independent of mapped sticks; original secure restricted wrapper RED/GREEN, unchanged 26/26 Forever stock. Retail/PTR exact absence controls pass; their stock maps remain 16/18 and 296/410. All three all-target checks and formatting pass under the pre-I1 warning allowance. Native device detection remains unknown; startup is not clean.

## [2026-10-25] investigation | PTR regional names

[Sequential original-consumer proof](investigations/ptr-regional-names.md) distinguishes both missing calls before full GREEN. PTR clears all UnitFrame155 keys (296/410→272/348), with 6 added raw keys individually traced. Forever 70532 remains exactly 26/26; naming/graveyard preservation passes. Retail/PTR/Forever all-target checks satisfy zero/known-three warning limits.

## [2026-10-25] proof | Final housing PTR/Retail acceptance

[Final original-consumer proof](systems/housing-spatial-presence.md#final-ptrretail-acceptance): PTR housing GREEN/endpoint RED, talent false→true→false, Retail eight-state preservation, traced stock deltas, and zero-warning PTR/Retail all-target checks. The documented PTR unlock-level constant preserves Retail/Forever publication.

## [2026-10-25] proof | Housing texture boundary and remaining PTR dependency

[Accepted texture/retail gates](systems/housing-spatial-presence.md#texture-fix-acceptance-and-remaining-ptr-dependency): original PTR template RED/GREEN, Retail eight-state preservation, both all-target checks and formatting pass. PTR housing/talent remains blocked on separately owned IsWoWHack. Raw stock additions are traced without masking.

## [2026-10-25] fix | Button atlas region lifetime

[Original PTR template RED](systems/housing-spatial-presence.md#ptr-microbutton-region-lifetime) shows the shared active setter skipped region creation on a lookup miss. Restore region creation/publication before optional pixel application; no vendor or catalog fabrication. GREEN pending.

## [2026-10-25] implementation | PTR talent-award history

[Original startup RED](systems/housing-spatial-presence.md#ptr-talent-award-startup-boundary) identifies the declared C_SpecializationInfo endpoint. A supplied lifetime-history boolean avoids invented level/rank policy; the producer and false/true/false consumer test are staged for GREEN.

## [2026-10-25] proof | Retail housing plot and PTR dependency

[Accepted proof and limits](systems/housing-spatial-presence.md#accepted-retail-proof-and-ptr-dependency): repaired original Retail eight-state consumer GREEN, missing-producer RED, both interior selectors on both sides and six callable mutants. Final repaired-source checks are Retail zero warnings/PTR three allowed warnings. PTR eight-state acceptance is BLOCKED-ON the separate input-interface-style merge; no native policy or current PTR GREEN claim.

## [2026-10-25] fixture | Housing bootstrap observer lifetime

[Observed third-state failure and repair](systems/housing-spatial-presence.md#bootstrap-observer-lifetime): use the real bootstrap load phase so the first full addon load cannot replace the observed publisher. Assertions and production/vendor code are unchanged; paired repaired-fixture proof remains pending.

## [2026-10-25] implementation | PTR keyring startup boundary

[Original startup RED](systems/housing-spatial-presence.md#ptr-keyring-startup-boundary) links the [PTR capability contract](../specs/ptr-keyring-capability.md). Declared C_ActionBar.ShouldShowKeyring projects supplied action-bar state, without a C_Container alias or invented native constant. Original-consumer GREEN remains pending.

## [2026-10-25] implementation | Housing plot blocker boundary

[Current-house shape and startup](systems/housing-spatial-presence.md#current-house-shape-and-ptr-startup) links the [nullable snapshot contract](../specs/current-house-info.md): original tutorial data/utility fixture loads, state-backed documented HouseInfo and declared PTR-only SHARD_TRANSFER. Merged original-consumer RED observed; GREEN and final proof pending. Native policy remains unknown.

## [2026-10-24] staged | Housing house-or-plot presence

Added [spatial presence model](systems/housing-spatial-presence.md) and [contract](../specs/house-or-plot-presence.md), original registered-event selector, profile TOC evidence and static contradiction matrix. Runtime/compile gates remain pending; Forever's selected consumer and excluded downstream controls bootstrap are distinct.
## [2026-10-25] proof | Classic defensive aura timer completion

The [completion matrix](../specs/aura-spell-classification-identifiers.md#classic-completion-proof--2026-10-25) records Era/Anniversary stock-timer RED/GREEN, original AuraUtil preservation and exact stock differences with no additions. Era/Anniversary all-target checks retain only the three permitted dead-code warnings; Retail has none. Known TTS residue remains separately owned, so no baseline is changed.

## [2026-10-25] investigation | Classic opaque aura timers

[Original callback attribution](investigations/classic-startup-producer-cascades.md#opaque-private-aura-timers) resolves four erased nil calls to the declared defensive query. Existing-model Era/Anniversary capability repair is staged; runtime GREEN and checks remain pending. TTS is separately owned.

## [2026-10-25] investigation | Mists battlefield vehicles

[Vehicle provider boundary](investigations/mists-battlefield-vehicles.md): confirmed pinned plural/singular signatures, selected Mists TOCs, original WorldMap provider and XML pin path. Committed supplied-state schema and original-consumer fixture before publication. Corrected implicit startup dependencies, observed missing-call RED, then passed supplied-pin GREEN. Raw captures replace two vehicle errors with two traced existing DeathMap errors; exact base `05f95ab1c` reproduces BEFORE 12/18, paired producer-only RED fails with identical tests, and Mists all-target checking passes with three inherited warnings. Retail all-target checking passes with zero warnings; formatting and readability pass. Native vehicle population remains intentionally unmodeled.

## [2026-10-25] proof | PTR I4 batch2 landing

[Eight exact consumer pairs](investigations/patch-12-1-7-api-audit.md#batch2-landing-proof) pass GREEN and fail producer-only RED at original Blizzard lines. Stock296/410→272/378 retains ten individually traced successor keys. Retail/PTR all-target checks meet zero/known-three warning limits; formatting and Retail absence pass. Preset and aggregate tests remain outside the normal suite. Slot1 is released; the current merge-tree has only a wiki-log conflict for main.

## [2026-10-25] implementation | PTR supplied WoWHack mode

[Original consumer REDs](investigations/patch-12-1-7-api-audit.md#supplied-wowhack-mode) reach MicroMenu207 and UIErrorsFrame12. The [contract](../specs/ptr-i4-game-rules.md) uses existing active-mode state and enum data; both exact consumer GREENs pass. Final merged stock/check acceptance remains pending.

## [2026-10-25] implementation | PTR I4 supplied GameRules inputs

[Five original-line RED boundaries](investigations/patch-12-1-7-api-audit.md#i4-gamerules-and-recentallies-prerequisites) precede capability queries and SD selection mutation. Enum-only replay passes RecentAllies labels. Preset query and final runtime/check acceptance remain pending.

## [2026-10-25] prerequisites | PTR I4 GameRules and RecentAllies

[Source-bound original RED](investigations/patch-12-1-7-api-audit.md#i4-gamerules-and-recentallies-prerequisites) records Barbershop, CharacterCreate and RecentAllies boundaries plus upstream setter/preset blockers. Only documented enum prerequisites are implemented in this step; six function producers and GREEN remain pending.

## [2026-10-25] decision | PTR SharedXML executes twice

[User decision](investigations/ptr-input-interface-style.md#user-decision-two-environments-2026-10-25) corrects only the PTR listener expectation to two, one per normal/secure environment. Native modern count remains unproven; Retail decompilation is the revisit boundary. [Final proof](investigations/ptr-input-interface-style.md#approved-twice-final-proof-2026-10-25): exact PTR GREEN passes, producer-only RED rejects the original event, PTR/Retail all-target checks pass with allowed-three/zero warnings. Forever case 1 is a documented missing API without capability state; report-only. Slot 2 released.

## [2026-10-25] runtime proof | PTR input listener environment count

[Slot-2 results](investigations/ptr-input-interface-style.md#slot-2-execution-2026-10-25): RED reaches the original rejected event; GREEN records two listeners via normal/secure replay and is blocked by a native answer. Forever 3/4 pass; both all-target gates pass with the allowed inherited warnings. Raw stock maps retain all successor errors.

## [2026-10-25] static stage | PTR input event validity

[Original-consumer extension](investigations/ptr-input-interface-style.md#ptr-event-validity-extension-2026-10-25) records the documented PTR epoch exception, load-error and listener registration assertions, and the new event-only RED/GREEN pair above the existing namespace publication. No slot, compilation or runtime proof.

## [2026-10-24] static stage | PTR input interface style

[Selected consumer and contradiction table](investigations/ptr-input-interface-style.md) link the [contract](../specs/ptr-input-interface-style.md): authenticated PTR70493 docs, original SharedXML runtime-selection selector and existing state model. Separate test-first and GREEN source phases expose the existing model to PTR through ACTIVE; no build, slot or runtime RED/GREEN.
## [2026-10-25] proof | Forever native-unknown-only baseline

[Baseline](../baselines/README.md#forever-lua-errors) and [consumer scope](investigations/forever-startup-gaps.md) bind 21 passing exact selectors and the stock capture at `1fcbddf67`. No idle sentinel or locality catalog is invented; housing's excluded positive publisher is explicit. One all-target check per requested profile passes at `b910efd8d`: Retail zero warnings, Forever/PTR three expressly allowed inherited dead-code warnings each. Formatting passes; no warning suppression or source change to the separately owned late-bind test is retained.

## [2026-10-25] investigation | Forever startup supplied inputs

[Startup gaps](investigations/forever-startup-gaps.md) records the 76-message reproduction, eight original-consumer RED→GREEN selectors and explicit native-unknown target/locality boundaries. First repaired capture:40 raw messages; remaining service fixes and final acceptance pending.

## [2026-10-25] fix | Byte-preserving Lua source/cache boundary

Updated [CASC cache](systems/casc-asset-cache.md#blizzard-ui-lua-source-bytes) and [contract](../specs/casc-loading.md#blizzard-ui-source-bytes): Lua cache reads/content markers are byte-based; XML/TOC/XSD remain strict UTF-8. Production TOC/addon loading was already raw-byte safe. Exact fixture tests cover sync and runtime boundaries.

## [2026-10-25] source | Forever wowf product selection

[Selected-target checkpoint](../updating-blizzard-ui-to-a-new-patch.md#current-selected-target--october-25-2026) records wowf 1.60.1.70532 / build2582289d81e380163c7a13472df4cb81, repaired live desktop indexes, idle Syncthing and authenticated local root/encoding. Selector/regression now expect wowf. Builds, offline sync, baseline and startup await a released slot after club-unread-integrate and S49; static work is not runtime acceptance.
## [2026-10-25] staged | Forever verified non-resident Gethe sources

[Cache rule](systems/casc-asset-cache.md#forever-mapped-non-resident-sources) and [contract](../specs/casc-loading.md#forever-mapped-non-resident-ui-sources) record immutable same-build Gethe blobs only for mapped EKeys absent from local indexes, raw CKey/MD5 validation and per-file provenance. Resident CASC and unmapped failures remain separate. Static tests/code committed separately; execution and stock startup remain pending.
## [2026-10-24] static producer | CF-2 Classic map display

[Map display model](investigations/map-display-info-model.md#cf-2-classic-publication--static-producer-2026-10-24) records Era/Anniversary publication through the existing backing state and numeric/security parser. Tests are unchanged; static GREEN/RED source custody is separate from pending runtime acceptance. No build, test or slot.
## [2026-10-25] investigation | S49 rejected refresh repair

[Companion spell backing](investigations/wrath-companion-cooldown.md#s49-reject-repair-static-2026-10-25): portable receipt paths and seeded-mount selector regression staged; generated catalogs and runtime proof still await a slot.

## [2026-10-24] investigation | Companion S1/S2 and accepted req-13

[Cooldown notes](investigations/wrath-companion-cooldown.md) replace guessed
arbitration with req-13 ordered-history signed endpoint/tie and sticky-enable
rules. Shared source-category flags, absent-player zero returns and supplied
critter spell joins now have original-consumer selectors. Static contradiction
table only; edit-only work, no runtime proof. Rune applicability remains UNKNOWN.

## [2026-10-24] investigation | Companion pre-review repair

[Cooldown notes](investigations/wrath-companion-cooldown.md) now bind each cooldown
selector to original PetPaperDollFrame widget observations. Matching supplied
start-recovery categories gate GCD; on-hold state controls numeric enable.
Static-only contradiction table and Q5 UNKNOWN ledger retained. Runtime remains
blocked until wrath-relic-slot merges; unchanged error assertions still apply.
## [2026-10-24] static stage | CF-2 PvP completion

Updated [consumer evidence](investigations/consumer-selection-and-red-proof.md#cf-2-supplied-pvp-match-completion) and [contract](../specs/pvp-match-completion.md) with the Retail/PTR supplied-state producer, unchanged original-consumer selector, paired producer-only subtraction and standalone constant/no-op contradictions. Existing HasMatchStarted and Forever remain unchanged. No build, runtime test, slot, push or native-parity claim.
## [2026-10-25] build | Debug metadata and persistent-slot incremental reuse

Dev/test profiles use `debug = 0` (cherry-pick `7a49b872c`); source-line backtraces are unavailable. The sim-data optimization level is unchanged. [Slot builds](../remote-builds.md#local-slot-builds) enable incremental compilation only through the fixed per-slot BindPaths source path. Python RED/GREEN evidence is recorded in `~/.local/state/wow-ui-sim/handoff/ct-incr-debug0/REPORT.md`; no Rust build was run.

## [2026-10-25] maintenance | Utility command admission and lock rebase

[Findings](investigations/compile-bin-lockwatch.md) record rebase to `b2ca0becd`, current command feature admission, preserved historical evidence, and two offline metadata runs: 781 unchanged package records and stable lock bytes. Master already normalized the lock; no compile or CPU proof.

## [2026-10-25] investigation | Compile binary selection

[Source findings](investigations/compile-bin-lockwatch.md) and [contract](../specs/integration-bin-selection.md): opt-in utility bins preserve wow-sim test consumers and operational builders. Static-only; no slot/build/CPU proof.

## [2026-10-24] design | Generated data crate boundary

[Crate split](design/generated-data-crates.md) preserves the root facade and selected tables while isolating common catalogs from profile features. Same-slot touched-root rebuild 413.80→258.52 s; peak child RSS6,189,056→2,717,272 KiB. Retail/Wrath checks and94 bounded Rust tests pass; all23 generated files retain their hashes. Single warm-dependency samples, not a cold-build or full-profile claim.

## [2026-10-24] source | CF-2 club unread staging

[Shared stream model](systems/club-membership.md#unread-streams-cf-2) and [contract](../specs/club-unread.md) record original FrameXMLUtil/MicroMenu consumers, static callable-mutant contradictions and the schema-first RED commit. Four unread endpoints replace the empty-settings shim; existing stream queries share Club snapshots. No builds/tests/slots or native-parity claim; Retail/PTR/Forever proof deferred.

## [2026-10-24] source | Patch 12.1.7 I4c static dispositions

[Removal and publisher classification](investigations/patch-12-1-7-api-audit.md#i4c-distinguish-removal-intent-from-selected-source) links the [contract](../specs/patch-12-1-7-source-accounting.md#i4c-removal-contradictions-and-excluded-publishers): 1,202 more static cells decided; 3,966 remain UNKNOWN. Surviving declarations contradict literal retirement, explicit TOC exclusions stay source-only, and absent spellings receive no native removal credit. No runtime/build/slot.
## [2026-10-24] static stage | Wrath bank selected-rank permissions

[Contract](../specs/wrath-guild-bank-rank-permissions.md) and [model/contradictions](investigations/wrath-guild-info.md#bank-permission-model) record accepted laptop12340 evidence, explicit host rank rows, initial rank0 seed, selected-rank projections and independently discriminating original dropdown tests. No compile, runtime tests or slot use. Prior held-producer statements below describe the earlier stage; current acceptance remains pending parent RED/GREEN.

## [2026-10-24] static repair | Wrath guild-info GREEN blockers

[Exact matrix](../baselines/wrath-guild-info-green-blockers.md) classifies all17 saved regressions as missing supplied inputs, preserving every assertion. F1 supplies its display rank before load; a separate initialized-state contract pins no synthetic guild. Original nonleader dropdown completion RED is staged, not executed or a permission-value discriminator. Both bank getters remain held for native facts and a real permission model. Seven exact profile lists are recorded; Wrath/Retail are required lane gates. No builds, slots, agents or new runtime proof.

## [2026-10-24] investigation | Wrath guild-info staging

[Native consumer and model](investigations/wrath-guild-info.md) links the [contract](../specs/wrath-guild-info.md): existing cache/rank-right reuse, Wrath-only empty/no-guild initialization, two original OnShow branch selectors, static contradiction/selection proof and batch3 seed prerequisites. Edit-only; RED/GREEN, stock and Retail36/42 preservation remain deferred.

## [2026-10-24] source | Forever 70532 static refresh

[New target](../updating-blizzard-ui-to-a-new-patch.md#current-selected-target--october-25-2026) follows the user's installed-build decision: Gethe ca8368f, manifest +55/-3 and limited listfile +55/-1. All 4,486 source blobs match Git and all paths map. Build identity selects 70532; no build, runtime sync, baseline recapture or warning-free proof yet. Prior 70374 evidence remains historical.

## [2026-10-24] proof | Bounded reload XML source reuse

[Contract matrix](../specs/reload-ui.md#generated-xml-layer-reconstruction) records Forever RED16 at0d1e54849, then Forever/default Retail0/0 reload compiles at23f1f629a.27 exact cases/profile, zero-warning builds/checks and formatting pass; current CVars remain unchanged. [Mechanics](systems/reload-ui.md#generated-xml-layer-arguments) retain VM-local objects and XML ordering. Stock startup, paired timing and full Ellesmere acceptance remain separate.

## [2026-10-24] source | Reload XML instance arguments

[Reload mechanics](systems/reload-ui.md#generated-xml-layer-arguments) links the [bounded contract](../specs/reload-ui.md#generated-xml-layer-reconstruction): real16-compilation RED precedes parameterized layer identities through the existing bytecode cache. Profile GREEN remains pending; no full-workload acceptance claim.

## [2026-10-22] source | Wrath F07 applicability
## [2026-10-22] source | Wrath casting and aura projections

Added [projection notes](systems/lua-api.md#wrath-casting-and-aura-projections) and [contract](../specs/wrath-casting-aura-contracts.md) with static-source 12340 facts, original-consumer RED, unchanged modern-only failures and explicit metadata/transport limits. Seven producer contracts and Retail37 preservation pass at20f35943a. Original BuffFrame getter-type RED at19c9a906b precedes the minimal runtime Wrath filename projection. Final14aed640c records native21+seven contracts PASS, sixteen unchanged report-only failures, Retail37 PASS, empty stock arrays and passing Wrath check/formatter. A mandatory Retail prefork setup timeout passed on one exact retry without source/harness changes; failure receipt retained. Reconstructed12340 source, not native execution, supplies getter authority.
## [2026-10-22] investigation | Wrath F13 native loader fixtures

[Diagnosis](investigations/wrath-fixture-f13.md) and [contract](../specs/wrath-fixture-f13.md) separate three native fixture repairs from24 unchanged modern-only failures and five additive specimens. Before: Wrath0/27PASS, Retail26/27PASS (pre-existing Archaeology TOC failure); companion5PASS each. Final merged-code proof6f54e648f: Wrath3/27PASS; Retail26/27PASS with identical baseline statuses; companions5PASS each, stock empty, checks/fmt pass without compiler warnings. No producer edits.
## [2026-10-23] investigation | Wrath F10 separate spell panels

[Consumer-boundary diagnosis](investigations/wrath-spell-panels-f10.md) links [paired results and gates](../baselines/wrath-fixture-f10.md#final-bounded-gates--2026-10-23). Original assertions stay unchanged; native analogues do not replace modern rows. Correct target routing retains invalid attempts and resolves one setup-only failure with a bounded exact retry. Cached expectations remain INFERRED; native12340 panel declarations are unconfirmed. No producer repair or full-compatibility claim.
## [2026-10-22] investigation | Wrath F07 REJECT repair

[Fixture diagnosis](investigations/wrath-fixture-f07.md) links the [exact 32-row matrix](../specs/wrath-fixture-f07.md#exact-rows). EXCL-2 excludes the 22 historical Wrath failures by user decision using `post_wrath_ui_fixture!`; the 10 passing rows stay ungated and all bodies/other profiles remain unchanged. Fresh exclusion proof awaits a granted build slot. Historical pre-exclusion proof: Wrath10 PASS/22 FAIL, Retail32 PASS/0 FAIL; stock Wrath[] and both checks/fmt pass. Native12340 provenance UNCONFIRMED; cached expectations INFERRED.

## [2026-10-22] source | Patch 12.1.7 I0 accounting

Added [12.1.7 source audit](investigations/patch-12-1-7-api-audit.md) and [contract](../specs/patch-12-1-7-source-accounting.md): exact raw body hashes, supplemental index discovery, P01–P12, inherited literal IDs/counts and original header disagreements. Nine Python CLI regression fixtures pass after RED; empty API inventory never implies runtime coverage. Inherited rows stay UNKNOWN until I4; GUID rows deferred pending user decision. Historical seals and runtime/vendor code unchanged.
## [2026-10-22] investigation | Forever original opaque timer pair

Linked [original callback/callee attribution](../specs/c-namespace-nil-members.md#forever-original-opaque-timer-pair--2026-10-22), original-consumer RED and existing-model publication; reconciled current T6 and classification notes. Original-consumer RED→GREEN, Retail preservation, stock pair removal and final checks now recorded in the owning contract.

## [2026-10-22] source | Wrath autocomplete applicability

EXCL-1 applies the user decision: 26 modern-only rows are excluded on Wrath as not applicable to 3.3.5 via the existing compile gate; bodies and other profiles stay unchanged. The glue-scope row remains compiled and failing as an evidence gap. See [coverage boundaries](investigations/wrath-autocomplete-fixture.md#coverage-boundaries) and [contract](../specs/wrath-autocomplete-results.md#known-gaps-current-cycle).

## [2026-10-21] source | Wrath tracked achievements

Added [tracking model notes](systems/lua-api.md#wrath-tracked-achievements) and [contract](../specs/wrath-tracked-achievements.md), separating authenticated 12340 static facts from INFERRED cached-consumer expectations. Current-source Wrath RED54 and Retail72+4 baseline precede the producer. Final merged proof: Wrath54+5 PASS, Retail76 statuses/failures unchanged, both stock arrays empty, warning-free check and formatting PASS. Supplemental public-API zero-ID RED precedes its correction; ten existing compile-gated rows are not counted as executed.

## [2026-10-21] source | Factory-removal M4 world inputs

[API ownership](systems/lua-api.md#factory-removal-world-inputs--2026-10-21) links shared setting/state publication, rooted callback removal/replacement and named missing-world-service defaults to their [contract](../specs/c-factory-m4-world-inputs.md). Frozen/fresh RED and integrated seven-profile targeted GREEN precede one final stock matrix. Assigned M3/M4 signatures disappear and Wrath stays clean; other-batch errors and unlisted cascades remain. FunctionContainer-only callback cleanup has exact RED→GREEN; no native policy parity is claimed.

## [2026-10-21] source | Factory-removal M3 social inputs

[API ownership](systems/lua-api.md#factory-removal-social-inputs--2026-10-21) links tabard DTO projection and isolated temporary capability policies to their [contract](../specs/c-factory-m3-social-inputs.md). Original-consumer source equivalence and fresh Retail RED retained; integrated seven-profile targeted GREEN and the combined stock matrix are recorded in the owning specs, including unfixed residual scope.

## [2026-10-21] proof | Owned C factory follow-up

[Bounded follow-up proof](systems/c-factory-startup-followup.md#bounded-proof--2026-10-21) records 65 original-member cases, seven nil contracts, the single stock matrix, supplied-state checks, unchanged CVars and explicitly held cascades. Wrath stays empty; other profiles are not clean or merge-ready.

## [2026-10-21] source | T6 named startup services

[Factory follow-up](systems/c-factory-startup-followup.md#t6-service-inputs) links real console/activity adapters, named missing service systems and the still-unattributed Forever timer family; runtime proof pending.

## [2026-10-21] source | M5 startup service/catalog inputs

[Factory follow-up](systems/c-factory-startup-followup.md#m5-service-and-catalog-inputs) links early owned-house requests, species-backed pet icons, valid-set catalog state and named battle/bank capability gaps; runtime proof pending.

## [2026-10-21] source | M2 startup state adapters

[Factory follow-up](systems/c-factory-startup-followup.md#m2-state-adapters) links equipment/spellbook/action/availability state and three Forever-only temporary capabilities; runtime acceptance pending.

## [2026-10-21] source | Named M1 startup conditions

[Factory follow-up](systems/c-factory-startup-followup.md#m1-conditions) records three explicitly temporary conditions, missing backing systems and profile scope; generated-contract and stock runtime proof remain pending.

## [2026-10-20] source | C namespace factory removal (F0)

[Namespace diagnostics](systems/addon-loading.md#missing-c-members-f0-2026-10-20) now return nil without memoization. Housing merges explicit defaults without replacing metatables; three named handlers retain diagnostics only. [Contract](../specs/c-namespace-nil-members.md) retains strict/retired nil semantics and explicit state/actions. Five extracted Lua bodies have RED→GREEN under system Lua 5.4; the [frozen full-feature proof](../specs/c-namespace-nil-members.md#frozen-f0-proof) now owns simulator/profile results and M1–M5/T6 runtime gaps. Health gates still fail; one anonymous callback family's root remains unresolved rather than guessed.

## [2026-10-21] source | Wrath positional guild rights

[Projection notes](systems/lua-api.md#wrath-guild-rank-rights) and [contract](../specs/wrath-guild-rank-flags.md) record original native checkbox RED and the bounded Wrath-only positional correction. The contract records native-consumer and guild-model GREEN, paired Retail preservation with unchanged pre-existing fixture failures, and empty stock Lua-error arrays under both profiles.

## [2026-10-20] investigation | Wrath native friends legacy surface

[Diagnosis](investigations/wrath-friends-legacy-surface.md) records the original native friends consumer and raw-global/call failure boundary. F02 now retains the mixed case's native UI and generic identities; producer repair belongs to a separate lane. The source-bound Rust case now executes and fails at the original consumer. Its authoritative12340 offline-connected=nil expectation is retained for joint verification with the producer lane; no isolated rebuild or producer fix is claimed.

## [2026-10-20] source | Wrath native chat layout preservation

[Diagnosis](investigations/wrath-chat-layout.md) and [contract](../specs/wrath-chat-layout.md) record the corrected pre-addon RED at `60fcdf225`: native `430x120/(32,130)` becomes modern `430x170/(35,50)`. A post-entry snapshot was invalid because entry automatically applies simulator workarounds. Native geometry remains owned by FrameXML; the contract now records bounded GREEN, headless observation, Retail preservation with exact-base failure classification, and warning-free formatting/check proof.
## [2026-10-20] investigation | Wrath addon-load fixture ordering

[Fixture notes](investigations/wrath-addon-load-fixture.md) record source-bound original-consumer RED and the separate production-order correction: profile FrameXML before Blizzard addon loading. No producer, vendor or baseline change. Corrected-fixture runtime evidence remains pending.

## [2026-10-20] source | Native Wrath action callback projections

Updated [Lua API](systems/lua-api.md#wrath-action-callback-projections) with the shared native fixture, separate range backing model and legacy adapters; [contract](../specs/wrath-action-callback-queries.md) owns source facts, exact bounded proof and remaining model gaps. No native execution or all-profile parity claim.

## [2026-10-20] source | Wrath XML load diagnostics contract

Added [diagnostic requirements](../specs/xml-load-diagnostics.md) and [loader boundary notes](systems/addon-loading.md#wrath-file-load-diagnostics), superseding the earlier X2 handler assumption with laptop-authenticated 12340 channel/text/continuation facts. Source-bound original DebugTools RED→GREEN; producer classifies at file boundaries and retains exact texts through existing warnings without a new logging/severity path. Wrath67 and Retail61 bounded passes; original genuine Lua consumer and Retail's pathless parse-error policy preserved.
## [2026-10-20] investigation | Wrath native friends legacy surface

[Diagnosis](investigations/wrath-friends-legacy-surface.md) records the original native friends consumer and raw-global/call failure boundary. F02 now retains the mixed case's native UI and generic identities; producer repair belongs to a separate lane. The source-bound Rust case now executes and fails at the original consumer. Its authoritative12340 offline-connected=nil expectation is retained for joint verification with the producer lane; no isolated rebuild or producer fix is claimed.

## [2026-10-20] source | Wrath native chat layout preservation

[Diagnosis](investigations/wrath-chat-layout.md) and [contract](../specs/wrath-chat-layout.md) record the corrected pre-addon RED at `60fcdf225`: native `430x120/(32,130)` becomes modern `430x170/(35,50)`. A post-entry snapshot was invalid because entry automatically applies simulator workarounds. Native geometry remains owned by FrameXML; the contract now records bounded GREEN, headless observation, Retail preservation with exact-base failure classification, and warning-free formatting/check proof.
## [2026-10-20] source | Wrath legacy friends

[Lua API ownership](systems/lua-api.md#wrath-legacy-friends) links the [four-global contract](../specs/wrath-friends-legacy.md): laptop static12340 tuples/coercion/GUID selection, shared inferred response policy, four executed RED failures including original FriendsFrame.lua:258, then Wrath5 and Retail19 passes. Both stock startups are clean, Wrath check is warning-free and formatter passes. Retail check and joint F02 integration are deferred to the merge gate; ignore/add/remove and native transport/status/sorting remain excluded.

## [2026-10-20] investigation | Shared-target test source binding

[Harness notes](systems/prefork-test-harness.md#shared-target-source-binding--2026-10-20) record corrected relocation RED: the second-root invocation executes stale first-root source and fails against a runtime expected-root input. Compile-time manifest binding also failed; the forced config-relative custom input passes same-slot relocation1+1. A real Wrath integration build after foreign-checkout helper seeding has1,791 requested-worktree module paths and zero compiler warnings; exact TimeManager still executes one expected fixture-before failure. Separate before-fixture source-bound receipts show Retail17/17 passing and Wrath13/13 failing, including one executed TimeManager test; historical stale/zero-selection receipts remain invalid.

## [2026-10-20] source | Wrath message-frame method and metadata boundary

[Widget state](systems/widget-system.md#message-history-and-translation-target-state--2026-10-16) and [Lua API](systems/lua-api.md#container-message-history-and-transform-producers--2026-10-16) link the [access-ID contract/proof](../specs/message-frame-access-history.md#access-id-correction-proof--2026-10-20): authenticated plain-method table, distinct cached indices, native Wrath metadata/zero-ID rules and preserved Retail surface/tuple. Six-case RED→GREEN, both-profile bounded preservation, empty stock startups, zero-warning checks and formatter pass are recorded with worktree-only ELF binding and unchanged original CVars. Four Wrath chat failures reproduce on master. Native execution, universal method leaks and backFill-ordering/queue-timing changes remain excluded.

## [2026-10-20] source | Numeric-secret tooltip selectors

[Tooltip bridge notes](systems/lua-api.md#retail-1205-tooltip-spell-and-mount-identifiers) link the [owning contract](../specs/tooltip-spell-mount-identifiers.md#numeric-secret-original-consumer-contract): original meter OnEnter and dynamic mount arg1 RED, explicit identity/presentation policy and independent NeverSecret optionals. P3 presentation is not used to initialize the meter row. Original-consumer RED→GREEN, two-sided preservation, private identity after GC and clean stock startup are bounded Retail receipts; native parity remains INFERRED.

## [2026-10-20] source | Numeric-secret presentation selectors

[Lua API notes](systems/lua-api.md#numeric-secret-spell-presentation-selectors) link the [owning contract](../specs/spell-secret-presentation.md): authentic-wrapper original meter/reward RED precedes opt-in host inspection and secret resolved Info identity. Public parsing, shared strict guards and action/book boundaries remain unchanged. Core GREEN precedes distinct original-tooltip description RED and its producer; the contract now retains final five-case GREEN, two-sided preservation, clean startup and formatting. Link sink and casting-producer gaps remain explicit.

## [2026-10-20] source | Retail unused currency flag boundary

[System notes](systems/lua-api.md#retail-unused-currency-flags) link the [proof owner](../specs/currency-unused-mutations.md#bounded-proof). Existing CurrencyInfo flags now drive the original checkbox/provider/popup; native grouping remains held rather than inferred into a synthetic catalog.

## [2026-10-20] source | Numeric-secret aura duration and caster selectors

[C API selector boundaries](systems/lua-api.md#c-api-numeric-secret-selector-boundaries) link [duration](../specs/secret-selector-aura-duration.md) and [caster identity](../specs/secret-selector-aura-caster.md): original PTR pandemic and Retail/PTR caster consumers, retained duration outputs and secret-selector GUID publication. Native aura-output restriction remains held; the existing inactive-party DurationObject fixture stays separate.

## [2026-10-20] source | Numeric-secret counts and usability

[C API selector boundaries](systems/lua-api.md#c-api-numeric-secret-selector-boundaries) link [count/usability](../specs/secret-selector-count-usability.md). Counts retain alias-first strict-u32 selection, usability retains raw known membership, and output predicates stay independent. Historical reject-all-number-secret requirements now point to this bounded subset; native full-grammar/secrecy claims remain excluded.

## [2026-10-20] source | Numeric-secret classifications

[C API selector boundaries](systems/lua-api.md#c-api-numeric-secret-selector-boundaries) now link the [bounded classification contract](../specs/secret-selector-classification.md). Numeric host lookup does not widen shared readers or ExternalDefensive; output secrecy remains explicit simulator policy. Runtime receipts stay in the contract.

## [2026-10-19] evidence | Factory preservation and profile compilation

[Factory contract](../specs/reload-ui.md#bounded-forever-factory-proof--2026-10-19) records matching pre/post characterization, unchanged Lua bodies, fresh VM retirement and warning-free Forever/default Retail compilation. Quiet-window wall-time and unchanged Ellesmere acceptance remain pending; startup sampling excludes the initial Blizzard/XML load.

## [2026-10-19] system | Constant XML method factory reuse

[Prototype mechanics](systems/reload-ui.md#constant-dispatch-factories) includes the one measured XML method factory, preserving exact source/chunk identity, fresh captures and slot-disable policy. [Contract](../specs/reload-ui.md#dispatch-factory-isolation) links real-XML pre-change characterization; post-change and quiet-window proof remain pending. Generated frame-ID churn stays unchanged.

## [2026-10-19] system | Reload dispatch factory prototypes

[Lifecycle mechanics](systems/reload-ui.md#constant-dispatch-factories) documents VM-registry prototype anchors and fresh closure/environment bindings without changing authored Lua bodies. [Contract](../specs/reload-ui.md#dispatch-factory-isolation) tracks characterization and pending post-change proof separately; no quiet-window wall gain or full acceptance claim yet.

## [2026-10-19] source | Wrath readiness and placed-frame reconstruction

[Reload mechanics](systems/reload-ui.md) link the [proof owner](../specs/reload-ui.md#wrath-12340-requirements): A–D bounded GREEN, two-sided C preservation and ticked original Stopwatch control. Wrath now uses readiness-driven VARIABLES_LOADED and argless PEW without synthetic WoWUISim completion. E stores character-local placed geometry in simulator units and cancels mirrors only; eight bounded runtime cases pass, with inherited-scale roundtrip and two-sided disabled-persistence control. [Final implementer gates](../specs/reload-ui.md#final-implementer-gate--2026-10-19) record full-profile Wrath23/23, both library21/21 subsets, Retail bin6/6 after test-process isolation, four warning-free checks and both startup arrays empty. Two unchanged wrong-profile Wrath binary fixtures remain explicitly non-blocking; independent integrated verification is pending. GameMenu early-binding and cursor/spellbook gaps remain separate.

## [2026-10-19] source | Managed Wrath saved-scope order and Retail addon payload

[Managed restoration](systems/reload-ui.md#managed-addon-restoration) links the [contract](../specs/reload-ui.md#wrath-12340-requirements): original Stopwatch and Retail Settings consumer REDs precede the producer. Wrath now restores declared scopes once after code; real-addon Retail notifications append parsed-binding metadata. Value semantics remain INFERRED; LoD SV ownership stays UNMODELED. GREEN and two-sided preservation remain pending.

## [2026-10-19] source | Wrath shutdown-before-save and combat window

[Reload retirement](systems/reload-ui.md#environment-retirement) links the [12340 proof matrix](../specs/reload-ui.md#wrath-12340-requirements): original logout consumers and old-VM trace REDs, combat-entry RED, and passing noncombat control. Wrath shutdown now finishes the lifecycle callbacks before saving without erasing combat; its protected-state predicate covers the temporary window. Reentry's finer event slot remains INFERRED. GREEN is pending; missing minimap-arrow construction remains separate.

## [2026-10-19] source | Wrath cinematic reload eligibility

[Reload ownership](systems/reload-ui.md#request-and-ownership) links the [bounded contract](../specs/reload-ui.md#wrath-12340-requirements): exact prerequisite fixture RED, original popup disable/query GREEN, then a distinct cinematic RED at `2711a473e`. The owner guard is Wrath-only; no combat refusal or unknown taint feedback is invented. Eligibility GREEN remains pending.

## [2026-10-19] source | Wrath ReloadUI facts and popup prerequisite

[Reload mechanics](systems/reload-ui.md#request-and-ownership) link the [12340 contract and pending matrix](../specs/reload-ui.md#wrath-12340-requirements). Original StaticPopup acceptance exposed a missing legacy DisableAddOn endpoint; Wrath alone calls it among the seven shipped caches. Registration shares the modeled C_AddOns function. Behavioral GREEN and cinematic eligibility remain pending; Retail chronology remains UNKNOWN, with separate LoD-SV ownership and placement-unit bounds.

## [2026-10-19] source | Wrath single-class spellbook views

[System notes](systems/lua-api.md#wrath-single-class-spellbook-projection) link the [owning contract](../specs/wrath-spellbook-tabs.md). Two Wrath-only producers derive tab views and compact-slot mappings from existing membership and publish synchronous updates. Original-consumer/API RED→GREEN4/4 is retained with unchanged original CVar stat/hash; boundary/profile preservation remains pending. Tickless cursor evidence is not native timing proof.

## [2026-10-19] source | Wrath dialog request/response plumbing

[System notes](systems/lua-api.md#wrath-dialog-requestresponse-plumbing) link the [staged turn-in contract](../specs/wrath-quest-turn-in.md#staged-producer-proof): shared original-progress feature-absence RED, single concrete giver and executed A3 12-control/18-boundary gate, followed by complete bounded B GREEN, Wrath preservation and final zero-warning gates. Exact proof is tracked by the contract. W1b's authenticated laptop 12340 source-reading answers supersede W1's inference: clear NPC/inform, then interact target, then synchronous FINISHED; zero-NPC CloseQuest is a no-op. Native QuestChooseRewardError feedback supersedes the no-op contract. W1b's seven original-consumer cases reached named behavioral RED before producer edits. Real feedback and centralized finish cleanup now replace the no-op and pre-cleared-token paths; turn-in37/37 and Wrath-specific preservation41/41 pass at5a27bb24f; generic controls, startup, fmt and final Wrath check remain pending. No native capture claimed.

## [2026-10-19] evidence | ReloadUI default-retail compilation

[Contract](../specs/reload-ui.md#bounded-retail-proof--2026-10-19) records full-default retail `cargo check -j1` with zero warnings, including `wow-sim`, `wow-cli`, library and auxiliary binaries. The check and 69 component-scoped behavioral passes cover the same Rust tree; later changes are documentation only. Original CVar hash/stat remain unchanged. Native lifecycle facts and full Ellesmere acceptance remain separate.

## [2026-10-19] evidence | ReloadUI client-cache continuity

[Contract](../specs/reload-ui.md#bounded-retail-proof--2026-10-19) combines 64 unchanged library cases at `e23196863` with five binary cases at `79f52bb3f`. The original EditMode consumer fails before the cache-reread producer and retains its non-default file-backed layout afterward. Native reread timing/order and keyboard/mouse model persistence remain INFERRED and unasserted.

## [2026-10-19] evidence | ReloadUI bounded retail GREEN

[Contract](../specs/reload-ui.md#bounded-retail-proof--2026-10-19) records 64 library/App/socket/persistence and four startup/output-owner passes on `bbc3f5d7c`, historical assertion RED and unchanged original-CVar guards. [Lifecycle](systems/reload-ui.md) includes Blizzard’s `C_UI.Reload` route. Native teardown ordering and full Ellesmere acceptance remain separate.

## [2026-10-19] system | Deferred fresh-environment ReloadUI

[Reload lifecycle](systems/reload-ui.md) documents owner-serviced VM retirement, retained session state, SavedVariables readback and IPC boundaries. [Contract](../specs/reload-ui.md) separates behavioral RED from pending GREEN and unconfirmed native event order.

## [2026-10-19] proof | Wrath objective consumers

[Owning proof](../specs/wrath-quest-objectives.md#bounded-proof--2026-10-19) records original-body RED→GREEN, Wrath preservation, startup/fmt and zero-warning full-feature checking. It separately binds the reviewer-requested cache-resolver test rerun and excludes native input-model gaps and parent integration.

## [2026-10-19] source | Wrath supplied objective reads

[System notes](systems/lua-api.md#wrath-selected-quest-legacy-surface) link the Wrath-only snapshot adapter; [contract](../specs/wrath-quest-objectives.md) owns consumer RED, pending producer GREEN and native input-model exclusions. No vendor, lifecycle or shared capability-gate change.

## [2026-10-18] source | Wrath selected quest legacy surface

[System notes](systems/lua-api.md#wrath-selected-quest-legacy-surface) document selected rich-row adapters, shared prepared faction output and separate player daily fields. [Contract](../specs/wrath-quest-abandon.md) owns original-popup/selection RED→bounded GREEN, source-derived limits, master-classified Forever gaps and provisional server-response sequencing; no native or whole W1 completion claim.

## [2026-10-18] investigation | Original sizing and AsyncRequest proof

[Mouse sizing](investigations/mouse-sizing-capture.md) records missing native capture and spurious script-drag routing, reproduced through unchanged DamageMeter callbacks. [AsyncRequest contract](../specs/timer-callback-provenance.md#original-asyncrequest-correlation--bounded-retail-proof) records isolated original TOC loading, both timing modes and negative fixture controls. Native outside-release/scale policy and full startup remain excluded.

## [2026-10-19] source | Wrath legacy currency state

Added [model ownership](systems/lua-api.md#wrath-legacy-currency-display-state) and links to the [legacy currency](../specs/wrath-legacy-currency-tokenui.md) and [minimap/XML](../specs/wrath-minimap-xml-labels.md) contracts. Category display indices and independent watch enumeration do not delegate to modern currency state. Source documentation only; runtime proof remains separate.

## [2026-10-18] investigation | Ellesmere timer125 secure-hook targets

[Diagnosis](investigations/ellesmereui-forever.md#timer125-inherited-secure-hook-fanout--2026-10-18) links captured shared callback growth and real extracted-consumer RED. Target/key binding separates instance hooks from inherited/copied wrappers without rooting targets. [Bounded proof](../specs/hook-callback-origin.md#bounded-proof--2026-10-18) records compiled target/control GREEN and real-addon callback/Exec/draw progress. No addon, texture-cache or scheduling change; no full compatibility claim.

## [2026-10-18] ingest | Merged-lane documentation integration

Replaced stale texture structure/priority copies with owner links, linked CASC miss reuse to the [source-cache contract](../specs/texture-source-resolution-cache.md), and added the [Ellesmere follow-up](investigations/ellesmereui-forever.md#texture-lookup-and-startup-yielding-follow-up--2026-10-18) with Sources and See Also coverage. Source inspection only; no new runtime acceptance.

## [2026-10-18] ingest | GUI startup yielding

Added the [GUI startup contract](../specs/gui-startup-yield.md), synchronized [event-system coverage](systems/event-system.md#startup-event-sequence), and corrected the stale startup-order copy by linking its architecture owner. Source/test inspection only; no runtime acceptance claimed.

## [2026-10-18] system | Texture source resolution cache

[Source ownership and freshness](systems/texture-source-resolution-cache.md) links the [contract](../specs/texture-source-resolution-cache.md), calibrated directory-open fixture and cheap frame-load negative-cache requirement. Historical unconditional-negative behavior is replaced by stamp validation, not unconditional per-frame rescanning. GREEN/preservation pending; no real-addon readiness claim.

## [2026-10-18] correction | Timer diagnostic lifetime and association validity

Corrected [timer ownership](systems/lua-api.md#callback-timing-provenance) and [contract](../specs/timer-callback-provenance.md): `kv` associations avoid diagnostic roots under rilua's non-ephemeron collector. Added subprocess RED-first completed-callback/handle-cycle regression, isolated from the pre-existing container backing map's independent callback edge. Resolver regressions distinguish authoritative direct-callback source from explicit `<invalid-association>` diagnostics without changing invocation. Private `handoff/timer-provenance/fix-report.md` owns new revisions and receipts.

## [2026-10-18] source | Timer callback diagnostic provenance

Updated [timer system](systems/lua-api.md#callback-timing-provenance), [diagnostic contract](../specs/timer-callback-provenance.md) and Performance guidance. Original callback source is captured at registration, entries precede calls and returns add correlated IDs. [Bounded receipt](../specs/timer-callback-provenance.md#bounded-proof--2026-10-18) records observed RED→GREEN, 32 PASS per Retail/Forever profile, profile checks, import-warning cleanup and unchanged owning-source hashes after rebase; no full-startup/native/full-suite claim.

## [2026-10-17] investigation | Wrath video policy and decimal Slider root

[Existing startup investigation](investigations/wrath-startup-u-residuals.md#approved-legacy-video-state-and-decimal-slider-root) now links approved simulated gamma0/BaseMip0, original-consumer RED and the separate remainder-arithmetic exact-zero defect. Linked contracts own pending GREEN and profile/startup evidence; no native/display claim.

## [2026-10-17] evidence | Classic R20 health knowledge

[Investigation](investigations/classic-startup-producer-cascades.md#r20-approved-health-knowledge-producer) records the state-backed query and unchanged vendor initialization ordering. [Contract](../specs/should-know-unit-health.md) owns original-consumer/state GREEN and retained-versus-fresh rebase receipts; [baseline](../baselines/README.md#era--anniversary--current-baseline-2026-10-17) owns byte-exact startup reconciliation. Broader native/GUI/full-suite acceptance remains unproven.

## [2026-10-16] source | Retail 12.1.5.70448 isolated update

[Client profile update](systems/client-profiles.md#retail-70448-source-and-producer-update--october-16-2026) records exact installed/source identity, 4,026-file private cache, 12.1.5 public epoch, original-consumer RED roots and separately scoped shipped Retail GlobalStrings. Shared Retail cache and other profiles are preserved. Bounded post-rebase acceptance: startup `[]`; requested preservation265/265; epoch unit89/integration50; atlas/aura23; default check and formatting pass. Seven existing unused-helper warnings remain; native/all-profile/full-suite and 65 encrypted string rows remain outside this proof.

## Evidence | Namespace profile-gate handoff

[Owning matrix](../specs/startup-explicit-namespaces.md#proof-level) records measured post-rebase profile gates, the older Forever receipt, and disclosed pre-v4 Wrath roots. [Logging contract](../specs/mists-script-error-logging.md) records original-handler RED/GREEN on Mists/Era/Anniversary. Production edits stopped; independent verification and merge remain parent-owned.

## Investigation | Namespace exposure and secondary error reporting

Updated [classic startup cascades](investigations/classic-startup-producer-cascades.md#namespace-exposure-and-secondary-reporter-failures) with SSOT links for bounded namespace proof and modeled Mists logging. Original ScriptErrors source distinguishes missing C_Log from the VM's later-loop diagnostic-name defect. Post-rebase integrated gates remain separate.

## [2026-10-17] evidence | Quest lifecycle latest-base implementer gates

[Owning receipt](../baselines/quest-lifecycle.md#latest-base-integration-proof--2026-10-17) records rebuilt Retail82/Forever81, both clean startups and three exact B5 Retail preservation cases after rebase onto `275f9f09b`. Runtime/test trees match across the two documentation-separated build revisions. Independent verification/merge and broader/native acceptance remain separate.

## [2026-10-16] evidence | Approved batch bounded builds and original consumers

[Proof owner](../baselines/approved-batch-2026-10-16.md) records separately attributed Retail/Wrath RED/GREEN/preservation, clean Retail startup and unchanged failing Wrath inventory. [[simple-html]] documents shared structured layout and XML/pointer fixture boundaries. CheckButton numeric input is local; strings and shared boolean extraction remain unchanged. T4 original Wrath sound consumers and final verifier gates remain open.

## [2026-10-16] performance | Startup primitive redundancy

[Investigation](investigations/startup-primitive-redundancy.md) records Retail 42/42 shared before/after preservation, six additional after-only unit cases, passing check/formatting and three captures per seal. All six startups exit 0 `[]` with unchanged original CVars. Syncthing contention, large timing variance, sample loss and attribution limits prevent a speedup claim. SetText optimization stays deferred; no native/all-profile acceptance.

## [2026-10-16] evidence | Quest turn-in and charge selector bounded GREEN

[Quest owner](../specs/quest-turn-in-model.md#bounded-retailforever-acceptance--2026-10-16) and [charge owner](../specs/cooldown-restriction.md#bounded-retailptr-selector-acceptance--2026-10-16) accept saved source `70ebaee0e`: 57/57 profile cases (Retail 28, PTR 25, Forever 4), 29 logical tests, exact recipe names/seals/features and original-CVar guards. Separate Retail/PTR startups exit 0 `[]`; Forever exit 1, 10 unique/14 baseline-matched GamepadActionBars errors. Overall startup remains failed; no native/full-integration/current-HEAD or parent closure.

## [2026-10-16] evidence | Bounded Anniversary shared controls accepted

[Owning matrix and Anniversary receipt](../baselines/README.md#anniversary-shared-controls--2026-10-16) record39 exact recipe-name PASS, seven exits0, matching Anniversary library/component seals and unchanged original-CVar guards. Same39 logical behaviors as separately accepted Era/Mists; no startup/native/cache/current-HEAD/all-profile or parent closure.

## [2026-10-16] evidence | Wrath nil-field guard retirement accepted (bounded)

[Owning checkpoint](../specs/editbox-text-position-selection.md#wrath-nil-field-guard-retirement--accepted-bounded) accepts independently verified saved retirement proofs, including test-only XML reconciliation; profile and widget summaries now link that owner. Earlier pending entries below are historical. No native parity, clean full startup or whole-profile acceptance; unrelated Wrath startup Lua errors remain.

## [2026-10-16] verification | Wrath post-removal preservation and ordering (historical)

[Owning checkpoint](../specs/editbox-text-position-selection.md#wrath-nil-field-guard-retirement--accepted-bounded) records independently accepted saved preservation/control and non-replacing original-startup ordering evidence. At this checkpoint the all-green retirement gate remained unmet; test-only XML fixture reconciliation was in progress. No native parity or broader acceptance follows.

## [2026-10-16] verification | Wrath guard-retired module GREEN

[Owning checkpoint](../specs/editbox-text-position-selection.md#wrath-nil-field-guard-retirement--accepted-bounded) records an independently accepted post-removal 5/5 `wrath_scrolling_cursor` result at `e7a3f2109` with zero `cursorOffset` errors. Cursor-layout/XML-binding preservation and the separate ordering observation were pending at this checkpoint.

## [2026-10-16] source | Wrath nil-field guard retirement; acceptance pending (historical)

[Owning checkpoint](../specs/editbox-text-position-selection.md#wrath-nil-field-guard-retirement--accepted-bounded) records wrapper/module removal, independently verified guard-retained GREEN (5/5 tests), and pending post-removal proof plus the separate ordering observation. Earlier guard-retained entries remain historical; no broader acceptance follows.

## [2026-10-16] source | Simulator selected quest turn-in producer

[Quest implementation notes](systems/lua-api.md#simulator-selected-quest-turn-in) link the separately approved contract and integrated producer after shared Retail behavioral RED. Historical producer checkpoint: GREEN was pending; [saved bounded acceptance](../specs/quest-turn-in-model.md#bounded-retailforever-acceptance--2026-10-16) now supersedes that gate. Broader/native acceptance remains open; earlier offer/watch/abandon receipts remain separate.

## [2026-10-16] evidence | ItemDisplay combined bounded acceptance

[Owner SSOT](../specs/ui-widget-item-display.md#bounded-combined-retailptr-acceptance--2026-10-16) owns separately attributed bounded Retail/PTR behavior acceptance, separate startup/CVar evidence and accepted saved default Retail check/whole-workspace formatting. Historical checkpoints and broader exclusions remain; no PTR/all-profile type-check, full-integration or parent completion.

## [2026-10-16] evidence | Bounded Mists shared controls accepted

[Widget checkpoint](systems/widget-system.md#clean-room-control-and-anchor-follow-ups--2026-10-15) links the owning Mists proof matrix, retained diagnostics and separate source scopes. [Era](../baselines/README.md#era-shared-controls--2026-10-16) and [Anniversary](../baselines/README.md#anniversary-shared-controls--2026-10-16) now have separate bounded receipts; broader acceptance remains open.

## [2026-10-16] documentation | ItemDisplay passive supplied-state checkpoint

[Manager checkpoint](systems/ui-widget-manager-state.md#itemdisplay-passive-supplied-state-checkpoint--2026-10-16) links passive records/storage/feed/exports and the owning unverified contract. Historical selector RED and unexecuted populated fixtures remain separate.

## [2026-10-16] evidence | ItemDisplay historical Retail selector RED

[Manager checkpoint](systems/ui-widget-manager-state.md#itemdisplay-historical-selector-red--2026-10-16) links independently reconciled historical RED and reached/unreached boundaries. Test/library revisions stay separate; broader acceptance remains open.

## [2026-10-16] documentation | Access-restriction profile proof

[Owning proof matrix](../specs/script-object-access-restrictions.md#bounded-profile-proof--2026-10-16) separates accepted saved mask/application evidence, separate capability proof, source-only bundle scope and live/GUI limits; [existing Forever investigation](investigations/ellesmereui-forever.md#aura-container-dependency-audit) links the historical boundary.

## [2026-10-16] evidence | Path Hide and Retail access restrictions

[Path owner](../specs/path-control-point.md#known-gaps-current-cycle) records independent hidden-subtree restoration proof; [access owner](../specs/script-object-access-restrictions.md#bounded-profile-proof--2026-10-16) records existing Retail mask and cached-consumer execution. Forever, startup and broader profile acceptance remain separate.

## [2026-10-16] evidence | IconTextAndCurrencies combined bounded acceptance

[Owner receipt](../specs/ui-widget-icon-text-and-currencies.md#bounded-combined-retailptr-acceptance--2026-10-16) owns combined behavior acceptance, separate startup evidence, CVar-preservation limits and separate source-check proof; broader acceptance stays separate.

## [2026-10-16] evidence | Supplied IconTextAndBackground

[Manager checkpoint](systems/ui-widget-manager-state.md#icontextandbackground-producer-source--2026-10-16) links independently accepted normal Retail/PTR supplied-record execution: ten cases per profile, the same ten logical cases, and separate isolated clean startups. Formatter/default type checking and historical REDs retain their own attribution. Only this supplied-record slice is complete; whole-integration, native/catalog/assets/projected-effect activation and full-parent acceptance remain open.

## [2026-10-16] evidence | Additional bounded profile controls

[Widget-system checkpoint](systems/widget-system.md#clean-room-control-and-anchor-follow-ups--2026-10-15) links separate saved PTR/Forever control receipts; [DoubleIcon owner](../specs/ui-widget-double-icon-and-text.md#bounded-ptr-preservation--2026-10-16) records additional PTR coverage. Reconciled stale Wrath cache/consumer wording against its existing owner; startup, native and all-profile gates remain separate.

## [2026-10-16] evidence | Wrath publication; original startup cursor gap

[Profile owner](../specs/client-profiles.md#actual-wrath-publication--2026-10-16) records accepted full-build/runtime publication and preservation. [Consumer owner](../specs/editbox-text-position-selection.md#wrath-original-scrolling-consumer--2026-10-16) records three isolated PASS cases and the original startup nil-cursor gap; guard and check gates remain open.

## [2026-10-16] documentation | Separate pinned Wrath acquisition route

[Wrath acquisition](../updating-blizzard-ui-to-a-new-patch.md#wrath-separate-pinned-source-route) uses its separate pinned source. [Actual publication](../specs/client-profiles.md#actual-wrath-publication--2026-10-16) supersedes the earlier pending runtime gate; [consumer acceptance](../specs/editbox-text-position-selection.md#wrath-original-scrolling-consumer--2026-10-16) remains open, guard retained.

## Evidence | Fullsuite39 bounded saved-runtime acceptance

[ScrollFrame fixture](../specs/scrollframe-script-bindings.md#library-fixture-reconciliation), [9.1.0 reconciliation](../specs/patch-9-1-0-publication-sweep.md#current-widget-query-reconciliation--2026-10-15) and [shared receipt](investigations/test-suite-performance.md#saved-fullsuite39-bounded-runtime) record independently accepted saved source `655f0698b`: three unique logical cases PASS/exit0; seven scroll assertions and exact remaining 48-gap equality reached; unchanged-budget phase diagnostic counts once despite parent/child duplicate prints. Saved Retail build 18m54s, zero compiler-message records, five seals. Fullsuite39 remains historical FAIL; no original-cause/fix/improvement, matched-conditions, all-profile/native/current-HEAD proof. Earlier source-only log facts remain historical.

## [2026-10-15] docs | Inline cursor argument binding checkpoint

Updated [XML binding inventory](../xml-template-system.md#scriptbodyxml-three-handler-forms), [widget presentation](../widget-system.md#editbox-logical-and-presented-state), existing widget matrix and index after `03769bb00`. Simulator helper binds local `x, y, w, h` while preserving varargs; no vendor patch. [EditBox owner](../specs/editbox-text-position-selection.md#saved-retail-execution--2026-10-15) retains exact cached observer/process evidence and prior bounded saved proof. Binding fix/regressions and `d374c9520` scroll-fixture repair remain UNCOMPILED/UNEXECUTED; clean-consumer acceptance open. Docs only; no code/tests/build/check/runtime/commit/delegation.

## [2026-10-15] docs | Saved C2/C7 execution pending independent acceptance

Updated [EditBox owner](../specs/editbox-text-position-selection.md#saved-retail-execution--2026-10-15), [C7 owner](../specs/button-active-font-state.md#saved-retail-execution--2026-10-15), linked widget/event/render inventories and index from supplied `3a530` results. Build/seals independently verified; runtime audit5768 pending. Historical failures retained; stderr errors, scroll-fixture failure, consumer capacity HOLD and remaining gates prevent broader acceptance. Docs only; no code/tests/build/check/commit/delegation.

## [2026-10-15] docs | Bounded saved Wrath checkpoint

Updated [shared receipt](../specs/editbox-text-position-selection.md#saved-bounded-wrath-checkpoint), C1/C3/L1/C8 owners, C7 setup boundary and widget/index links from supplied `39d38` results. Runtime audit5795 pending; build/hash recovery qualification retained. `c4020794b` removes obsolete Classic byte-limit override only, UNCOMPILED/no GREEN; other Classic profiles pending. Genuine Wrath consumer unexecuted/cache empty, guard STAYS. Prior Retail proofs retained; no entire criterion or parent closure. Docs only; no code/tests/build/check/runtime/commit/delegation/PLAN changes.

## [2026-10-15] docs | C2 retained Buffer and failed integration reconciliation

Updated existing [EditBox owner](../specs/editbox-text-position-selection.md#cursor-geometry-follow-up), widget/event/rendering architecture, wiki inventories and index after `91813b0e3`. Reconciles prior `7466` raw/stripped snapshot phrasing with the opaque public Default cache, retained full-content Buffer and same-buffer Editor/glyph use; logical `Frame.text_stripped` remains separate. Actual c8 integration failed with seven E0451 errors in existing Frame FRU callers before tests; `000629293` fixes visibility, but follow-up remains uncompiled. The error fixture now uses an XML intrinsic precall rather than the ignored SetScript binding argument in `5109`; it and the authored CENTER/BOTTOM overflow oracle remain unexecuted. Changed-input emission/idle suppression is source behavior, not an explicit tuple-only requirement or native count claim. Historical receipts unchanged. Docs only; no code/tests/build/check/commit/delegation.

## [2026-10-15] docs | C2 dirty-flush presentation source audit

Updated existing [widget matrix](systems/widget-system.md#clean-room-control-and-anchor-follow-ups--2026-10-15), [event inventory](systems/event-system.md), [owning EditBox contract](../specs/editbox-text-position-selection.md#cursor-geometry-follow-up), and widget/event/rendering architecture for `c8d79f3bf`: early-tick/pre-key flush, synchronous logical/OnTextSet/OnChar state, pending-origin coalescing, cached typed inputs and full-content shaped presentation consumed by rendering. No C2 compilation/runtime GREEN; historical RED/native limits and original-consumer Wrath guard remain. Explicit LEFT/TOP fixture is not default/native policy proof. C9 saved792 three PASS stays bounded; C7 corrected oracle remains uncompiled after fa9 safety abort. No new page/index entry needed. Docs only; no code/tests/builds/commits/delegation or reconstructed sources.

## [2026-10-15] docs | Clean-room controls and bounded DoubleIcon acceptance

[Owning DoubleIcon matrix](../specs/ui-widget-double-icon-and-text.md#bounded-retail-producer-acceptance--2026-10-15) and manager/index now record saved `5dfa94330` Retail nine unique PASS/exit0 with independent build/seal/runtime reconciliation, actual cached lifecycle and secret selectors. Historical REDs remain intact; remaining profile preservation, format/check, ordinary startup and full-parent gates stay open. [Widget matrix](systems/widget-system.md#clean-room-control-and-anchor-follow-ups--2026-10-15) links separate control statuses. [C3 owner](../specs/editbox-text-position-selection.md#tests-asserting-this-spec) now records saved Retail source `3fa90ab7b`: four unique PASS/exit0, all assertions reached, independent saved audit PASS. Historical three valid REDs and wrong empty-highlight oracle remain separate; Wrath/shared acceptance stays open. No C2/XML-regression, broader startup/check/native or parent-goal credit. Docs only; no tests/builds/checks, code/vendor/PLAN edits, commits or delegated work. No reconstructed sources consulted.

## [2026-10-15] source | DoubleIconAndText producer remains unexecuted

[Manager checkpoint](systems/ui-widget-manager-state.md#doubleiconandtext-producer-source-after-populated-red--2026-10-15) separates `c3096cd6b` getter/registration source inventory from source1571253e9 Retail RED: nine unique cases, one unknown-ID control PASS/eight FAIL, exit101; cached consumer loading unreached. Producer UNCOMPILED/UNEXECUTED; independent saved-runtime reconciliation confirms exact identities, full streams and build/seal receipts. Behavior and full-parent acceptance remain open.

## [2026-10-15] docs | Bounded QUEST-SOURCE gates accepted

[Central gate receipt](../baselines/README.md#quest-source-check-and-startup-gates--2026-10-15) links independent saved default-check/source87 and sealed normal-startup/sourcea56 audits; source87 is docs-only relative to a56 Rust. Bounded quest-source check/startup gates close alongside existing a56 fmt PASS. Later4cb/52b DoubleIcon passive/test code is not covered by these check/startup/fmt proofs and awaits a new RED build. No whole-current-HEAD startup, native/full-addon/render/full-parent claim. Forever43/source53cf and Retail31/sourcea56 remain separately accepted; historical aborts/REDs and Gamepad10/14 unchanged, not rerun. Six allowed docs only; no code/build/tests/delegation/commit or baseline JSON change. Earlier log entries retain their historical pending status.

## [2026-10-15] docs | Independent Retail quest preservation recorded

[Central Retail receipt](../baselines/README.md#retail-quest-preservation--2026-10-15) records sourcea56 retry1 successful guarded default-Retail12m13s integration build/seal and independent build/runtime PASS. Actual31 unique PASS exit0: confirmation5 + verbs13 + gossip13; saved harness16.50s, worker16.534s/CPU4.132s/peak65.9M, stdout2596/stderr19858 bytes. [Prompt contract](../specs/quest-accept-confirmation.md#current-retail-preservation--2026-10-15) accepts current pending-snapshot preservation at real synchronous listeners; coherence contract/API/index reconciled. Original Forever43/source53cf and first204301Z host-PSI guard SIGTERM abort remain separate; latter has no compiler/test verdict. Current a56 format PASS/exit0/empty output; default check/startup pending, old Gamepad10/14 unchanged. DoubleIcon selector unrun; no C_UIWidgetManager, broad/native/full-parent closure. Docs only; no code/build/test/delegation/commit or baseline JSON change.

## [2026-10-15] docs | Public offer bounded Forever GREEN recorded

[Central receipt](../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15) records main-observed source53cf24ab0 Forever43/43 PASS exit0: enrichment3 + existing1 + original1 + verbs13 + gossip13 + watch membership8 + projection4; harness32.69s, full stdout4027/stderr30164 bytes, no errors. No-run0.98s reused fresh artifacts; UnitRole warning retained and independent build/seal report linked. [Contract](../specs/quest-offer-rich-log-coherence.md) marks five requirements complete only for executed snapshot, metadata/reward preservation, cancellation/isolation/repeat and explicit-watch boundaries; simulator80002→37/customNone is not native metadata. API inventory/index reconciled; d595/f94 historical controls retained. Independent saved-runtime reconciliation PASS confirms43 unique identities and full streams; Retail confirmation/default check/startup remain pending. Old Gamepad10/14 unchanged, not rerun. Docs only; no producer/evidence changes, builds/tests, delegation or commit.

## [2026-10-15] docs | Public offer producer and baseline reconciled

[Central receipt](../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15) now separates independently audited d595 baseline3 executed/1 control PASS/2 missing-rich-row FAIL exit101 from original f94 RED/13 controls and E0603 fixture failure. [API inventory](systems/lua-api.md#public-offer-rich-log-state-split) explains producer `ccd9e2d01` selection snapshots/publication, links contract SSOT and records `8802fa400`'s fourth UNEXECUTED preservation control. Index reconciled; current GREEN/default/Retail confirmation/startup unverified. Docs only; no new execution, baseline JSON change or native/full-parent acceptance.

## [2026-10-15] docs | Public offer enrichment decision reconciled

[API inventory](systems/lua-api.md#public-offer-rich-log-state-split), [central receipt](../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15) and index now reflect the answered enrichment request and link the [owning policy](../specs/quest-offer-rich-log-coherence.md). Source `edf7dcec6` has three authored UNEXECUTED tests; guarded baseline compilation running, no runtime verdict or production fix. Historical final-coherence RED, 13 passing controls and first compile failure retained; no new execution or broader acceptance.

## [2026-10-15] evidence | Slider and repaired EditMode focused execution

[Slider owner](../specs/slider-bound-thumb-layout.md#tests-asserting-this-spec) and [EditMode follow-up](investigations/editmode-layout.md#focused-repaired-fixture-execution--2026-10-15) record saved sourcefb4b31b8f bounded Retail library execution. Independent saved-runtime reconciliation PASS; historical failures, admission/rejection coverage and broader acceptance remain open.

## [2026-10-15] evidence | Watch membership bounded model execution

[Current receipt](../baselines/README.md#current-watch-membership-model-execution--2026-10-15) owns sourcef91 build/seals, 39 bounded model PASS and inventory8427 discovery only. [API inventory](systems/lua-api.md#forever-supplied-quest-difficulty) links contract and header-fixture limits. Independent saved model-runtime reconciliation PASS; actual normal original/header bounded GREEN; independent saved normal-runtime reconciliation PASS. Fresh startup FAIL10/14 exit1; baseline bytes unchanged. Central receipt owns stream-only checker correction and consumer limits. Source27 host-PSI abort, UnitRole warning and source40a/source704 historical results retained; baseline JSON unchanged, broader acceptance open.

## [2026-10-15] evidence | Watch projection and talent fixture executed

[Receipt owner](../baselines/README.md#current-watchtalent-execution--2026-10-15) records40a's28 targeted passes, proper test-path CVar isolation, positive normal watch/global-count/voice probe and exact startup10/14 FAIL. Previous12/16 retained. Separate real add/remove/type/event RED is not hidden by query-only coverage; Gamepad/native/profile/full-parent gaps remain. Independent saved reconciliation pending.

## [2026-10-15] evidence | Provider and quest execution captured

[Receipt owner](../baselines/README.md#current-providerquest-execution--2026-10-15) records source704's six new regression passes, two reproduced older control failures, four normal positive probes and exact startup12/16 FAIL baseline copy. Prior22/26 retained; explicit missing rich quest80002 remains a new state-boundary diagnostic. Independent saved-runtime reconciliation pending; no clean/native/profile/full-parent acceptance.

## [2026-10-15] source | Forever quest difficulty lookup

[API inventory](systems/lua-api.md#forever-supplied-quest-difficulty) links `70459ec5a`'s supplied-row query and owning contract. Original sealed runtime reproduced four known-row nil mismatches and the unchanged Camelot prefix failure; process0 did not mean behavioral success. Source/readability audit passed at that checkpoint; later [source40a execution](../baselines/README.md#current-watchtalent-execution--2026-10-15) separately records getter/projection passes and startup FAIL. No native or clean-startup acceptance.

## [2026-10-15] source | Provider and experience enum follow-up

[Owning finite contract](../specs/forever-finite-constants.md#provider-and-experience-enums--source-checkpoint-2026-10-15) records the source-published enum fix after fresh raw-namespace Lua RED. Three Rust regressions authored; new compilation/execution pending. Existing import/event PASS and failing startup retain their earlier source scope; no getter/provider/preset model or vendor changes.

## [2026-10-15] evidence | Current Forever import/event execution reconciled

[Central receipt](../baselines/README.md#current-importevents-execution--2026-10-15) owns runtime-code c2bf/build57 attribution, bounded saved execution, inventories and failing startup. Historical source136 model/GPU/backend evidence stays separate. Independent bounded reconciliation PASS; startup remains FAIL, enum-provider/experience candidate unintegrated/unexecuted and gamepad root failures open. Documentation only; baseline JSON remains main-owned.

## [2026-10-15] evidence | v0.1.33 outcome refreshed

[Release checkpoint](investigations/windows-port-build.md#release-v0133-outcome--verified-2026-10-15) records completed failure, two successful Linux jobs, four failed Windows/macOS jobs and skipped publication. Public Release-by-tag API remains 404; tag exists. Docker failed separately. This is observed historical-tag status, not current-source release acceptance; nothing published or rewritten.

## [2026-10-15] evidence | Redacted stderr metadata reconciliation

[Packet correction](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/pass2-five-models-2026-10-12/README.md#retained-stderr-metadata-correction--2026-10-15) preserves the source stderr hash/size separately from retained integrity. Three identity substitutions explain the pre-existing mismatch; payload/original bytes and runtime outcomes are unchanged. Independent static correction verification PASS at `ba38287ab`: 132/132 retained entries and the exact source-to-retained transformation; the portability audit retains its original 443/444 historical result.

## [2026-10-15] research | Screenshot encoding and resolution

[Primary-source guidance](reference/screenshot-fidelity.md) records W3C PNG, Google's separate WebP encoder/transparent-RGB caveat, and OpenAI's model-dependent image preprocessing. Original-resolution evidence and separate defect crops are recommendations, not runtime changes or proof of viewer delivery. Existing screenshot defaults and acceptance scopes remain unchanged.

## [2026-10-15] evidence | Portable filename adoption verified

[Windows investigation](investigations/windows-port-build.md#evidence-filename-portability--2026-10-15) records independent static PASS for `87499d15e`: 115 renames, 114 identical payloads, 121 exact edits and 117/117 applicable manifest links. One unchanged historical stderr retention mismatch remains; native Windows checkout and long-path proof stay open.

## [2026-10-15] evidence | Saved Slider render-list proof

[Owning Slider contract](../specs/slider-bound-thumb-layout.md#tests-asserting-this-spec) now records the already-executed source136 query-free CPU render-list regression: 1/1 PASS, separately verified against full saved output and artifact metadata. No rerun; non-unit scale, GPU, native and current-tree acceptance remain open.

## [2026-10-15] docs | Scoped proof reconciliation

Updated [owning contracts/index](index.md) from independent [central receipts](../baselines/README.md#verified-scoped-receipts--2026-10-15): runtime source136 only; import012/events c2bf compilation in progress, new execution gates NOT GREEN. Post-enum startup remains FAIL; prior module controls are not new-binding acceptance. This checkpoint updates documentation and the captured baseline; unrelated subtext edits remain excluded.

## [2026-10-15] docs | Forever import binding checkpoint

Updated [owning module spec](../specs/addon-module-imports.md#binding-checkpoint--2026-10-15) and [wiki SSOT](systems/addon-module-imports.md#forever-import-binding--2026-10-15): actual136 completed Utility/missing-import RED, existing backend PASS, implemented-source integration/run pending and authored tests NOT GREEN. Reused policy is simulator compatibility, not native parity. Separate model/startup evidence retained without binding credit. Docs only; no source/tests/data/baseline JSON, runtime, commits or delegation.

## [2026-10-15] docs | Pending Forever70374 gamepad enums

Updated [existing owning spec](../specs/forever-edit-mode-enums.md#pending-70374-gamepad-candidate--2026-10-15) and [profile link](systems/client-profiles.md#forever-gamepad-edit-mode--pending-2026-10-15) from private `candidate.patch`/`REPORT.md`: native-vendor values, actual sealed-binary RED and authored consumer regression remain distinct. Candidate integration, focused GREEN and new-binary startup gate pending; corrected failing baseline/counts unchanged. Docs only; no source/tests/data/subtext-spec edits, builds/runs, commits or delegation.

## [2026-10-15] docs | Corrected Forever70374 acquisition and failing baseline

[Selected-build checkpoint](../updating-blizzard-ui-to-a-new-patch.md#current-selected-target--october-15-2026) links corrected-enUS sync, exact-root validation and the [actual failing baseline](../baselines/README.md#forever-lua-errors). [Proof matrix](../specs/casc-loading.md#locale-checkpoint--october-15-2026) separates implemented source/compiled binaries from pending full Rust tests and independent runtime verification. Historical identities retained; no clean-startup/native/all-profile/encrypted-content acceptance. Docs-only receipt update; no runtime commands.

## [2026-10-15] docs | Combined feedback GPU receipt

Updated only rendering, texture-atlas, widget-system, index and this log for `5ae7fb14e`, `2fc87822e`, `7c3ce5a24` and callback-proof `623294944`. [Receipt owner](../rendering-pipeline.md#combined-feedback-gpu-receipt--2026-10-15) records the new `feedback-70374-forever-bins-retry1-20261015T090035328607Z/feedback-combined-green` capture/result/pixel inspection: blue tail/reference, 432 magenta pixels (18×24), texture128 → 128, solid0.5 → 188, green final-assertion marker, no exec-Lua errors. Independent saved-capture verification PASS; existing startup errors, historical RED and broader gates retained. No clean startup, native parity or full-test GREEN claim; profile/acquisition docs and other dirty files untouched by this update.

## [2026-10-15] docs | Bounded rendering repairs and Forever target

Updated [rendering](../rendering-pipeline.md#geometry-repair-checkpoint--2026-10-15), [atlas](systems/texture-atlas.md#rotated-tiled-edge-prefix--2026-10-15) and [widget](systems/widget-system.md#bound-slider-thumb-layout--2026-10-15) checkpoints after `5ae7fb14e`, `2fc87822e` and shader readback tests `e7f303dcd`. Pre-fix GPU RED remains distinct from pending integrated/GPU GREEN and separate reported PNG/default-check/native-capture PASS. [Patch guide](../updating-blizzard-ui-to-a-new-patch.md#current-selected-target--october-15-2026) now separates selected70374/product receipt/Gethe match from historical69977 and pending acquisition/baseline work. Specs and source untouched; no new runtime proof.

## [2026-10-15] evidence | TextColumnRow bounded Retail proof

[Manager checkpoint](systems/ui-widget-manager-state.md#textcolumnrow-bounded-retail-proof--2026-10-15) links the owning capability matrix: independent Retail eight producer cases plus nine separate controls PASS; guard failed before monitoring, external warning and historical failures retained. PTR/default-check/startup/owning/native/render/full-parent gaps remain open; frozen packets unchanged.

## [2026-10-14] evidence | Spacer bounded producer checkpoint

[Current manager checkpoint](systems/ui-widget-manager-state.md#spacer-bounded-producer-checkpoint--2026-10-14) links the owning ledger; historical failures preserved and remaining acceptance kept open.

## [2026-10-14] source | Spacer passive input and authored tests

[Spacer contract](../specs/ui-widget-spacer.md) now linked from manager documentation and index; no populated behavior or getter acceptance claimed.

## [2026-10-14] docs | TextureAndTextRow public TEXT packet

[Row publication ledger](../specs/texture-and-text-row.md#known-gaps-current-cycle) records committed publication and separate bounded candidate/canonical integrity/privacy/navigation PASS. Existing behavior gates and historical entries preserved; no new runtime or broader acceptance.

## [2026-10-14] evidence | TextureAndTextRow bounded Retail checkpoint

[Current manager checkpoint](systems/ui-widget-manager-state.md#textureandtextrow-current-bounded-checkpoint--2026-10-14) adds independent source/saved Retail evidence and pending gates while retaining the historical passive checkpoint.

## [2026-10-14] evidence | Final983f02 suite FAIL

[Acceptance matrix](investigations/fullsuite-983f02-2026-10-14.md) preserves the terminal three-step failure: integration2, prefork6, library2. Alpha policy/eight resolved rows, numeric curve ordering and sourcedzone372610 repair independently pass49 current Retail cases;5505 older records/all27525 field values preserved. Original fixtures unchanged; startup diagnostics, native/other-profile/currentbroad gaps retained. No historical PASS substitution.

## [2026-10-14] evidence | Seven-profile bounded runtime matrix

[Owning matrix](../specs/store-product-group-shape.md#seven-profile-saved-runtime-matrix--2026-10-14) records item4 and vehicle5 PASS on seven profiles at named compiled revisions, plus three-profile Store/bag and two-profile selected-unit preservation. Mists authentication remains PARTIAL; cleanup diagnostics, native/render and full-parent gaps remain open. [Separate495-text packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/item-display-profile-preservation-2026-10-14/README.md) retains complete text after ordered privacy replacements and independent private-copy PASS; post-commit gate342b64c independently passes495/495 pairs and497/497 tracked files, links and bounded decoded privacy. Packet CLOSED; Git/stat reuse only. Universal privacy/unlinkability and Mists numerical pre-copy association remain unproved. Closed historical packet unchanged.

## [2026-10-14] evidence | Public historical Store/macro packet

[Store owner](../specs/store-product-group-shape.md#current-bounded-retail-receipt--2026-10-14) and [macro owner](../specs/macro-vehicle-ui-conditions.md#current-bounded-runtime-follow-up--2026-10-14) link the [public packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/store-macro-20261014/README.md). Accepted copy/privacy only; recorded revision scopes and historical failures retained. Current item/display/PTR/UI, native/render and full-parent acceptance excluded.

## [2026-10-14] source | Featured Store display metadata

[Existing Store investigation](investigations/store-secure-pool-constructors.md#featured-display-metadata--source-checkpoint-2026-10-14) links the [owning source checkpoint](../specs/store-product-group-shape.md#featured-display-metadata--source-checkpoint-2026-10-14): `bf1b61f10` adds only legacy featured-record `displayType=0` after shared `e472` normal Mists447 numeric-display RED, CLI1. Explicit regular-group policy avoids observed nil-equality; no native enum aliases/value claims. Independent bf1 full-stream runtime gate passes Store2 unique/item4/corrected bag1 and public lifecycle; diagnostics retired at bc5 with current-profile preservation pending; prior query PASS/UI FAIL and historical Retail Show PASS remain old-source evidence.

## [2026-10-14] source | Item producer and Store selection observation

[Item producer checkpoint](systems/lua-api.md#supplied-item-cooldowns--producer-checkpoint-2026-10-14) links owning RED/GREEN limits. [Store selection checkpoint](investigations/store-secure-pool-constructors.md#temporary-store-selection-trace--source-checkpoint-2026-10-14) links opt-in diagnostic limits; no callback/root proof.

## [2026-10-14] evidence | Immediate-EOF symbolization control

[Existing performance investigation](investigations/test-suite-performance.md#separate-immediate-eof-symbolization-control--2026-10-14) records the sibling deadline failure. Exact input/metadata reused; no address response, independent delivery timing or causal performance conclusion.

## [2026-10-14] source | Supplied item cooldown passive input

[API inventory](systems/lua-api.md#supplied-item-cooldowns--passive-input-checkpoint) links the [unchecked contract](../specs/item-cooldowns.md) at `e4caa4899`. Four tests are authored; constant-getter mismatches remain predictions until the running compilation and runtime RED are inspected.

## [2026-10-14] evidence | Bounded public Retail Store receipt

[Existing Store investigation](investigations/store-secure-pool-constructors.md#current-bounded-retail-receipt--2026-10-14) links [owning receipt status](../specs/store-product-group-shape.md#current-bounded-retail-receipt--2026-10-14): independent recorded Retail PASS at `a6b572732`, normal public Show and nonvacuous visible card bounds; startup workarounds retained. Mists query PASS/UI FAIL separate; PTR pending; no native/render/parent acceptance.

## [2026-10-14] source | Macro vehicle producer checkpoint

[Existing investigation](investigations/patch-3-3-0-api-audit.md#macro-vehicle-producer-source-checkpoint--2026-10-14) records five-line source `a6b572732`, preproducer RED5 (1 PASS/4 FAIL; later three rows unreached), and observed compilation separately from pending independent authentication/runtime proof. Owning contract unchanged; no runtime/native acceptance or new exclusions.

## [2026-10-14] source | Profile-specific Store group query

[Store checkpoint](investigations/store-secure-pool-constructors.md#store-group-shape--source-checkpoint-2026-10-14) links the [owning contract/status](../specs/store-product-group-shape.md). Modeled getter reads existing Lua backing; only Mists projects IDs. Runtime/Rust/native/UI acceptance remains open.

## [2026-10-14] evidence | Current original Retail four-case bounded proof

[Prefork status](systems/prefork-test-harness.md#current-original-retail-four-case-checkpoint-bounded) links the owning combined4 checkpoint; historical original4 remains separate. Broader acceptance remains open.

## [2026-10-13] runtime | CreateTexture bounded runtime status

[Owning status](../specs/texture-draw-layer-validation.md#current-bounded-runtime-status) records 10 Retail/PTR outcomes, two separate startups and OLD480 Mists observation; warnings and soft-high crossing retained. Public retention and broader acceptance remain open.

## [2026-10-13] source | CreateTexture draw-layer validation

[Widget checkpoint](systems/widget-system.md#createtexture-draw-layer-source-checkpoint--2026-10-13) links the [owning contract/status](../specs/texture-draw-layer-validation.md). Retail/PTR preconstructor validation is source-only; shared preproducer normal-Lua RED and pending Rust/GREEN remain separate. VectorGraphics and earlier profiles are source-preserved, not freshly executed.

## [2026-10-13] evidence | Region alpha numeric runtime

[Owning contract](../specs/region-alpha-numeric-range.md) records 10 Retail/PTR outcomes, two separate startups and OLD480 legacy observation. Bounded public retention is verified; full-parent acceptance remains open.

## [2026-10-13] source | Crafted-item quality producer

[Crafting inventory](systems/crafting-reagents.md#crafted-item-quality-source-checkpoint--2026-10-13) links the owning contract and evidence. Item inputs stay separate from recipe pairs; producer GREEN and native/render/original-panel proof remain unverified at this checkpoint.

## [2026-10-13] runtime | Bullet / dressability supplied-model proof

[Host-record matrix](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/bullet-dress-host-records-2026-10-13/README.md): bounded Retail/PTR runtime, preservation, startup and check/format gates; historical failures retained. Public-copy and retained-gate copy checks pass; parent/native/render acceptance open.

## [2026-10-13] source | Supplied dressability predicate after reached RED

[Existing API inventory](systems/lua-api.md#supplied-item-dressability--producer-checkpoint) links the [owning C API contract](../specs/item-dressability.md). Explicit boolean projection and original-secret validation follow actual Retail/PTR supplied-data/whole PlayerChoice RED. GREEN/earlier-profile/native/render/full-parent acceptance pending.

## [2026-10-13] source | BulletTextList getter after reached RED

[Widget producer checkpoint](systems/ui-widget-manager-state.md#bullettextlist-producer-checkpoint--2026-10-13) links the [owning contract](../specs/ui-widget-bullet-text-list.md). Fresh fifteen-field snapshots follow actual supplied-record/callback/cached-consumer RED; fixture defect preserved separately. GREEN/native/render/full-parent pending.

## [2026-10-13] source | BulletTextList passive input

[Widget inventory](systems/ui-widget-manager-state.md#bullettextlist-input-only-checkpoint--2026-10-13) links the [owning contract](../specs/ui-widget-bullet-text-list.md). Fifteen-field type10 backing/feed and authored snapshot/security/real-cache tests leave getter and supplied-record/consumer acceptance pending; native/render/full-parent unproved.

## [2026-10-13] source | Supplied item dressability input

[Existing API inventory](systems/lua-api.md#supplied-item-dressability--input-checkpoint) links the [owning C API contract](../specs/item-dressability.md). Passive boolean storage and authored whole cached PlayerChoice/input tests leave predicate and supplied-record/consumer RED pending; native/render/full-parent unproved.

## [2026-10-13] evidence | Texture XML bounded Mists acceptance

[Owning contract](../specs/xml-self-relative-key.md#known-gaps-current-cycle) and [current evidence](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/xml-self-relative-key-2026-10-13/README.md) separate accepted focused/startup/anchor/named-prefork gates from initial77-copy PASS and the corrected follow-up42 metadata-reuse frontier; historical process/metadata FAILs remain. Store fixture mismatches retain real FAILs and unproved target/card bounds; native/render/first-writer/full-parent gaps remain.

## [2026-10-13] source | Texture XML published self-key producer

[Existing XML inventory](systems/xml-template-system.md#texture-xml-self-key-source-checkpoint--2026-10-13) and [Mists investigation](investigations/mists-cast-startup-visibility.md#texture-xml-self-key-producer-checkpoint--2026-10-13) link the [owning policy](../specs/xml-self-relative-key.md). Source `480b9f934` follows genuine Mists RED; GREEN/startup/prefork pending. Historical source844 cast PASS after0.55 and normal self-anchor FAIL remain separate; no native parity or anonymous baseline-frame attribution.

## [2026-10-13] evidence | Calendar day-record bounded acceptance

[Calendar inventory](investigations/patch-8-1-0-api-audit.md#calendar-day-records--input-only-checkpoint-2026-10-13) preserves historical source/RED checkpoints. [Owning acceptance SSOT](../specs/calendar-day-event-records.md#current-bounded-acceptance--2026-10-13) owns current independent Retail/PTR gates and bounded publication retention PASS; [coverage](reference/coverage-matrix.md) retains native/lifecycle/full-parent gaps.

## [2026-10-13] docs | SpellDisplay and removal current bounded gate

[Current owner](../specs/ui-widget-spell-display.md) links [runtime gate](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ui-widget-spell-display-2026-10-13/README.md#current-bounded-runtime-gate--2026-10-13): independent Retail PASS; PTR independent PASS; selected retention PASS. Historical RED/partial and 741-record erratum preserved; Classic/native/world-loot/render/full-parent unproved.

## [2026-10-13] docs | Frame cleanup source checkpoint after retained failures

Linked [event inventory](systems/event-system.md#state-based-removal-source-checkpoint--2026-10-13), widget inventory and coverage to [current owner](../specs/frame-event-removal.md#current-source-checkpoint--2026-10-13): selected state-based cleanup, strict registration, retained sealed `38ec` fixture and consumer failures, source repair `621649e56`, post-fix execution pending. Historical checkpoint anchors preserved; no native parity or new preservation/consumer PASS. Private documentation stage only.

## [2026-10-13] docs | Bounded evidence owners and SpellDisplay input inventory

[TextWithState packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ui-widget-text-with-state-2026-10-13/README.md#bounded-saved-green) and [voice contract](../specs/voice-speak-for-me-active-input.md) own separate execution/retention status. [SpellDisplay inventory](systems/ui-widget-manager-state.md#spelldisplay-input-only-checkpoint--2026-10-13) links input stage85b and saved Retail RED; independent review and PTR RED pending. Historical proof retained; parent OPEN.

## [2026-10-13] docs | Current TextWithState and Speak proof pointers

Reconciled [widget inventory](systems/ui-widget-manager-state.md#textwithstate-input-only-checkpoint--2026-10-13), [voice inventory](systems/lua-api.md), index and [coverage matrix](reference/coverage-matrix.md) with their owning evidence. Bounded execution and selected retention remain separate; current voice preservation TEXT gate pending, historical failures preserved, parent OPEN.

## [2026-10-13] docs | TextWithState producer checkpoint

Updated [existing inventory](systems/ui-widget-manager-state.md#textwithstate-input-only-checkpoint--2026-10-13) after `2bb6cdde1`, retaining the incoming anchor and linking the [contract proof ledger](../specs/ui-widget-text-with-state.md#tests-asserting-this-spec). Historical input stage below remains revision-scoped; GREEN and parent acceptance unclaimed.

## [2026-10-13] docs | TextWithState input-only stage

Added [owning inventory](systems/ui-widget-manager-state.md#textwithstate-input-only-checkpoint--2026-10-13) and index pointer to the [staged contract](../specs/ui-widget-text-with-state.md); execution remains unverified.

## [2026-10-13] docs | Speak four-profile publication

Updated only [voice inventory](systems/lua-api.md) and index to link [profile-publication scope](../specs/voice-speak-for-me-active-input.md#documented-profile-publication) after query-only `2630c0ccf`. Retail/PTR floor and other channel gates preserved; Mists/Forever introduced; three unknown profiles unchanged/unproved. Main-observed Mists abb RED2 proves nil type failures, not later values/isolation/restoration; E0603 and bwrap setup failures separate. GREEN/source3781 pending; older Retail a8/978 proof revision-scoped. Privacy follow-up3779 unchanged. Main owns commit.

## [2026-10-13] docs | Public Speak GREEN and separate PERF2

[Public GREEN packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/voice-speak-for-me-active-2026-10-13/README.md#current-green-public-packet--2026-10-13) links copied source/runtime PASS reports; initial artifact retention PASS; path hygiene FAIL, current follow-up PENDING. [Owning contract](../specs/voice-speak-for-me-active-input.md) separates six voice cases from startup/check/source scopes. [PERF2 SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#separate-perf2-checkpoint--2026-10-13) retains two exact budget cases, not CLEAN/global coverage or historical CCD comparability. Frozen RED/CCD unchanged; docs only, main owns commit.

## [2026-10-13] docs | Current cached Speak consumer

Updated [owning contract checkpoint](../specs/voice-speak-for-me-active-input.md#cached-consumer-checkpoint--2026-10-13), packet and voice/index pointers after independent compiled978/productiona8 cached decision PASS. Three consumer requirements checked; public GREEN retention was pending at this historical consumer checkpoint; current status above. Separate query/transcription/startup/default-check PASS preserved; no independent consumer RED, true-Show, event-producer/native/render claim. Docs only; main owns commit.

## [2026-10-13] evidence | Speak RED and exact animation controls

[Public packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/voice-speak-for-me-active-2026-10-13/README.md) retains initial159/refinedc81 Speak 0 PASS/2 FAIL, exit101; exact Lua actual values unknown, later transitions unreached. Separate c81 ordered-delay/reverse1 PASS and bounce1 PASS controls update only bounded [animation requirements](../specs/animation-query-lifecycle.md). Wider reverse/repeat, current full six-case, native and parent acceptance remain open; Speak GREEN was pending at this historical RED-retention checkpoint; current status above.

## [2026-10-13] docs | Speak For Me activity source checkpoint

Updated [existing voice inventory](systems/lua-api.md) after `a8a148e98`, linking the [contract/proof SSOT](../specs/voice-speak-for-me-active-input.md). Explicit independent false input is simulator policy, not native default; genuine two-case RED distinguishes an existing function returning one nil from the state-backed producer. GREEN/consumer acceptance were pending at this historical source-stage checkpoint; no native, events or transport acceptance. Documentation only; main owns commit.

## [2026-10-13] docs | Original Retail prefork four-case checkpoint

Added [public packet README](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/original-retail-prefork-2026-10-13/README.md) and separate bounded [contract](../specs/prefork-test-harness.md#original-retail-four-case-checkpoint--2026-10-13-bounded)/[system](systems/prefork-test-harness.md#original-retail-four-case-checkpoint--2026-10-13-bounded) checkpoints. Independent saved-evidence original4 PASS and actual wait exits remain distinct from broader acceptance. Current bounded retention PASS after `4308beb6d` historical-path normalization; original verifier FAIL preserved. Prior 32 TEXT transforms/104,446 public bytes, 20 JSON equivalents and 37 links reused without rehash. Local saved followup: `verification/original4-retention/privacy-followup.md`. Historical RED/Mists/native/performance/all-profile/full-parent limits preserved; documentation only, main owns commit.

## [2026-10-13] correction | Current public-copy privacy

[Correction SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#current-public-copy-privacy-corrections--2026-10-13) records current-copy remediation without rewriting runtime proof, private originals or Git history; current all-profile gate pending.

## [2026-10-13] evidence | Actual Retail/PTR DiscreteProgressSteps

[Contract/current packet](../specs/ui-widget-discrete-progress-steps.md) records distinct current scopes and retained five-case RED; no new native/render/tutorial/unit-context or whole-parent acceptance. Bounded GREEN retention audit PASS at `a6723200be40145ec352666b538998bf4035a608` (scope/counts in current packet); original RED and other packets not rechecked.

## [2026-10-13] evidence | DiscreteProgressSteps query-boundary RED

[Checkpoint SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#discreteprogresssteps-query-boundary-red--2026-10-13) retains exact pre-cache failure boundaries and compiler warnings, without promoting current producer source to acceptance.

## [2026-10-13] source | DiscreteProgressSteps producer after genuine RED

[Producer checkpoint](systems/ui-widget-manager-state.md#discreteprogresssteps-producer-checkpoint--2026-10-13) records query/typed-feed integration without vendor changes; historical RED and current unexecuted GREEN scopes remain separate.

## [2026-10-13] evidence | Bounded native simulator input

[Checkpoint SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#separate-ptr-and-owning-checkpoints--2026-10-13) links sanitized saved OS-input receipts without pixels, endpoint or current-liveness claims; viewing-size acceptance UNKNOWN.

## [2026-10-13] source | DiscreteProgressSteps input-only RED stage

[Discrete contract](../specs/ui-widget-discrete-progress-steps.md) adds complete supplied19-field requirements and intended tests before query/feed implementation. [State checkpoint](systems/ui-widget-manager-state.md#discreteprogresssteps-input-only-checkpoint--2026-10-13) preserves unrun/native boundaries.

## [2026-10-13] evidence | Separate PTR consumer and owning checkpoints

[Checkpoint SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#separate-ptr-and-owning-checkpoints--2026-10-13) records separate bounded runtime and publication scopes, without rewriting historical failures or native/full-parent acceptance.

## [2026-10-13] evidence | Retail cached bar lifecycle and atlas-result policy

[Retained RED/GREEN](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ui-widget-manager-state-2026-10-13/README.md#atlas-application-result-red-and-retail-green) owns current Retail20 PASS, actual cached bar/HUD lifecycle and fresh clean startup/check. [Policy](../specs/texture-atlas-application-result.md) preserves native no-return conflict; historical failures remain unchanged. Affected profiles and full handoff OPEN.

## [2026-10-13] docs | Explicit SetAtlas application-result policy

[Atlas system](systems/texture-atlas.md#setatlas-lua-api) links the [policy/proof SSOT](../specs/texture-atlas-application-result.md). Source implementation present; compiler/GREEN pending. Native no-return evidence remains conflicting; unchanged TextureKit visibility and historical cached-bar failure remain separate from acceptance.

## [2026-10-13] evidence | UIWidget later consumer attempts

[Attempt packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ui-widget-manager-state-2026-10-13/README.md#later-consumer-attempts) retains b28 actual HUD OnLoad2 PASS, bar1 FAIL at initial neutral visibility, later lifecycle unreached. Contract/system/SSOT link exact outcomes and separate atlas-result investigation; historical failures/reused proofs and parent OPEN preserved.

## [2026-10-13] docs | UIWidgetManager bars/HUD genuine RED boundary

Updated the [contract](../specs/ui-widget-manager-state.md) and [system page](systems/ui-widget-manager-state.md) with main-reported full-bar/HUD/feed implementation scope and genuine eight-case RED at `87fecfd31`. Exact query failure boundaries and unreached consumer assertions remain separate from four bwrap launch failures with zero cases. Prior two actual `e887` lifecycle passes and 23 reused core cases retain separate scopes; new GREEN/startup UNRUN. No requirement boxes checked or native catalog/server/interpolation/dynamic-rebinding/unit-context proof claimed. Documentation only; main owns commit.

## [2026-10-12] docs | Executed query baseline and new source models

[Integrated checkpoint](investigations/integrated-source-and-factory-proof-2026-10-09.md#executed-staged-queries-and-new-producers) owns baseline RED, selected controls, source implementations and pending current gates. [Frozen ccd evidence](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/fullsuite-ccd-2026-10-12/README.md) retains terminal FAIL and bounded sanitized excerpts; no rerun or broad acceptance.

## [2026-10-12] docs | Ping argument staging

[Integrated SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#continued-staged-inputs--source-only-checkpoint-2026-10-12) records staged46, including six [ping-kit tests](../specs/ping-texture-kit-input.md). Ordinary/secret argument assertions remain uncompiled/unrun; getter unchanged. Index links current SSOT instead of duplicating stale gate status; historical proof unchanged.

## [2026-10-12] docs | Current bounded producer and receiver proof

[Integrated SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#five-producer-and-receiver-source-checkpoint--2026-10-12) owns current bounded counts, startup and saved format proof. Existing producer/receiver specs mark tested boundaries only. Historical RED retained; default check PENDING, current full suite/owning sweeps/profile gates UNRUN. Native/catalog/ABI/allocation-free unknowns and public packet retention remain open; no whole-pass claim.

## [2026-10-12] docs | Supplied producers and receiver containment source checkpoint

[API inventory](systems/lua-api.md#five-producer-source-inventory--2026-10-12) links exact-link stats/deltas, specialization/item-set lists, absolute-ms Ping DTO, GUID/live-roster AI and seven-name Retail combat-CVar policy. [Integrated SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#five-producer-and-receiver-source-checkpoint--2026-10-12) separates pre-producer behavioral/fixture failures from later source fixes and pending GREEN/check/startup. [Method representation](investigations/method-dispatch-refactor.md#texture-receiver-containment--2026-10-12) records Texture-only file getters, WorldFrame's distinct cached index and two intended default-fixture Texture extras; native captures untouched. Earlier e397 proof remains old-source only; goal OPEN.

## [2026-10-12] docs | Four-model sealed Retail proof

[Bounded four-model proof](systems/lua-api.md#current-pet-hover-and-follower-instance-models--bounded-runtime-proof): compiled `e3978fd48196`, 28/28 requested and 19/19 regressions PASS, exit0 each; separate one-shot normal startup exit0/`[]`, zero unique Lua errors, no warnings reported. [Namespace](../specs/addon-local-table.md), [follower](../specs/in-lfg-follower-dungeon.md), [pet hover](../specs/pet-journal-hover.md) and [texture dimensions](../specs/texture-file-dimensions.md) check only tested boundaries. Historical RED28 (1 PASS/27 FAIL) and separate 64-method-exposure FAIL remain unchanged; receiver repair/new scaffolding excluded. Numeric-ID/atlas metadata, numeric namespace selectors/unload/native, actual AI query and Collections-consumer execution remain unverified; public receipts pending retention.

## [2026-10-12] docs | VertexColor receiver-scope repair

Updated existing [animation](systems/lua-api.md#vertexcolor-animation--bounded-runtime-proof) and [widget target-state](systems/widget-system.md#vertexcolor-animation-target-state) sections after `7ec9c049a`; index links retained. Four raw endpoints attach only to VertexColor at creation, not the shared widget index; no new widget category. [Spec](../specs/vertex-color-animation.md#tests-asserting-this-spec) retains historical six GREEN at `080833f1d` and 64-extras RED; baseline/discovery never refreshed and new runtime pending. Docs only; no commits, builds, tests, operations or delegation.

## [2026-10-12] docs | Current proof-summary audit

Corrected current VertexColor6/role13 summaries to spec-recorded GREEN at `080833f1d`; historical RED remains distinct. Main reports EditMode5/5 GREEN, separate from frozen broad-suite FAIL. Four producer implementations through `e3978fd48` still await GREEN. Flagged private absolute report paths in `docs/specs/addon-local-table.md` for its owner; specs remain outside this six-file edit scope. No new runtime, build, operations, delegation or commit.

## [2026-10-12] docs | Four producer models and pending runtime boundary

Updated existing [API](systems/lua-api.md#current-pet-hover-and-follower-instance-models--runtime-unverified), [widget](systems/widget-system.md#actual-texture-file-dimensions--runtime-unverified), [addon-loading](systems/addon-loading.md#opted-in-addon-namespace-access--runtime-unverified) and [root API inventory](../lua-api.md#current-producer-inventory--runtime-unverified), linking spec-owned contracts rather than duplicating them. Four producers have genuine pre-fix RED at `080833f1d` (28 cases, 1 PASS / 27 FAIL); production GREEN pending, downstream assertions not all reached. Earlier VertexColor6/role13 GREEN remains separate. Zone signature and parent-owned integrated proof unchanged; docs only, no runtime/check/build/ops or completion claim. Parent owns commit.

## [2026-10-12] docs | Explicit unit role API links

Updated existing [Lua/group inventory](systems/lua-api.md#global-functions), [event producer](systems/event-system.md#explicit-unit-role-notification) and [API docs](../lua-api.md#explicit-unit-role-assignment); [role contract](../specs/unit-role-assignment.md) retains policies, exact callers and proof ownership. Historical parent-reported RED13; spec now records bounded 13/13 GREEN, exit0, at `080833f1d`. Public packet retention remains pending. No runtime/native acceptance, vendor change, tests, builds or commits; main owns commits.

## [2026-10-12] docs | VertexColor source inventory and bounded runtime proof

Updated [existing animation](systems/lua-api.md#vertexcolor-animation--bounded-runtime-proof), [widget target state](systems/widget-system.md#vertexcolor-animation-target-state) and API docs with bounded source links and [contract/evidence SSOT](../specs/vertex-color-animation.md). Qualified the historical four-endpoint publication gap without changing frozen accounting. Historical six selected tests reached missing `SetStartColor` RED; spec now records bounded 6/6 GREEN, exit0, at `080833f1d`, including actual addon XML loading. Public packet retention remains pending. Modeled defaults/snapshots/smoothing/restoration are not native facts. Docs only; main owns commits.

## [2026-10-12] docs | EditMode source-suite failure and pending fixture repair

[Existing investigation](investigations/editmode-layout.md#test-only-fixture-repair--pending-verification-2026-10-12) and [selection status](../specs/edit-mode-layout-selection.md#current-broad-suite-status--2026-10-12) distinguish main-read source `41cbf5005` terminal FAIL (integration0/prefork0/lib100, two named fixture failures) from test-only `b41b42fc1` plus cached-fixture correction `ac170ecbf`; focused runtime remains resource-BLOCKED. [Terminal packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/fullsuite-41cb-2026-10-12/README.md) records independently reconciled 15,123 PASS / 2 FAIL / 19 reported skips; artifact verification PASS is not suite PASS. Combined-index production behavior and older bounded Retail/PTR/native-user proof scopes unchanged; no repaired-test PASS or broad acceptance. Docs only; parent owns commits.

## [2026-10-12] docs | PTR packet and asynchronous submission reconciliation

Linked [committed PTR packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/edit-mode-enter-ptr-2026-10-12/README.md) and recorded [submission-only metadata](investigations/editmode-layout.md#ptr-packet-and-current-suite-submission--2026-10-12). Reconciled current PTR execution and native publication wording; packet labels and immutable receipts unchanged. No suite result/count admitted, proof replay, ops, tests, checks, builds, source/runtime edits, delegation or commits. Whole handoff OPEN.

## [2026-10-12] docs | Bounded native-focus reconciliation

[Native-focus packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/native-window-focus-2026-10-12/README.md) owns bounded user acceptance, fresh-startup/native-input and lifetime proof. Linked current prose reconciled; stop-after-test replaces expiry. Historical receipts unchanged; PTR GUI acceptance, universal pixel/all-key/all-profile and whole handoff OPEN.

## [2026-10-12] docs | Bounded Edit Mode / Enter and Friend-setter reconciliation

[Friend-setter audit](investigations/patch-8-1-0-api-audit.md#friend-setter--bounded-current-evidence-2026-10-12) links packet-owned evidence and the later bounded projection/link/privacy gate PASS through `b1c7c4348`. Selection/chat docs and coverage links preserve GUI observation versus user-keypress acceptance; bounded app expired naturally. Historical failures/profile limits unchanged. Docs only; no execution, source edits or completion promotion.

## [2026-10-12] operation | User-approved private-LAN VNC binding

Updated [VNC guide](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/private-vnc-simulator-2026-10-12/README.md) and existing investigation: specific private IPv4 listener, no IPv6/password, VNC-only restart and preserved display. Historical loopback/SSH receipts unchanged; address-bearing receipts stay private. Setup observation is not rendered-user/native acceptance.

## [2026-10-12] docs | Bounded seven-profile coverage matrix

Published [matrix](reference/coverage-matrix.md) from individually scoped retained receipts and independent docs audit. Current GUID publication145/94/51, default-Retail-only d21, compile-only earlier mount state and corrected Mists history remain distinct. No new runtime/native/causal or whole-handoff acceptance claim. Friend setter tests/spec preparation unexecuted.

## [2026-10-12] docs | Mount-item bounded evidence reconciliation

Updated [mount-item spec](../specs/mount-item-relations.md#current-bounded-evidence--2026-10-12) from retained public reports; linked bounded preservation in [spell spec](../specs/mount-spell-identifier.md#tests-asserting-this-spec). Proven query requirements checked; five earlier-profile shared-state checks independently verified, runtime preservation left unverified. Historical failures/native gaps retained; independent2865 packet retention/link/privacy PASS at587a22e38. Saved-evidence audit only; no new execution or authentication.

## [2026-10-12] observation | Canonical paired startup

Ingested accepted independent2794 bounded current-run proof into [contract](../specs/startup-addon-paired-observation.md), loading pipeline and [BA boundary](investigations/fullsuite-ba-2026-10-11.md#canonical-paired-startup--2026-10-12); [packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/startup-canonical-paired-2026-10-12/README.md) owns details. Public retention/link/privacy independently passed at `da4bbc442`; initial compile failure retained, parent/child recap credit corrected, environment limits explicit. Failed-assertion emission source-only; frozen BA FAIL/full handoff OPEN unchanged. Docs only; no replay, authentication, source changes or commit.

## [2026-10-12] observation | Talent handler-log capture

[BA meaning/limits](investigations/fullsuite-ba-2026-10-11.md#talent-handler-log-observation--2026-10-12) admits independent2779 bounded capture coherence and one selector body PASS; detailed ledger remains packet-owned. Compile/fmt PASS; default check scoped REUSED. No replay/authentication/source edits; independent retention/link/privacy bounded PASS at e95:57 copies/2,845,419 bytes,19 links/4 anchors,zero privacy findings; no binaries/images/replays, retained-text scope only. Private reports remain outside packet; frozen3FAIL/full handoff OPEN.

## [2026-10-12] source | War Mode profile-gate consolidation

`91324b103` removes five repeated cfg attributes from shared-input getters, publishing them through one current-only namespace decision. Independent2663 source-equivalence/readability PASS; older canned/default paths unchanged. [Caller stage](investigations/patch-8-1-0-api-audit.md#questutils-current-final-stage--2026-10-12) retains a5e bounded runtime PASS separately; affected Quest13/profile/startup/check follow-up is queued. No unchanged flag-query replay or full handoff closure.

## [2026-10-12] verification | QuestUtils a5e final — bounded PASS

[Current stage](investigations/patch-8-1-0-api-audit.md#questutils-current-final-stage--2026-10-12) records independent2656 source-a5e BOUNDED PASS; [spec matrix](../specs/quest-currency-war-mode-rewards.md#current-stage--2026-10-12) owns exact epochs/counts. Actual unmodified vendor percentage/gates/duplicates/environment/secret controls and normal five-query/startup assertions reached; all six bounded requirements checked. Four new seals first authenticated once, epoch receipts retained; fmt/default check0/sources unchanged. Independent2643 duplicate-fix equivalence/manual readability PASS; six inherited manifest deprecations remain. Retail precursor PASS/PTR resource-blocked0 and authentic REDs preserved separately. Final-stream public retention pending main copy/reconciliation; native/catalog/other-reward/lifecycle/earlier-profile/external gaps, frozen3FAIL and parentOPEN unchanged. Docs only; no new commands, execution or authentication.

## [2026-10-12] docs | QuestUtils committed producer inventory

[Caller stage](investigations/patch-8-1-0-api-audit.md#questutils-ordinary-currency-consumer--initial-testspec-stage-2026-10-12) and [spec](../specs/quest-currency-war-mode-rewards.md) reconcile `bea55a2ae` faction/helper, `a295a7d72` PvP and `067fdbb90` quest/central wire after docs `4e19a8bad`. Current Retail/PTR supplied inputs remain independent; disabled/10 and empty relations are simulator policy. Secret-enabled authentication precedes number-type errors/lookup; unrepresented numeric identities yield false eligibility/nil faction. Current canned quest/reward paths excluded, default getter/earlier profiles unchanged. GREEN async pending; saved expanded RED/authentication preserved without replay or binary reads/hashes. Source/docs-only audit, no new proof or closure.

## [2026-10-12] evidence | QuestUtils expanded pre-producer RED executed

[Caller stage](investigations/patch-8-1-0-api-audit.md#questutils-ordinary-currency-consumer--initial-testspec-stage-2026-10-12) and [spec](../specs/quest-currency-war-mode-rewards.md): epoch `<PRIVATE_VERIFICATION_ROOT>/quest-currency-war-mode-current/positive-red-compile-20261012T091819552684Z`, compile0/runtime13 cases1PASS12FAIL/exit101/2.15s; main terminal failed exit101/MainPID0. Expanded tests `9e3fd32551e67e06653e6224e94be8f56a6da33b`, docs HEAD `8a10302064ed91b8f0944eef475871902b311bf0`. First independent authentication saved matching467982416 bytes/digest `4e6d1f18bec3b6c186d9380e128c8a1881fe45165034d9bdb5d22f4e70dd0dbf`; reused without artifact reread/rehash. Ordinary vendor baseline sole PASS; supplied-input contracts/positive bonus controls FAIL; later gate/duplicate downstream assertions unexecuted. Initial5 cases1PASS4FAIL remains separate. Producer work was pending at this RED receipt; committed inventory is recorded above. No GREEN/native parity/full handoff closure. Docs-only ingest; no commands, tests or new authentication.

## [2026-10-12] staging | QuestUtils actual RED and owned scaffold

[Caller stage](investigations/patch-8-1-0-api-audit.md#questutils-ordinary-currency-consumer--initial-testspec-stage-2026-10-12): private epoch084754 five executed/real-vendor ordinary baseline1PASS/contracts4FAIL, compile0/runtime101; independent2623 first authentication/report in EPOCH folder, not root. Desired not boolean, nonnumeric quest/faction accepted, first tainted quest secret accepted; faction denial not reached. Scaffold `a3993b808` owns WarModeState/SimState.war_mode (disabled/default10 nonnative compatibility), empty eligibility HashSet/faction map; no new getter producers. `9e3fd3255` expands to13 tests (5original+8new); positive RED unit `wow-quest-currency-positive-red-20261012t091819440003z` submitted, compile/runtime PENDING. No GREEN/positive caller claim or vendor overrides; source contract/simulator policy/native facts distinct. Completed query23166cd1a/all109 proof copies, frozenBA3FAIL/full parentOPEN preserved. Docs-only ingest; no execution/proof generated.

## [2026-10-12] staging | QuestUtils ordinary currency consumer

[Separate initial stage](investigations/patch-8-1-0-api-audit.md#questutils-ordinary-currency-consumer--initial-testspec-stage-2026-10-12) links five tests and consumer spec: whole unchanged FrameXMLUtil closure/real GameTooltip, owned existing reward/currency inputs, no overrides/fake colors. Owned desired/reward, eligibility and faction models absent; guarded initial RED submitted after test `97d263565`, actual compile/runtime pending. Required numeric eligibility/faction contracts and AllowedWhenUntainted boundaries are distinct from world-quest classification; compatibility10/defaults are simulator policy, not native facts. Vendor color follows quantity/cap; local firstInstance and ordinary bonus need no base_reward_amount dependency. Query23166cd1a proof18GREEN/normal291+283[]0/publication14591OK54gaps/109copies1044831bytes preserved; frozenBA3FAIL/parentOPEN. No approval gate or parent narrowing; main owns commit/proof. Query packet unchanged.

## [2026-10-12] behavior | Supplied currency WarMode flags

[Existing 8.1 source handoff](investigations/patch-8-1-0-api-audit.md#currency-warmode-query--testspec-stage-2026-10-12) records user-selected explicit query/unseeded `(nil, nil)` policy, supplied test `4a6f5ad45` and spec `4d4b80c43` stages. Initial RED independently authenticated5FAIL; real empty supplied state `a1de57b4e`, expanded9FAIL precede getter `ce2c37ad5`. Retail/PTR9PASS each and normal[]0; owning145-row publication91OK/54gaps, fmt/default check0. [Packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/currency-war-mode-bonus-2026-10-12/README.md); final independent2610 bounded PASS/105 copies exact; four final follow-ups main byte-compared. Resource-blocked snapshots preserved; no unrelated case replay. PvP/quest models separate; cached-source consumer prerequisites do not prove public QuestUtils success. Current query gap closes in owning publication; currency116 and historical Calendar/Bounty snapshots unchanged. QuestUtils computes firstInstance locally from repeated IDs, not a missing Rust field. Wiki-only ingest; no execution or proof generated.

## [2026-10-12] docs | Dedicated simulator VNC — local evidence, remote acceptance open

[Dedicated VNC guide](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/private-vnc-simulator-2026-10-12/README.md): new loopback5904/display22, existing sessions untouched. Independent operational/copy/90-second teardown checks pass; visual tool omitted pixels, so visual/remote acceptance remains PARTIAL. User-approved runtime dependency/readiness fix and artifact-auth reuse recorded. No403blocker after user clarification; frozen BA3FAIL/full handoff OPEN.

## [2026-10-12] evidence | Future full-suite step metadata PASS

[Workflow schema](../remote-builds.md#asynchronous-full-suite) and [BA limits](investigations/fullsuite-ba-2026-10-11.md#future-step-metadata--2026-10-12): independent2567 metadata-only PASS3 new/6 existing sandbox cases; installed controller matches source/mode0755. Exact argv and capacity-only null/empty/reserved values retained without scheduling or suite rerun. No historical reconstruction/causal repair; BA3FAIL/full handoff OPEN.

## [2026-10-12] investigation | Frozen performance scheduling boundary

[Scheduling source limits](investigations/fullsuite-ba-2026-10-11.md#performance-scheduling-boundary--2026-10-12): recorded Nextest cap16; exclusive performance gates conditional on reservation state. Original environment/competitor scopes unrecorded, so no race/causal fix claim. Frozen failures and full handoff OPEN unchanged.

## [2026-10-12] docs | Distinct returned addon-load fields — observed coherence

[Returned-field SSOT](investigations/fullsuite-ba-2026-10-11.md#returned-addon-load-fields--2026-10-12): independent2558 coherence PASS220 results+summary; timing identities220/220. Missing requirements90/nil observations185/warnings0 are counts, not error-free compatibility. Authentication reused; historical gaps/recursive timing limits retained. No root cause/repair/native acceptance; frozen BA3FAIL/full goal OPEN.

## [2026-10-11] evidence | Startup observation coherence PASS

[Startup observations](investigations/fullsuite-ba-2026-10-11.md#startup-observations--2026-10-11): independent2549 verifies225 JSON observations/1497 file records, complete ordered sequence/readiness and terminal success. Enclosing3.948s includes observer overhead; no returned/explicit stream errors, internal error collector unmeasured. First artifact authentication reused, denied guards retained. Profiled/CASC0/warm-cache observations are not loaded-failure repair or acceptance; BA3FAIL/full handoff OPEN.

## [2026-10-11] evidence | Startup wrapper compile/source partial

[Startup packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/startup-cost-diagnostic-2026-10-11/README.md): independent2542 supports compile0/unchanged diagnostic source and first-new-probe authentication once; old library provenance stays Cargo-record/path-stat only. Runtime guards04:06/04:09UTC denied; no behavior/repair proof. Reuse authentication, no rebuild; BA/full handoff remain FAIL/OPEN.

## [2026-10-11] docs | BA pending startup attribution

Linked `d85b88936`'s [observation-only wrapper](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/startup-cost-diagnostic-2026-10-11/README.md) in [BA investigation](investigations/fullsuite-ba-2026-10-11.md#startup-observations--2026-10-11): async controller's first guard blocked compile (load28.95/RAM22.001GiB/noCargo), no rustc/runtime; phase clocks exclude snapshots, enclosing clock includes observer overhead; no exclusive-cost attribution or hermetic/frozen-BA library provenance. Frozen15,038PASS/3FAIL/19skip/15,041executed, original failures/isolated controls, talent54 observations, collector3 done and accepted Calendar/Bounty scopes preserved; full handoff OPEN. Docs only; no execution, proof finalization or production/vendor/threshold change.

## [2026-10-11] docs | Bounty current source/spec stage

Reconciled four existing wiki sites with supplied results; [Bounty SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#bounty-set-maps--current-stage-2026-10-11) owns phase counts/report links. Independent GREEN PASS11 logical features × Retail/PTR = 22 scope executions; both normal assertions exit0/`[]`, fmt/default check0. Independent2531 publication/retention PASS: one exact case/0FAIL,145 rows90OK/55current gaps,77 nonbinary copies/250064bytes, all hashes/sizes and14 links/anchors valid. Initial RED6 authenticated; expanded RED11 lost computed digest-comparison output/authreceipt GAP preserved, no reauth. Earlier Calendar89/56/one-case/145 and historical87/58 snapshots preserved; broad3FAIL/parentOPEN unchanged. Main owns spec/public evidence retention; no source/spec/evidence changes, execution or authentication generated.

## [2026-10-11] docs | Calendar current source/spec stage

Reconciled Calendar README, [source boundary](investigations/patch-8-1-0-api-audit.md#current-retail-calendar-query-contract--2026-10-10), [stage handoff](investigations/integrated-source-and-factory-proof-2026-10-09.md#calendar-event-index--current-sourcespec-stage-2026-10-11) and index with [retained independent GREEN report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/calendar-event-index-2026-10-11/green/green-independent-report.md): `fa66dd878` bounded PASS11/11; `a4159ce53` RED9 preserved. Current gap removed by `296b9ac77` after normal raw-publication assertion; zero-test attempt not proof; independent2516 publication/retention PASS ([public report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/calendar-event-index-2026-10-11/publication/publication-independent-report.md)), precise proof in linked stage handoff. Frozen87OK/58gaps and broad3FAIL/full handoff OPEN unchanged. Documentation only; no execution/proof generated.

## [2026-10-11] staging | Mists settled parent contract

[Current fixture](investigations/mists-cast-startup-visibility.md#current-fixture-phase--2026-10-11-unverified) records the exact parent failure after hidden-state reconciliation and a separate one-execution fade control. Follow-up corrects the parent expectation to cached manager semantics; strict layout/lock checks and both failure histories remain. Follow-up unexecuted, no production/vendor patch.

## [2026-10-11] staging | Mists original fixture observes settled fade

[Fixture phase](investigations/mists-cast-startup-visibility.md#current-fixture-phase--2026-10-11-unverified) now advances the normal source fade before unchanged original idle-layout and anchor assertions. No vendor/production patch; uncompiled/unexecuted, historical failure preserved and later assertions still require proof.

## [2026-10-11] docs | Garrison addon-compatible test/spec stage

Added [current stage](investigations/integrated-source-and-factory-proof-2026-10-09.md#garrison-addon-compatible-catalog--testspec-stage-2026-10-11) and index reference for `215d20236`'s three unexecuted tests; linked catalog spec and acceptance SSOT. Recorded school-mask consumer/enUS labels, no producer or GREEN, historical full-suite Garrison FAIL still open. Wiki-only update; no runtime proof generated.

## [2026-10-11] staging | Explicit achievement relation policy

Added [contract](../specs/achievement-superceding-relations.md) and retained [initial RED/resource block](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/achievement-superceding-red-2026-10-11/README.md). User approved explicit map/absent empty table;37d initial64PASS1FAIL before query, c9f state/eight-test stage followed. Expanded attempt0 cases/load guard blocked, not runtime failure or GREEN. Query producer and native/catalog/parent acceptance remain pending.

## [2026-10-11] audit | Remaining currency profiles and partial compile sampling

[Seven-profile packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/currency-seven-profile-2026-10-11/README.md) adds independently admitted Era/Anniversary/Forever16/16 each;116 executions/seven configurations/20 names. Preserved prior resource blocks and source/native gaps. Retained44 exact copies/215,373 bytes, including initial suite-copy FAIL and refresh PASS. Updated contract/handoff SSOT/build docs; partial90.178s sampler2.682 CPU equivalents/observedrustcpeak4 is not whole-build utilization or speedup. Enclosing suite and parent remain open.

## [2026-10-11] audit | Completed currency integration suite — FAIL

Reconciled [saved 1dcc suite](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/currency-fullsuite-2026-10-11/README.md), contract and handoff SSOT: 15,028 PASS/1 Garrison FAIL/19 skips/15,029 executions, auxiliary2+1+1 counted once. Four new currency regressions PASS; historical c75 FAIL/native/source/external gaps preserved. Five small exact copies and derived count summary retained; raw logs remain private. No runtime rerun.

## [2026-10-11] audit | Currency supplied-state matrix

Updated [cross-profile handoff SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#currency-supplied-state-projection--partial-cross-profile-handoff), index and [contract](../specs/currency-list-field-projection.md) from retained independent source/runtime gates. Preserved initial compile failure, authentic RED, resource blocks, unattempted lanes and native/catalog limits; new full suite remains asynchronous. No runtime proof generated by this documentation update.

## [2026-10-11] audit | Saved c75 full suite — FAIL

Added [c75 SSOT](investigations/fullsuite-c75-2026-10-11.md):15,024PASS/1FAIL/19skips/15,025executed, four auxiliary cases included once. Method pair/reward PASS; same Garrison nil-table boundary as469. Small exact result/audit copies retained, whole original logs unchanged. Later staging workflow proof remains separate; native/full handoff OPEN.

## [2026-10-11] audit | Dev-only harness ownership

Updated [harness SSOT](systems/prefork-test-harness.md#dev-only-automatic-generation--2026-10-11) and index; corrected generation-source links after helper extraction. Later [staging proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/dev-harness-build-inputs-2026-10-11/README.md) covers omitted helper inputs in Docker/native snapshots, not actual container/desktop builds. Linked bounded source/execution/cache evidence, later temporary-marker discovery/cleanup and stock CLI proof, plus independent retention acceptance. No native/full-profile promotion or historical failure rewrite.

## [2026-10-11] audit | MovieFrame arity gap

[MovieFrame evidence](investigations/method-dispatch-refactor.md#movieframe-receiver-and-return-arity--2026-10-11-utc): saved469case7781 reused, new034451single CLI independently proves four zero-return calls/two receiver rejections/public hidden-state preservation. No replay/newbuild/native/playback claim; source/exposure/behavior scopes separate.

## [2026-10-11] audit | Cross-profile method comparison boundaries

Added [comparison SSOT](investigations/method-dispatch-refactor.md#cross-profile-comparisons--2026-10-11-utc) and short index/README links: saved capture audit separated from fixture failures; retention/native/source-lane limits preserved. Docs only.

## [2026-10-11] data | Complete method comparison results

Corrected [complete comparison accounting](investigations/method-dispatch-refactor.md#complete-method-result-files--2026-10-11-utc): original11,985extra+22missing=12,007; complete12,380extra+33missing=12,413. Whole saved469 extra panic6871–7463:96removals+491additions; missing5removals+16additions =>608changed rows. Six minimap setters×16types=96, not14types/84. Main4528 interim11,901+33=11,934 and105-change completeness claim incorrect; older packet/receipts preserved as superseded, notfullPASS. Fresh original030002 extraFAIL101(12rem+491add),missingPASS0. Prior21/21docs gate covered bounded excerpt, alpha six-state independentPASS unaffected. Main reports full generator030142 completed one named helper case/exit0, actual12,380extra+33missing=12,413; original discovery/source artifact seal unchanged. [Corrected retained packet](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/narrow-repairs-2026-10-09/integrated/method-full-snapshots-complete) includes original/complete files, complete saved469 panic/interimFAIL receipts; older packet annotated superseded. Generation independently audited, not assertion proof; corrected extra030409PASS admitted attempt5, unchanged missing check reuses030002PASS without replay; both assertions independently covered, one fresh plus one saved case. Native625names/3,522typepairs/16types distinct from12,413comparison rows. Native unknown, saved suiteFAIL/parentOPEN; no runtime/native behavior claims.

## [2026-10-10] investigation | Method snapshot and receiver boundaries

Updated [method investigation](investigations/method-dispatch-refactor.md#current-investigation--saved469-and-alpha-receiver-2026-10-10) and index: earlier saved469 raw-log6874–6957 excerpt showed84extra removals but omitted12more removals and all491additions in whole panic6871–7463. Complete extra accounting is96removals+491additions; missing has five newly exposed keys removed and16 missing setters added. Earlier completeness claim and21/21docs gate are superseded as bounded-excerpt proof, not full-row PASS. Retained independently audited diagnostic023000: six exact-arity FontString states, observational Frame/plain-table calls, marker/JSON[]/exit0. Ten prior behavioral PASS lines reused, not added to suite totals. Linked sanitized packet and disclosed private-evidence mutation/restoration custody limit. Intentional retirements, unsupported3D, suite FAIL and parent OPEN preserved. No native wrong-type/semantic repair or snapshot replacement claimed.

## [2026-10-10] observation | Frame unit2/boolean — bounded GREEN accepted

Updated [accepted matrix](investigations/patch-5-0-4-api-audit.md#current-visibility-follow-up--partial-historical-artifact-proof), [unit filter](../specs/frame-unit-event-filter.md), [visibility](../specs/visibility-script-dispatch.md), and [event system](../event-system.md#registerunitevent) from independent receipts: RED1FAIL/1PASS; GREEN119/119, seven profiles/49 commands; direct boolean1PASS before repair plus seven-profile PASS; compile7/fmt/default+PTR checks exit0; three distinct CASC-disabled stock CLI captures `[]`/exit0. Separate Retail exact-query receipt passes5/5 states with marker/trailing`[]`/exit0. Artifact source revisions cc4f4c782 and docs-only24c727075 share identical3846 proof inputs. Dependency/test-helper warnings and expected visibility injection retained. Native query, aliases, catalog, Mists startup/full handoff remain OPEN; historical accounting unchanged. RED and early GREEN ran October10 UTC; later GREEN and query ran October11 UTC. Entry retains October10 local work date.

## [2026-10-10] observation | Partial historical visibility proof

[Five-profile preservation](investigations/patch-5-0-4-api-audit.md#five-profile-shared-system-preservation) and [5.0.4 follow-up](investigations/patch-5-0-4-api-audit.md#current-visibility-follow-up--partial-historical-artifact-proof) link separate saved controls and distinguishes source, simulator and native boundaries without changing historical ledger rows.

## [2026-10-10] audit | Five-profile ordinary scalar receipts admitted

[Map SSOT](investigations/map-display-info-model.md#five-other-profiles--ordinary-preservation-only) records Wrath/Mists/Era/Anniversary/Forever2PASS each, ten executions of two distinct unchanged tests. Saved epoch225705 compile/execution exits0; feature/artifact/source admission independent, no replay. Current-secret tests excluded; native/startup/widerprofile acceptance and suite714 four failures unchanged.

## [2026-10-10] audit | Mists Cargo HTML timing, not a speedup

[Build evidence](../remote-builds.md#mists-trace-compile--separate-jobs12-observation) retains independently admitted timestamped HTML values:148.2s wall, library130.25s,737units/728fresh/9dirty, maxcompiler concurrency7/jobs12. CPU samples do not establish core utilization; benchmark-named bins are compile-only. No new build, controlled comparison or native/runtime acceptance.

## [2026-10-10] observation | Installed product identities, not native acceptance

[Client-profile SSOT](systems/client-profiles.md#installed-identity-metadata--october-10-2026) retains six selected local `.build.info` product/version rows and a payload hash. `wow_classic` is observed as Mists5.5.4, not Wrath; beta1.60.1 is metadata, not key/API readiness. No raw keys, product.db cross-check, native launch or global installation-absence claim.

## [2026-10-10] audit | Saved714 four failures; bounded isolated control and compiler gates

[714 SSOT](investigations/fullsuite-714-2026-10-10.md) records15,017PASS4FAIL19skips/15,021executions withoutdedup, originalscalar/control/auxiliary passes included. NewProjectConstants1.36soutlier plus historicalmethodpair/GarrisonFAIL; isolatedsame714control1logicalPASS206.47ms notcause/repair evidence. Retained smallcounts/checks/control payloads only. b061seven-profilecompilerchecksPASS0, sixdependencywarnings each/no simulatorwarnings; historicalordinaryruntime batchpending. Native/fullhandoffOPEN; no broadreplay or frozenhistory changes.

## [2026-10-10] investigation | Mists original cast trace retained; logger removed

[Mists trace SSOT](investigations/mists-cast-startup-visibility.md#temporary-simulator-trace--original-assertion-still-fail): diagnostic5bc/222248 compile0, original0PASS1FAIL, fourstored-visible records, independently checked3854source/2977cache entries and artifactseal. OuterOnLoadsuccess not individualhandler proof; no native/caller/fadecompletion or repair claim. Temporary3-file loggerremoved20d6. Check exposed unused scalar re-export; b061 gates export only, separate profilechecks pending. [Retail956 originalgroups](../specs/prefork-test-harness.md#later-saved-original-group-executions--default-retail956) retained4/4PASS; enclosingtarget/suiteFAIL unchanged. Native/fullhandoffOPEN.

## [2026-10-10] audit | Map scalar terminal proof documented

Updated [contract](../specs/map-scalar-secret-arguments.md), [existing map investigation](investigations/map-display-info-model.md#scalar-map-selectors--bounded-retailptr-green), integrated SSOT/index from three independent final reports. Retail93/PTR91PASS include6targets each; historical Retail12.0.7 only2ordinaryPASS, secret gate excluded. RED2FAIL/4PASS preserved; checkbox partial gaps explicit. Verified actual RED/default/PTR/historical `final-report.md` filenames before linking; PTR/historical retention appeared during documentation stage. Fresh714b62455 suite submitted22:09UTC/no admitted result; older956/b048 FAIL unchanged. Docs only: no tests/builds/operations/commits/delegation; native/other-profile/fullhandoff OPEN.

## [2026-10-10] audit | Saved 956 small evidence retained

Added [exact956 investigation](investigations/fullsuite-956-2026-10-10.md), linked integrated SSOT/index, retained sanitized independent report/small results JSON/derived count proof/hash manifest only. Accepted15,012PASS/3FAIL/19recorded skips,15,015executions including auxiliary prefork without deduplication. Two historical methods/Garrison FAIL; CPU PASS this execution, mutable-baseline 'new' not regression evidence. Pinned956 excludes later d97 scalar-secret/future producer; b048 FAIL history unchanged. No logs/binaries/source inventories/private payloads retained. Native UNKNOWN; parent OPEN.

## [2026-10-10] ingest | Mists startup visibility investigation linked

Added index/log links to [Mists investigation](investigations/mists-cast-startup-visibility.md). Original084353 hidden assertion FAIL and later unreached assertions explicit; historical hidden observations not substituted. Corrected dynamic OnLoad interpretation and conditional source-only fade candidate do not establish executed root/native parity or authorize assertion replacement. Original investigation and saved execution evidence retained.

## [2026-10-10] audit | Forever post-event stock — bounded PASS

[Integrated SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#forever-post-event-repair-stock--bounded-normal-completion-and-distinct-cli-zero): saved192210Z/ef55 normal completion marker/exit0; distinct CLI exact `[]`/exit0, 0unique/0occurrences, different CASC mode/pool. Sanitized small receipts/report/hash manifest retained. Cached normal-artifact reuse explicit; historical19/36 and422/514 preserved, no causal attribute/pool claim or native/GUI/all-profile completion. Parent OPEN.

## [2026-10-10] audit | Profile capture/error-state evidence retained

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#ptr-and-forever-stock-captures--exact-profiles-different-outcomes) retains exact PTR and Forever source/artifact/cache/toolchain/command scopes; separate public-stateCLI proof cannot overwrite precedingdump's in-memory limitation. PTR[]PASS; Forever19/36FAIL. Private-helper729 compilerproof retained, no suppressions. Native/cache-key/GUI acceptance and original historical baselines remain unchanged.

## [2026-10-10] audit | Success-file diagnostics and attribution retained

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#successful-file-budget-diagnostics--bounded-green-and-attribution-startup-unfixed) links authentic external RED, bounded GREEN and fresh full-addon attribution. Small sanitized receipts/reports retained; raw stderr, owner/file joins and vendor content stay private. Existing startup errors/native unknowns remain; [saved b048 suite](investigations/fullsuite-b048-2026-10-10.md) subsequently completed15,006PASS/4FAIL/19skips (15,010executions, no deduplication), not acceptance. Original3 failures historical; CPU threshold newly observed/not proven regression; later helper/event/map excluded.

## [2026-10-10] audit | Party map receipt acceptance retained

[Party contract](../specs/party-map-position.md) and8.0.1 audit now record81actualPASS, authentic unchanged1RED101, later missing-only fmt/default-check0. Sanitized primary receipts and independent report retained; original controller49→51 mismatch remains, with explicit child-module erratum. No rerun/native/all-profile/current full-suite claim.

## [2026-10-10] audit | Saved 5aa suite and startup scope retained

[Saved suite](investigations/fullsuite-5aa-2026-10-10.md) retains15,001PASS/3unchangedFAIL/19skips and two actual added identities; party production changes excluded. [Startup SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#stock-versus-full-addon-startup--observed-results-not-native-parity) links clean stock, failing full-addon and existing-budget diagnostic evidence without native/all-profile acceptance. No reruns; parent OPEN.

## [2026-10-10] audit | Count receipt retention — bounded PASS

Updated existing count spec, exact1200 proof SSOT, audit, Lua inventory and index from authoritative final receipts: actual5/5 earlier +40/40 current-default PASS, code84dcf2723/submission095081101, compile/check/fmt0. Not warning-free:10 preexisting headless project warnings + six iced deprecations. BARE21 absence only; independently located cached successor PASS atc6bc line13804, separate historical scope, not current84 acceptance. Retained small sanitized JSON/stdout/check/audit and SHA256 manifest under `data/patch-api/evidence/12.0.0-session-2026-10-05/count-green-20261010`; no binaries/source maps/vendor stderr. RED, inferred ordinary pre125/native secrecy unknown preserved; later AutoHide test963 excluded. Docs/evidence only; no builds, delegation, operations or commits; main owns commits.

## [2026-10-10] audit | Exact1200 count RED retained; GREEN pending (historical checkpoint)

Updated [count inventory](../specs/spell-count-outputs.md#implementation-inventory), [proof SSOT](../specs/patch-12-0-0-prose-models.md#authentic-count-red-and-source-present-repair--2026-10-10), existing audit and Lua inventory after84dcf2723. Authentic RED actual1 FAIL expected7 got0; source-present cast1200 repair not runtime PASS. Pre125 policy/native boundary and separate unchanged21-row prefork case explicit. Small sanitized receipts, independent audit and hash manifest retained. Docs only; no builds, delegation, operations or commits; main owns prompt commit before verification.

## [2026-10-10] audit | Exact1200 retry and test-boundary repairs

Updated [exact1200 audit](investigations/patch-12-0-0-api-audit.md#current-prose-proof--test-boundaries-and-count-model-gate-2026-10-10) and [proof spec](../specs/patch-12-0-0-prose-models.md#known-gaps-current-cycle). Actual163526 retry: compile101/source_equaltrue, five errors, no selected execution; storage failure historical. `ee21cd9cc` source-only test repairs preserve headless game-menu coverage and earlier encounter assertions; count map exists cfg125 at that revision. Separate production model stage uncredited, runtime PENDING. Docs only; no builds, delegation, operations, code or commits; main owns commit.

## [2026-10-10] audit | XML click-registration saved GREEN checked

Updated [proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#xml-click-registration--bounded-default-retail-green), [contract](../specs/xml-button-click-registration.md), XML docs/system, 3.3.0 audit and index. Independently read saved `c6bc87c12` receipts: actual9/9, three new cases/six controls, compile/fmt/default-check exit0; source seals and artifact hash checked. Resource-blocked/RED/zero-test history retained. No resumed-audit found; no native/all-profile/broad-suite/dependency provenance credit. PLAN unchanged: broader acceptance remains open. Retained six small byte-identical receipts with [hash manifest](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/narrow-repairs-2026-10-09/integrated/xml-click-green/retention-manifest.json); binary/source snapshots/compile payload/vendor stderr excluded. Docs/evidence only; no builds, delegation, operations, commit or push.

## [2026-10-10] audit | Garrison recorder53 PASS; native capture pending

Updated [existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#garrison-manual-capture-readiness--bounded-recorder-pass-native-rows-unknown) and index after `9e7af4de0`: preserved RED10 failures/one exclusion PASS; independent recorder53/53 PASS. Runner source-seal repair rebuild produced the same executed binary; no fixture rerun, VM source-to-rlib provenance still unestablished. Native rows/acceptance UNKNOWN; catalog blocker, three saved failures and original Mists assertions unchanged. Docs only; no native execution claim, model repair, builds, operations, delegation or commit.

## [2026-10-10] audit | Exact-ref public CI reading unblocked

Updated [existing CI SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#exact-ref-public-ci--2026-10-10-compile-only-success) and index from main's independently observed public exact-ref receipts. Retained two byte-identical sanitized JSON files in the narrowly scoped linked evidence directory; no raw API/private/vendor records. Run38041575805 at3d9f1c247 succeeded with runtime steps skipped; no suite/profile/native readiness credit. bc58 three failures, original Mists cast RED and startup self-anchor unresolved. Docs/evidence only; no builds/checks/operations/delegation/commit/push, parent OPEN.

## [2026-10-10] audit | Completed default suite and separate fade proof

[Suite SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#completed-native-full-suite-bc58--fail-parent-open) retains bc58's three unchanged failures, two new AutoHide passes and exact source/input limits. [Fade scope](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-separate-cast-fade-probe--pass-original-cast-red) is separate from original cast RED; fixture decision pending, parent OPEN.

## [2026-10-10] audit | Prefork saved post-fix Mists proof — cast-bar RED

Read saved084353 artifacts at source845bea6d5; updated existing [contract](../specs/prefork-test-harness.md#retail-and-mists-target-eligibility), [system](systems/prefork-test-harness.md#retailmists-target-admission-2026-10-10-bounded-mists-proof-cast-bar-red) and index. Compile exit0/source_equal, public list3; original chat pair each actual1 PASS exit0, original cast-bar actual1 FAIL exit1 after conformance passes (`Mists startup cast bar should remain hidden`). All captured cache paths unchanged. Preserved083406 Cargo RED and083809 conformance17/18 RED. Mists listing/dispatch requirement checked only; no3/3, clean-startup/native or preserved-Retail-runtime/unsupported-manual-feature fresh-compile acceptance. Main investigates root cause. Docs only; no code, commit, builds or delegation; integrated SSOT untouched.

## [2026-10-10] audit | Prefork Retail/Mists admission — source-only

Updated [contract](../specs/prefork-test-harness.md#retail-and-mists-target-eligibility), [system status](systems/prefork-test-harness.md#retailmists-target-admission-2026-10-10-bounded-mists-proof-cast-bar-red) and index. Retail/Mists capability and profile partitions inspected; unsupported manual capability rejection remains unverified. Saved old-target Cargo RED exit101 retained; no post-change GREEN. Historical Retail proofs and unverified non-Retail cases unchanged. Docs only; no code edits, builds, delegation or commit; integrated-source investigation untouched.

## [2026-10-09] audit | Auto-hide vendor source correction

[Canonical correction](investigations/patch-3-1-0-api-audit.md#auto-hide-source-correction--2026-10-09) retains sanitized cached Retail/Mists source paths/roles and supersedes Rust-only missing-driver claims. Integrated SSOT/index link the correction; runtime/native prerequisites unproved, historic buggy caveat preserved, no behavioral PASS. Proposed fixture/source014 RED tests unexecuted. Docs only; no source/AGENTS/tests/builds/push/operations/delegation; `.code-index.db*` preserved.

## [2026-10-09] audit | Settings, prefork, browser and timing boundaries

[Existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#settings-registration-trace--static-candidate-only): repeated growing-page control sort is static, not measured cause; no vendor optimization authorized. Recovered controlled prefork3/3 at96 remains distinct from generic21/21; original non-Retail target blocked by Retail gate, ordinary Mists not substitute. Current browser DOM/CDP access grants no HTTP/auth/remote acceptance. Timing6751 source/format/readability PASS, compilation PENDING; private report path retained. Sanitized findings only; no raw source/payload or long-ledger duplication.

Updated existing SSOT/index/log only; private inputs remain local. No source/AGENTS changes, tests/builds, push, operations or delegation; `.code-index.db*` preserved.

## [2026-10-09] audit | Saved Mists nameplate bounded proof retained

Updated [existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#saved-mists-nameplate-postaudit--bounded-pass-parent-open), index and log; retained sanitized report/aggregate with explicit identity/boundary correction, byte-identical original hash manifest and separate retention manifest. Submission revision `acfe6322f91cb936db2c41f263370e815dcdf37f`, NOT `53863d18e`. Saved compile/execute exit0, four tests/eight cases, jobs8; 3,839 tracked mappings equal during compile window only, not current-HEAD or execution-time cache seal. Original four NotFound records, warning, resource caveats and exclusions preserved; no native/full-profile credit, parent OPEN. Receipts October10 UTC/October9 US local. No raw payloads, source/AGENTS changes, tests/builds, push, deployment or delegation; `.code-index.db` variants preserved.

## [2026-10-09] audit | Saved 8e fullsuite comparison retained

Updated [existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#completed-saved-fullsuite-8e-comparison--fail-parent-open), index and log; retained three byte-identical sanitized files/46,411bytes, no raw streams.8e FAIL3 versus96 FAIL17: integration10,677/2, prefork2,324/1, library1,993/0,19 skips; two snapshots/Garrison persist.11 revised-fixture same-selector passes and3 passing replacements do not prove unchanged-contract repairs; zero new versus96. Runner discrepancy recorded without deployment authorization; later Mists/source epochs separate, current HEAD unproven, parent OPEN. Main-only docs lane; no source/AGENTS changes, tests/builds/delegation/operations/push; `.code-index.db` variants preserved.

## [2026-10-09] audit | Independent method source gates retained

[Metadata-snapshot SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#method-metadata-snapshots--independent-source-gates-only): byte-identical sanitized verifier report retained;31 gates, standard R31/P31/each C4/F9. Historical491 additions/96 removals differ from11,985 baseline rows. Shared second CanBe registrar/Forever transitive capability corrected;9cf/903 relevant code equals96. Handoff hashes seal original inspected pre-correction bytes, not current private reports. Source-only; no native/current runtime/full-suite acceptance, parent OPEN. Docs/report only; no source edits, builds/tests, delegation, operations or push.

## [2026-10-09] lint | Patch 1.0.0 broken audit links

Repointed two source-spec links and existing index/log audit references to the [canonical integrated SOURCE SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#final-literal-retail-pages--integrated-source-pass-only). Literal audit target and `<HOME>/.worktrees/wow-ui-sim-p100-page` are absent; original page remains readable at Git revision `f616d6481`, not duplicated here. Existing evidence/replay paths and SSOT section confirmed present. Original RED/GREEN/copied epochs and all859 UNPROVEN contracts unchanged; no model/native/parent credit or new requirements. Docs only; no source/snapshot edits, builds/tests/delegation/operations or push; `.code-index.db` preserved.

## [2026-10-09] ingest | Source gates and current live artifact

Updated [source-gate SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#missing-method-source-gates--shared-snapshot-safety-unresolved) and [provider SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#pi-provider-provenance--historical-aggregate-only) from three supplied handoffs. Retained sanitized conclusions only: current `785726…` live/installed match, historical `c39b…` separated; exact source/native and failure linkage unknowns explicit. Docs only; no new gates, private payloads/identities, source/snapshot edits, builds, delegation, operations or push.

## [2026-10-09] audit | Mists fixture and finite probe source verification

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#later-mists-oracle-and-finite-budget-probe--source-only-runtime-pending): independent source/format, fixture preservation, finite budgets, shared initialization and settle-helper checks complete; runtime pending. Initial-event scope only; quota errors not asserted absent, reset counters not startup totals. Retained pre-quota capture has zero successful EnhanceQoL handlers before first GroupTools failure; prior9,986,831 instructions unassigned. Private reports/streams remain local; docs-only, parent OPEN.

## [2026-10-09] audit | Completed fc824 bounded proof

Updated [proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#completed-fc824-bounded-proof--parent-open) and retained sanitized reports/aggregate with hashes. Supersedes scoped pending checkpoints only; later TOC SOURCE repairs await combined compile/GREEN. No execution, delegation, push, operations or raw/private retention; parent OPEN.

## [2026-10-09] audit | File-error diagnostics and count fixture

Updated [pipeline diagnostic SSOT](../addon-loading-pipeline.md#top-level-file-budget-diagnostics), [preserved RED/source status](investigations/integrated-source-and-factory-proof-2026-10-09.md#startup-file-budget-diagnostic--preserved-red-source-change-runtime-pending), and [count-fixture delta](investigations/integrated-source-and-factory-proof-2026-10-09.md#retailmists-count-fixture-delta--source-only-runtime-pending) for `fc824cb92`, `3a4f54da4`/`29307f243`. Runtime pending; compiler-running status is handoff only. Docs-only inspection, no builds/tests/delegation/operations or raw/private copies.

## [2026-10-09] audit | Required table hint and standalone Maw epoch — runtime pending

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#required-table-hint-and-standalone-maw-retirement--runtime-proof-pending): `693bac033` cached Retail/Forever required array hint, missing-hint rejection and four preserved empty/mutable cases; independent source/format report only. `ddc07fbd6` separate standalone Maw retirement selector; independent source report pending. Both runtime proofs PENDING existing queued compiler; older failures/native-four-case epoch unchanged. Docs only, no API/spec scope change, execution gates, operations, delegation or raw/private retention.

## [2026-10-09] ingest | Pi provider hashes and historical safe aggregate

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#pi-provider-provenance--historical-aggregate-only): installed/both main executable hashes match `c39b724b`; source revision UNPROVEN. Screened37 historical records:18 API server_error/cached-websocket failures with18 session retries, one aborted; last timestamp about16h48 before receipt. Synthetic/current-boot/emission cause, upstream cause, quota failure and current model configuration unproven. Derived aggregate/hash privacy manifest only; no raw payloads/IDs/credentials/messages. Historical diagnostics/deployment acceptance separate; main full goal OPEN. Docs/evidence only, no tests/builds/checks/network/operations/delegation/push.

## [2026-10-09] audit | Combined fixtures and secret round-trip — pending proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#combined-mawcharge-and-secret-round-trip-fixtures--proof-pending): inspected `1fb759a05` combined selector/epoch absence/explicit19750 charges and `f4480b993` public secret round-trip against active-cache FrameScript documentation. Old wrapper-call failure precedes getters; no VM/production security/getter changes or native blanket-call prohibition claimed. Earlier-profile baseline is not native history; RED epochs retained. `40d2` compile excludes `0769`/`1fb`/`f448`; later batch main-owned, five-case GREEN audit560 pending. No new PASS/spec/runtime credit, raw logs/private payload, tests/builds/checks/network/operations/delegation/push. Docs/proof SSOT/log only.

## [2026-10-09] ingest | Browser blocker resolved — bounded public-page proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#browser-readiness-handoff): sibling's user-requested permanent Chromium153/display21/existing-profile setup; fresh agent561 navigation200 and main URL/title/article snapshot establish readable Patch1.0.0 page without challenge. Public screenshot and small main RFB003.008/types[1] receipt retained; handshake is not authentication/framebuffer/remote viewer/tunnel proof. No operations or historical/native acceptance; six-case count unchanged pending independent audit.

## [2026-10-09] audit | Cooldown epoch and charge fixture proof pending

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#cooldown-epoch-and-explicit-charge-fixtures--bounded-epoch-proof): category spec matches epoch-gated initialization/unconditional publisher; charge commit is tests-only and matches existing explicit-input contract. Main-reported `40d2epochverification/marker-and-three-fixtures/20261009T233707Z` compiler exit0/source equal excludes later `0769f7b99`. Fixture GREEN awaits main results; no new coverage/source credit. Docs only; `.code-index.db` preserved.

## [2026-10-09] ingest | Bounded Lua/startup warning audit

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#luastartup-warning-audit--retained-diagnostics-startup-status-unproven): fresh Mists targeted-test epoch20261009T221327Z has seven distinct Lua headlines each twice, not occurrence totals; saved96 suite has13 presentations/five distinct messages. Six manifest deprecations separate; no current standalone clean startup or complete LoadResult warning summary. Stored/conditional loader warnings and lua-errors stderr suppression forbid zero-warning claims. Three byte-identical audit files/14,438bytes plus hash/privacy manifest retained; no raw logs copied, bounded credential review clear, local paths retained. Exact epochs unchanged; no cast-assertion causal/runtime-fix claim. Parent OPEN; docs/evidence only, no tests/builds/operations or other agents' source/fixture work touched.

## [2026-10-09] investigation | Retained Mists cast-parent diagnostics and callstack attribution correction

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-diagnostic-epoch--fail-native-oracle-conflict): new diagnostic one-case FAIL101, initial zero selection excluded; Cargo JSON success with compile OS exit unknown. Hidden cast state matches native AddManagedFrame early return; original parent oracle unresolved, no runtime fix/assertion weakening. Separate revision-bound line map corrects callstack failure to GetCallstackHeight. Twenty-six byte-identical files retained with privacy/provenance limits; lost prior receipts not reconstructed. Parent OPEN.

## [2026-10-09] ingest | Completed saved 96 fullsuite comparison

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#completed-saved-fullsuite-96-comparison--fail-parent-open) retains independent completed FAIL15+1+1, zero new exact failures against fixed3de/dd, all original fixtures/groups executed, exactEditMode3/3 formatter7/7 OnUpdate5/5 and manifest pass. Five disappeared identities absent-not-pass; conformance source-gated without individual transcripts; tooltip416.7 in400. Nine byte-identical comparison/public-CI files with SHA256/privacy manifest; CI96/7e8 success not runtime acceptance. Historical attempts immutable; lost recent /tmp Mists streams not reconstructed. Parent OPEN. Docs/evidence only, no execution gates or operations.

## [2026-10-09] fix | Generated constants manifest metrics

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#generated-file-metrics--stale-manifest-corrected-bounded-green) records exact0/1 RED and prior intentional fallback removal374c2c6c7. Only constants manifest byte/line/hash metrics updated to actual output; enums/Lua/discovery/method snapshots unchanged. Independent exact disk-reading GREEN1/1 at149795f16, identified unchanged artifact/test; twelve RED/GREEN/diff receipts retained. No regeneration/native proof.

## [2026-10-09] investigation | Current browser and Pi provenance gaps

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#browser-readiness-handoff) separates earlier readable-browser proof from later absentCDP/current loopbackVNC. Original launch/profile and current Pi source/live diagnostics provenance unresolved. Three read-only reports retained with bounded privacy limits. Interrupted capture cause remains unproven; no restart/deploy/model/provider change.

## [2026-10-09] ingest | Worker coordination and interrupted fixture proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#asynchronous-full-suite-worker--bounded-coordination-proof) records worker coordination3/3 and installed nextest flag acceptance ataa9004aca. EditMode formatting/source audit passes but GREEN0/3 executed; tooltip diagnostic predicates unchanged, RED/control0/2 executed after capture loss. Forty-five artifacts retained byte-identically with exclusion hashes and bounded privacy limits. No duplicate compile, actual full-suite, native or parent acceptance.

## [2026-10-09] ingest | ManagedAura native-phase bounded proof retained

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#managedaura--editmode--reproduced-failures-repairs-pending) records actual dcc101d85 fmt0/compile0/on_update_modes5/5, six manifest deprecations, preserved historical RED and initialized-template scheduling boundary. Twenty proof files/9,180,597 bytes retained byte-identically; bounded credential-pattern scan no matches, not exhaustive. Separate exact-SHA successful CI receipt credits enabled CI, not runtime. No visual aura/native/profile/full-suite/parent acceptance; no proof reruns, source/spec changes or operations.

## [2026-10-09] investigation | Patch 1.4.0 frozen literal SOURCE accounting

[Audit](investigations/patch-1-4-0-api-audit.md): frozen316397/3052898,2670bytes;34 literal rows/27 inventory/25 signatures/25 prose/6 headers/3 links/2 navigation/28 templates/32UNPROVEN contracts. Not a redirect; optional-unit/default/native limits explicit. Own SOURCE RED7/portableRED3 and default-byte/error captures retained; SOURCE GREEN7/7 at5c4bde798 with197 omission/count controls. Static single-argument AcceptBattlefieldPort candidate reported; no runtime/model/native credit. Original44-seal archive/copy SOURCE7/portable3 atedbe7d9a1 retained; separate category-reset correction RED3/GREEN3 at8bfc74ee9 with55 controls and sealed replay extension. Queued1.5.0 separately unapplied, main owns integration/independent acceptance.

## [2026-10-09] investigation | Patch 1.1.0 literal SOURCE audit

[Audit](investigations/patch-1-1-0-api-audit.md) retains own frozen identity/registry101 before derivation,15literal rows/11additions/13UNPROVEN contracts. Own SOURCE RED7/portableRED3; SOURCE GREEN7/7 at515c84bd6 with66occurrence omission controls, first fixture-order failure retained. Historical default generator0 entries/extractor106bytes/errors unchanged. Current GetCVarDefault genuine state/default-separation candidate reported, not executed; UnitRangedAttack has no independent skill/modifier model. Separate queued1.3/1.4/1.5; no invented1.2 pin. Fresh copied SOURCE7/portable3 at5b3aec985 replays own defaults/errors, rejects serialized ledger/log tampering and restores exact original bytes/map.50original seals/51-member64,435byte archive unchanged; later actual receipts separate. No runtime/shared-tool changes or parent acceptance.

## [2026-10-09] investigation | Patch 1.9.0 frozen redirect SOURCE audit

[Audit](investigations/patch-1-9-0-api-audit.md) records exact45byte frozen redirect, all literal/empty boundaries and precise UNPROVEN target contracts. Own SOURCE RED5+identityRED1 and portableRED3 retained; default bytes/errors captured, SOURCE GREEN6/6 at4e3807887; fresh copied SOURCE6/portable3/default-byte/error replay at011964fcb and both serialized ledger/log tamper rejection/exact restoration. Original30 seals/31-member51,931byte archive unchanged, later receipts separately retained. No runtime/shared-tool changes or foreign-history supersession; newer1.10.0 separately unapplied.

## [2026-10-09] investigation | Patch 1.7.0 frozen redirect SOURCE audit

[Audit](investigations/patch-1-7-0-api-audit.md): exact frozen456653/4390984 body/response/manifest-linked registry101 before derivation; literal redirect only. Own SOURCE RED6/portable RED3 and SOURCE GREEN6/6 at0718bd85b retained; copied validator/SOURCE6/portable3 at702ddca36 pass default-byte/error replay and both serialized tamper rejection/exact restorations.46 original seals/47-member55,573-byte archive unchanged; later actual receipts separate. No meaningful model/native subset; pending1.8.0 separate behind1.9.0, target research/main acceptance excluded.

## [2026-10-09] investigation | Mists wrapper proof capture incident

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#exact-startup-fixtures-retained-redgreen-epoch) links selected static preservation receipts and lost check-result evidence. No Mists type/runtime gate closed; no old process remained before one terminal capture retry. Process-list streams excluded from publication.

## [2026-10-09] ingest | Era1.13.2 and historical Retail redirect proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#era1132--three-historical-retail-redirects--bounded-pass) links exact current/copy SOURCE, portable, successor/receipt and six-transition storage proof with mutable-checkout epochs and retained warnings. 191 root/command artifacts retained; original maps unchanged. Adjacent target-gate defect and later configuration repair remain separate. Later pages and parent acceptance not credited.

## [2026-10-09] fix | Keep headless collection test independent of GUI

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#headless--gui-hittable-order-fixture--bounded-execution-proof) records optional-dependency errors and GUI-only block gating. Common headless order assertion retained; no rendering/runtime or assertion-value changes. Historical and enabled-GUI proof pending.

## [2026-10-09] fix | Restore adjacent Era target feature gate

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#era-standalone-target-gate--restoration) records the displaced NPC target guard and one-line restoration. New CVar guard and both test bodies unchanged; no original seals/proof epochs rewritten.

## [2026-10-09] fix | Historical TransmogSituation test epoch

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#historical-transmogsituation-fixture--exact-epoch-partial-proof-preserved) records an exact historical gate without changing assertions or runtime values. Different-test attribution and the unsupported BigDefensiveIconSize gate proposal rejected; targeted historical/current proof pending.

## [2026-10-09] investigation | Patch 1.10.1 frozen redirect SOURCE audit

[Audit](investigations/patch-1-10-1-api-audit.md) records exact own source identity and redirect boundary; own SOURCE RED5/portable RED3 retained, SOURCE GREEN5/5 at3c927000f; copied SOURCE5/5/portable3/3 atcb9c8e5d8, both serialized tamper rejection/exact restoration and default byte/error replay.29 original seals/archive unchanged, six later receipts separately sealed. Empty inventory is not parent meaningful-behavior/native closure; queued successors separate. No runtime/shared-tool edits.

## [2026-10-09] ingest | Retail TOC fixture independent proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#retail-toc-fixtures--bounded-pass-at-41f1abbeb) records three exact passing cases, formatting/compile/readability and actual concurrent docs-only epoch. 29 artifacts retained byte-for-byte; no reruns or full-suite/native/profile expansion.

## [2026-10-09] investigation | Prefork suite group counts reconciled

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#exact-startup-fixtures-retained-redgreen-epoch) now links saved-log evidence that all four migrated cases ran and passed. First summary counts only the base registry; no missing execution or failure-parser defect. Original comparison artifacts preserved; no tests rerun or reporting redesign.

## [2026-10-09] fix | Retail TOC fixture premises

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#retail-toc-fixtures--bounded-pass-at-41f1abbeb) records dependency filtering at metadata insertion and unsupported Classic-only Retail discovery. Three test assertions corrected; no loader/cache/vendor edits. Original failure epochs preserved; fresh targeted proof pending.

## [2026-10-09] investigation | Completed prefork migration suite failure comparison

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#exact-startup-fixtures-retained-redgreen-epoch) records completed `3de874658` FAIL versus `dd710c6fc`, unchanged failure identities, and an unresolved difference between prefork listing and full-suite totals. Independent comparison artifacts retained without rerunning tests; prior submission-only notes updated. Later fixture corrections remain distinct epochs.

## [2026-10-09] ingest | Era1.13.4/1.13.3 and fixture-correction proof

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#fixture-corrections--bounded-pass-at-9252c6cc9) links independent bounded results at `9252c6cc9` and 96 byte-identical top-level artifacts. Copied scratch subdirectories excluded; sealed originals remain separate. Environment keys and credential patterns inspected before retention. No reruns, production changes, full-suite acceptance or parent closure.

## [2026-10-09] ingest | Independent Era1.14.1/1.14.0 and Forever standalone epochs

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#era11411140-independent-bounded-epoch) retains Era SOURCE8/10, portable3/3 each, getter1/1 and unchanged160+10/92+5 seals. [Forever function gates](investigations/forever-cfg-failure-and-function-gates.md#independent-standalone-proof-epoch) retains3/3 ordered records/one-way environment isolation, two rejection results with one shared final snapshot, exact raw/public/legacy getter nil, fmt/manual readability PASS and14 warnings. Separate integrated `era1141-1140` and `forever-runtime` manifests bind95 files/1,449,178 bytes and14 files/933,071 bytes; all hashes match, original seals unchanged. Actual045e396b0 compiled scope equals requestedf611a6752; later SOURCE merges earn no latest prefork acceptance. Historical unproven epochs preserved. No tests/code edits/native/security/inbound-delivery/Retail restriction or migration credit; existing pages only, index unchanged.

## [2026-10-09] investigation | Patch 1.13.3 literal SOURCE accounting

[Audit](investigations/patch-1-13-3-api-audit.md): exact frozen identity and own backing-model assessment; SOURCE RED9/GREEN9 at63501af73 preserves27 literal inventory/22 default entries and existing extractor error,266 omissions. Existing current Era NPC absolute-health1/1 atbd091cd6d: three mutations, no runtime fix or historical/native/signature credit. Portable RED3/GREEN3 atde4a7912d: copied SOURCE9/default bytes/error and both serialized ledger/log rejection/restoration; own validator84unchanged seals. Original84map/archive preserved;12later receipt seals separate. All38full historical contracts UNPROVEN. Six vendor/seven headless warnings retained, no suppression/broad/final gates. Main integrates concurrent1.13.4 before1.13.3; no parent-goal closure.

## [2026-10-09] investigation | Patch 1.14.0 literal SOURCE accounting

[Audit](investigations/patch-1-14-0-api-audit.md): exact frozen identity verified before derivation; own SOURCE RED10/portable RED3 retained.723 inventory occurrences and every row/header/prose/template/link boundary accounted without invented defaults/aliases/models. SOURCE GREEN10/10 at66a5448b0:2983 omissions; portable GREEN3/3 at4e3739d4f: copied SOURCE10/validator, opt-in register/default extractor bytes and both serialized ledger/log rejection/restoration.92 original seals/map unchanged; five separate current receipt seals/93-member archive. Implementation committed before GREEN; zero runtime/model/native credit; main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.13.6 literal SOURCE accounting

[Audit](investigations/patch-1-13-6-api-audit.md): exact frozen manifest/response/body verified before derivation; own RED7 fixtures retained. Three publication-only CVar names and Naxxramas attribution have no local defaults/signatures/effects. Own historical defaults and ordered same-Era successor inputs retained, no foreign/linked expansion or runtime edits. SOURCE GREEN7/7 atd69734ceb with55 omission controls; portable GREEN3/3 at271ed3a03, copied SOURCE/default-byte replay and both serialized tamper rejections/exact restorations. Original88 seals/89-member archive immutable. Current two published/one absent getter rows remain identical across RED/GREEN; strict exact gap/equality GREEN1/1 at2d2659297, unchanged unknown-name control1/1 ate44841ae3. Narrow Entry/probe helper, raw getter functions, no model/native credit. Main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.15.0 literal SOURCE accounting

[Audit](investigations/patch-1-15-0-api-audit.md): exact source verified before derivation; own inputs and RED fixtures retained. Seasonal-rune namespace addition and distinct Wrath/Dragonflight claims fully accounted without linked/native/runtime proof. Own SOURCE GREEN10/10 atba551827d; portable GREEN3/3 ate6bf4be1c includes copied SOURCE/default-byte replay and serialized ledger/log rejection/exact restoration. Original64 seals unchanged, five separate current receipt seals and65-member archive. No runtime edits or final gates.

## [2026-10-09] investigation | Patch 1.15.4 literal subset SOURCE accounting

[Audit](investigations/patch-1-15-4-api-audit.md): pinned600355/6172581,439 bytes. Six literal rows/five UNPROVEN contracts/two headers, explicit unspecified retail subset attribution separate from Era successor chain. Own SOURCE RED9/portable RED3 retained; SOURCE GREEN9/9 at8bb569247. Portable GREEN3/3 atb6edd861e: copied SOURCE9/validator/default-byte replay; ledger/log seal tamper rejection and exact restoration. Original44 seals/701134 bytes/map/logs unchanged, six separate receipt seals and45-member archive. No runtime/model/native credit or shared-tool changes; main gates pending.

## [2026-10-09] integration | Separate source/factory and repaired Forever proof epochs

[Integrated source/factory receipts](investigations/integrated-source-and-factory-proof-2026-10-09.md) retained without rewriting historical seals. [Narrow discovery repair](investigations/narrow-validator-discovery-and-forever-cfg-repairs.md) historical 87/87 + 88/88; [Forever follow-up](investigations/forever-cfg-failure-and-function-gates.md) exact 1/1 configured pre-login state read after E0433/E0609, chat/removal/native proof absent and warnings retained. 2.4.x integration source proof at `dd710c6fc`: 18/18 fixtures, 170/170 default outcomes baseline-equal; recorded saved outputs 83/87 registers and 78/87 extracts with explicit inherited/no-provenance limits. Full suite at `dd710c6fc` submitted asynchronously; prior `614402d56` remains FAIL. No parent/native acceptance.
## [2026-10-09] investigation | Patch 1.15.5 literal SOURCE audit

[Audit](investigations/patch-1-15-5-api-audit.md): own frozen610284/6235411 accounting, SOURCE8/8 and portable3/3; original38 seals/logs immutable, copied replay/default byte match and ledger/log rejection/restoration receipts separate. Metadata/links produce zero API/model/native credit. Same-Era successor sources retained distinctly; main owns integration and final gates. No runtime/shared-tool/vendor edits, broad gates or operations.

## [2026-10-09] investigation | Patch 1.15.8 literal SOURCE audit

[Audit](investigations/patch-1-15-8-api-audit.md): frozen 686952/6778071, literal TOC11508; four nonblank rows, one header, two UNPROVEN diff contracts and unexpanded navigation. No local API/event/CVar/widget/command/signature/prose declarations. Literal page lacks client name; configured Era/Anniversary11507 and queued sibling1.15.9 Classic context separated from native/integration credit. Own SOURCE RED retained; GREEN8/8 at `384699f11`, original23 seals (660,202 bytes); at `b02477039` both serialized tamper rejections/restorations and fresh no-Git/target historical replay pass (24 members, five separate receipt seals). Main owns successor/native/integration; zero runtime/model/native credit. No runtime/shared-tool changes or final gates.
## [2026-10-09] investigation | Patch 1.15.7 frozen SOURCE accounting

[Audit](investigations/patch-1-15-7-api-audit.md): own p1157-page from2d83b9b808; frozen626071/6778069 hashes verified, four rows/three metadata/one UNPROVEN and two linked diff contracts fully literal. No declared API/signature/prose behavior or runtime/native measurement. Eight SOURCE fixtures RED/GREEN at `767c22561`; default generator flags[] produce empty inventory, not parity. Original28 input seals and compact29-member archive retained; pending1.15.8/1.15.9 only. At `ac1465079`, portable GREEN3/3 passes copied SOURCE8/default-byte replay and exact disk ledger/log seal rejection/restoration; original28/map unchanged. Later receipts separately sealed. Shared tools/vendor/cache untouched; main owns integration/final gates.

## [2026-10-09] documentation | Bounded retail 3.1.0/3.0.8/3.0.3/3.0.2 proof status

Updated only named audit/spec status paragraphs and index; immutable historical receipts/counts retained. Current proof SSOT: [3.1.0](investigations/patch-3-1-0-api-audit.md#main-successor-integration--2026-10-09), [3.0.8](investigations/patch-3-0-8-api-audit.md#main-successor-integration--2026-10-09), [3.0.3](investigations/patch-3-0-3-api-audit.md#main-successor-integration--2026-10-09), [3.0.2](investigations/patch-3-0-2-api-audit.md#main-successor-integration--2026-10-09), linking retained independent reports. Full suite `614402d56` remains FAIL with unchanged failure sets/zero new delta, not acceptance; passing exact sweeps do not cover latest HEAD. Recorded-option/default replay revisions stay explicit. 3.0.3 factory still UNMERGED; 3.0.2 factory pending; synchronization/all-behavior/native gates remain open. Docs-only at starting `cac924710`; no tests, checks, network or operations.
## [2026-10-09] investigation | Historical retail Patch 2.2.0 SOURCE audit

[Audit](investigations/patch-2-2-0-api-audit.md): frozen source/registry identity and literal accounting added; owned SOURCE RED5/5, shared generator/extractor unchanged. Initial implementation committed before targeted SOURCE GREEN5/5 at3045ccee9; historical replay/portable GREEN1/1 at4f7a2c797 with19seals, copied no-Git/no-target and two serialized ledger/log seal rejections/restorations. Archive317490bytes/max109178bytes; all native/model contracts UNPROVEN. Main owns integration/final gates.

## [2026-10-09] measurement | Separate Wrath 3.4.1 bare factory

[Current measurement](investigations/patch-3-4-1-api-audit.md#separate-current-factory-measurement--2026-10-09): `p341-factory` from `f95eed96e`; fresh 333 literal occurrences, discovery RED at `467acfa6e` (239 classifier matches/94 gaps), 15 separately published default-string differences (eight numeric-format-only/seven numeric differences). Only two actual 3.4.2 successor removals; 3.4.3 zero identities, no foreign-history credit. Bare Wrath38001, not native30401/loaded UI; event and Command-catalog limitations explicit. Original 19 historical seals/ledger/counts unchanged, no models/shims/runtime/vendor/cache edits. Exact receipts in fresh proof ledger; targeted GREEN 6/6 exit 0 at `da31b9ed1`, all 333 observations equal RED discovery; direct preservation checks all 19 original seals. No test-input change afterward. Main owns integration/native final gates.
## [2026-10-09] investigation | Retail 3.0.2 complete source accounting

[Audit](investigations/patch-3-0-2-api-audit.md) retains frozen 482353/4638841 in isolated p302-source from 864b4f7e4. 431 rows/373 inventory/80 prose/367 signatures/41 headers, no narrowing; 389 substantive rows UNPROVEN. Source parser RED/GREEN 4/4, opt-in defaults unchanged. Separate original inputs/gaps/ledger/code/logs and empty closures; at 6027d1349 parser/accounting GREEN 4/4 each, 1,292 omission rejections and four Git-free serialized tamper/restore controls pass. Original 36 seals plus one closure seal preserved; later GREEN logs have separate receipt seals. Actual retail 3.3.x/4.0.1 and ordered queued 3.0.3/3.0.8/3.1.0/3.2.0 inputs retained without Classic or native credit. Main owns integration/native acceptance.
## [2026-10-09] investigation | Patch 2.5.6 Classic/TBC SOURCE accounting

[Own audit](investigations/patch-2-5-6-api-audit.md): page 685353/revision 6778086 identity/hashes validated before copying; six rows/five metadata/one UNPROVEN transclusion. TOC 20506 separate from configured interfaces/manifests; Anniversary observed 11507, no unsupported-runtime inference or foreign supersession. Stock extractor rejects transclusion; own literal unexpanded marker adapter and historical snapshots preserve boundary without shared/runtime edits. Targeted RED retained; implementation committed before verification. SOURCE GREEN 9/9 and historical validator exit 0 at c77aab464 with 27 exact input seals; at 4db382e41, both serialized disk tamper seals reject and originals restore; fresh archive SOURCE replay exit 0 (30 historical inputs, 33 outer seals). Exact receipts/archive member mapping retained in own audit; no positive runtime/model/native closure. No broad/final/native gates; coordinator ownership retained.
## [2026-10-09] investigation | Patch 2.5.5 Classic/TBC SOURCE audit

Created [bounded audit](investigations/patch-2-5-5-api-audit.md) and own spec/ledger/evidence from validated frozen input. Literal client identity/TOC separated from actual configured interfaces; 2.5.6 retained pending integration with no supersession credit. No runtime/profile/shared-tool/cache/vendor/Wowless changes or broad/native/final gates. SOURCE GREEN 10/10 at `6566d762f`; at `4de916d8e` ledger/log tamper controls reject and restore exact bytes/hashes, fresh relocated replay exits 0 with 32 historical seals (35 outer). Linked audit/receipts retain exact scope; main integration/native gates remain separate.

## [2026-10-09] proof status | Retail 3.3.5/3.3.3 and Wrath 3.4.2 follow-up

## [2026-10-09] investigation | Patch 2.5.3 TBC Classic SOURCE contracts

[Audit](investigations/patch-2-5-3-api-audit.md): 103 rows/49 inventory/eight headers/one summary; 50 substantive contracts UNPROVEN, literal TOC20503 distinct from Anniversary11507. Targeted SOURCE GREEN 7/7 at `a2f9ca391`; serialized ledger/log tamper rejection and exact restoration, fresh isolated archive replay at `c3336abed` (39 original seals/40 members). Only pending 2.5.4/2.5.5/2.5.6 successors; no runtime/native/integration/final acceptance. Own spec/wiki/proof ledgers retained; main owns those gates.
## [2026-10-09] investigation | Patch 2.5.2 SOURCE contract accounting

[Audit](investigations/patch-2-5-2-api-audit.md): own isolated p252-source at f95eed96e; frozen source identity pinned before derivation. All 198 nonblank rows/145 occurrences/eight headers retained; 146 substantive rows UNPROVEN. Exact same-line pending references copied, no runtime/profile/shared-tool/native edit. Targeted RED retained at 3fbb148fa; SOURCE GREEN 7/7 and 54-seal validator at 9d42dda13. At 14447f7b2 serialized ledger/log tamper reject at exact seals and restore original bytes/hashes; fresh Git/target/current-tool/runtime-free replay passes 57 historical seals. Archive 283099 bytes/hash 195cbf204da5efba8dcfc94be1113e5c4d55a69df69bec94ee2dfaa9eb4431c5, outer 61 seals. Original tested bytes unchanged, no fixture rerun/broad/final gate. Main owns integration/native gates.
## [2026-10-09] investigation | TBC Classic 2.5.1 SOURCE accounting

[Audit](investigations/patch-2-5-1-api-audit.md) adds frozen identity/hash and registry boundary, 627 literal rows/573 occurrences/576 UNPROVEN contracts, linked-content limits and separate configured interfaces. Own source tests RED at `08a957127`; no runtime/profile/shared-tool/native/vendor/cache changes. SOURCE GREEN 9/9 at `985fd2c95`; validator PASS at `eb48b0fc6`; fresh Git/target/current-tool/runtime-free replay PASS at `c1391db3f`, 29 original seals unchanged, 30-member 272,042-byte archive. Serialized ledger/log tampering rejected at exact seals and originals restored. Main owns integration/native decisions; no broad/final gate or operational action.
## [2026-10-09] investigation | Historical retail 2.4.2 source/publication boundary

[Audit](investigations/patch-2-4-2-api-audit.md), [spec](../specs/patch-2-4-2-publication-sweep.md), [handoff](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/2.4.2-session-2026-10-09/handoff.md): isolated p242-source from f95eed96e; pinned 81145/803933 before code changes. Complete 53-ID literal source accounting; 2 factory publication / 44 pending / 7 metadata. Own source/accounting GREEN 2/2 each, retail factory/model GREEN 2/2 at acf89c976, negative 9 → 10. Sealed source/registry/code/parsers/logs replay under evidence-only fresh root and missing Git, serialized ledger/log/archive rejects and restored hashes reproduce, 1/1 at 576d4dcca and summary-exposing fbf655ef9. 23 originals/2,229 blobs; 151 default/78 recorded-option differential controls unchanged including inherited saved-output differences/errors. Current namespace currency behavior is separate from missing bare legacy global; no new model/alias/runtime changes. Exact queued retail overlap zero, actual 3.2.0 changed quest-link overlap only; no Classic supersession. No push/merge/deploy/delegation, broad/final gates or native acceptance; main owns integration.
## [2026-10-09] investigation | Independent historical Retail 2.4.0 accounting

[Audit](investigations/patch-2-4-0-api-audit.md) pins frozen page 73272/revision 6471380, preserving 50 references, all 99 nonblank lines and 46 signature boundaries. All 169 substantive contract IDs remain UNPROVEN; 26 metadata IDs, zero meaningful closures/current-runtime/native credit. Source GREEN 2/2; archived parser defaults equal base on 156 inputs; inherited recorded-output nonmatches retained. Fresh copied no-Git/no-target/no-current-source GREEN 3/3, nine serialized rejection/restoration controls, 432 original/three separate zero-closure seals. Main owns five queued Retail registers, integration/current publication/native gates. No operations, broad tests or final acceptance.
## [2026-10-09] investigation | Historical retail Patch 2.3.0 source accounting

[Audit](investigations/patch-2-3-0-api-audit.md): pinned manifest/101-page registry/response/body validated before copy; page-owned parser preserves mixed labels, UDPATED typo, NOTE behavior, rename endpoints and 82 unexpanded consolidated links without shared tool changes. Owned source fixtures 6/6 GREEN with 593 omission controls. Source-only counts/limits retained; no runtime/native/model/successor credit or broad/final gates. Source commit `766a7343c`; sealed control commit `ffda99b11`. Original/copied no-Git/no-target/no-cache replay exit 0, 22 seals/727040-byte archive; serialized ledger/log controls exit 1 at exact seals and restore original bytes/hashes. Exact receipts linked in audit; historical tested bytes unchanged.

## [2026-10-09] proof status | Retail 3.3.5/3.3.3 and Wrath 3.4.2 follow-up

Canonical `2b0a8caef`: [3.3.5](investigations/patch-3-3-5-api-audit.md#integrated-proof-status--2026-10-09) / [3.3.3](investigations/patch-3-3-3-api-audit.md#integrated-proof-status--2026-10-09) link independent 221 fresh historical/default+opt-in CLI PASS and current publication receipts. Original 25/22 seals unchanged; 124 rows 80/44 and 36 rows 25/11 unchanged. Actual successor inputs at `81ee0471d` / `7c8b423fb` have zero tuple and bare-symbol overlap. Historical headers/signatures/semantic/native gaps untouched; no model closure. [3.4.2 follow-up](investigations/patch-3-4-2-api-audit.md#integrated-proof-status--2026-10-09) retains aggregate compiler RED and whole-file Wrath guard boundary; at `f1adc06a5` retail prefork publication PASS 72/72, Mists `--tests` check exit 0, six inherited iced manifest warnings only/no non-vendor warnings. No runtime change or fresh 6/6 Wrath rerun. Verifier 224 review pending; main portable gate at `399263988` RUNNING, latest CI pending, old Garrison/prefork and inherited integration/lib failures unresolved. No parent/native/full handoff acceptance. Docs-only; no tests/gates run; historical captured claims/receipts unchanged.
## [2026-10-09] investigation | Historical retail Patch 3.0.8 source audit

[Audit](investigations/patch-3-0-8-api-audit.md): complete literal source/identity/signature/prose accounting, opt-in parser and no extractor change. 56 inventory / 226 ledger IDs; existing Frame empty-script hook subset only, zero new models. Own retail development GREEN 2/2, source 1/1, negative 34 → 35; inherited headless GUI registry compile failure retained, default-retail cases execute. Portable fixture GREEN 1/1 at `98800469b` validates 25 seals and all physical tamper/restoration controls with no Git/target/current-state dependency. Main owns queued retail successors, integration and native final gates; no Classic supersession, shims, runtime changes, broad gates, delegation or operations.

## [2026-10-09] integration | Wrath 3.4.3–3.4.0 bounded proof status

Owned specs/audits/index updated from queued to integrated: 3.4.3 `80a3fb104`, 3.4.2 `4137b59948`, 3.4.1 `4e3eee3b85`, 3.4.0 `9b932d3f89`. [3.4.3](investigations/patch-3-4-3-api-audit.md#integrated-proof-status--2026-10-09), [3.4.2](investigations/patch-3-4-2-api-audit.md#integrated-proof-status--2026-10-09), [3.4.1](investigations/patch-3-4-1-api-audit.md#integrated-proof-status--2026-10-09), [3.4.0](investigations/patch-3-4-0-api-audit.md#integrated-proof-status--2026-10-09) link retained reports/receipts. Original historical seals/log statements unchanged; independent replay seals 16/23/19/21, not rewritten historical 17-seal controls. Original 6/6 Wrath factory and 7/7, 8/8 source fixtures remain applicable; no fresh fixture rerun. Earlier 3.4.3 integrated portable gate PASS 70 clean/71 later is distinct from running global `p34x-p33x-portable-gate` at `399263988`. Aggregate default-retail prefork/Mists integration E0432 RED prompted main guard `f1adc06a5`; v2 retail/Mists jobs still running without PASS. Latest CI pending; inherited Garrison/prefork, integration/lib failures remain. No 3.4.1/3.4.0 factory measurements, loaded UI/native completion or full handoff claim. 3.4.2 readability findings deferred adjacent cleanup. Docs only; no tests/gates run.

## [2026-10-09] maintenance | Wrath 3.4.3 bounded independent replay

[Audit](investigations/patch-3-4-3-api-audit.md#independent-bounded-replay--2026-10-09): verifier 216 reports fresh historical replay PASS, 16 seals/seven rows/five metadata/two UNPROVEN summary contracts; zero explicit API/runtime observations. Original 48ab8e1c3 sealed inputs and profile-observation bytes unchanged; retained 7/7 GREEN/tamper evidence remains applicable to source accounting only. Cache-marker nuance clarified; actual Wrath 38001 architecture differs from native Classic 30403. No linked reconstruction, retail/Cata supersession or native/current-runtime/positive empty-API parity. Docs-only; main shared portable gate, actual-master integration and CI pending, no full handoff completion claim.

## [2026-10-09] evidence | Historical retail Patch 3.3.3 portability

[Audit](investigations/patch-3-3-3-api-audit.md#portable-historical-evidence): own fresh-process detached historical fixture GREEN 1/1 at `e8905b8f3`. Eight serialized tamper controls reject and restore exact bytes; missing historical gaps reject; synthetic current closures do not rewrite 113 original IDs / 11 original gaps. No Git/target/current-file dependency. Main owns integration/final gates; no native parity/new model/retirement claim.

## [2026-10-09] investigation | Historical retail Patch 3.3.3 accounting

[Audit](investigations/patch-3-3-3-api-audit.md): own publication/pet scalar GREEN 2/2 at `ddfaa9d45`; 25 publication matches, 11 gaps, three prose limits, 36 signatures with one bounded existing scalar read. Complete 113-ID ledger; no new model or retirement. Negative 11 → 12 rejected. Frozen 22 source/log/accounting inputs and compact 68-retail-successor archive; portable validator fixture RED, replay pending implementation commit. No broad gate, integration or deployment.

## [2026-10-09] investigation | Historical retail Patch 3.3.3 source format

[Audit](investigations/patch-3-3-3-api-audit.md): manifest identity/content/hashes validated before copying revision 2531935. Opt-in heading parser preserves 36 inventory occurrences and annotations; two RED source fixtures fail on the missing flag. No runtime/vendor/Classic change; bounded development proof pending.

## [2026-10-09] investigation | Retail Patch 3.1.0 bounded source audit

[Audit](investigations/patch-3-1-0-api-audit.md) retains 110 inventory/189 raw/189 extract/33 fragment rows, 521 IDs. Original publication 49/61 and negative 62 sealed with 36 inputs/128 snapshots/five exact revision pins; fresh replay/tamper fixtures 2/2. Reused real player-facing state getter on retail: concrete 0/π÷2/π and one-return proof 1/1; current publication 51/59, negative 60, current statuses 53/141/327. Parser and original/current byte accounting 3/3; 151 prior outputs unchanged. Headless compilation/iced warnings retained, no broad/profile/final gates. Native/default/controller/security limits and queued retail successor integration remain main-owned; no vendor/cache edits or operations.

## [2026-10-09] maintenance | Patch 4.2.0 proof boundaries

[Audit status](investigations/patch-4-2-0-api-audit.md#integrated-proof-status--2026-10-09) links coordinator-owned integrated receipts and historical archive replay without rewriting original evidence. Model placement clarified in [Lua API](../lua-api.md); successor cross-links added. Portability/verifier remain pending; no final/CI/full-suite acceptance claim. Docs-only update.

## [2026-10-09] integration accounting | Patch 4.2.0 successors

[Audit](investigations/patch-4-2-0-api-audit.md#integrated-successors): actual 4.3.0/4.3.4 registers resolve only `EJ_SetDifficultyByMask` via later removal. Current 35 matches/30 gaps; historical 34/31 observations and 32-gap negative unchanged. Accounting fixtures 6/6; integrated runtime/portability acceptance pending. No new behavior or native parity credit.

## [2026-10-09] measurement | Patch 3.4.2 bare Wrath factory

[Audit](investigations/patch-3-4-2-api-audit.md#current-bare-simulator-factory-measurement): unchanged inventory measured directly in standalone `WowLuaEnv::new`, `sound,gui,casc,client-wrath`, simulator interface 38001 rather than source 30402. Exact 155 observations: 72 publication-direction matches/83 mismatches; 11 published CVar defaults match, TargetAutoLock differs, 14 added registrations absent. All 18 widgets construct; event acceptance deliberately nondiscriminating. Shared test classifier adds Wrath only; no generator/runtime/native/vendor changes. Separate current evidence and ledger preserve all historical source bytes/23 seals. Targeted classifier and exact-gap RED retained; parent owns broad/profile/final gates.

## [2026-10-09] ingest | Patch 3.4.2 Wrath Classic source inventory

[Audit](investigations/patch-3-4-2-api-audit.md): frozen identity/hashes validated before copy; 155 explicit inventory/208 nonblank rows, two substantive summaries and all CVar fields retained. Shared tooling lacks Wrath publication classification, so no retail stand-in or runtime claim. Actual 3.4.3 successor retained reference-only; integration queued after it. Targeted derived-accounting RED fails as expected; owned serialized fixtures GREEN 10/10 at 4429022ea. Historical replay/extraction pass at f9905c3a3; own serialized ledger/GREEN-log tamper controls reject exact seals and restore bytes. Compact 23-input historical evidence; all runtime/native measurements remain unperformed. No runtime/vendor/shared-tool changes.

## [2026-10-09] ingest | Patch 3.4.1 Wrath Classic frozen source accounting

[Audit](investigations/patch-3-4-1-api-audit.md): verified literal identity/hash before copy; 333 inventory/376 raw rows, two prose limits, 211 absent signatures, 62 literal CVar defaults. Headers 146/65, 35/9, 63/15 reconcile; CVar added includes LogFps command. Own serialized source-accounting RED then GREEN 7/7; exact extraction and sealed historical replay exit 0. No native/runtime publication, behavior or removal proof; no runtime/vendor/cache edits or broad/final gate. At `e6ed237fa`, serialized ledger/log controls exit 1 at exact seals, restore/hash-check originals; relocated archive replay exits 0 without Git, retaining full member hashes. Parent integrates after separate 3.4.2.

## [2026-10-09] maintenance | Patch 4.3.4 modeled client clock

[Audit](investigations/patch-4-3-4-api-audit.md#coordinator-client-clock-model): retail-only `GetSessionTime` uses existing client-state elapsed clock; primary API 254254/revision 6809914 supplies numeric seconds/client-open origin, not locale gating or integer granularity. Behavioral RED nil-call, GREEN 2/2 at `160f8209c`; binding/tests unchanged at `575a93e30`. Current six-gap fixture distinguished from sealed historical seven-gap evidence. No native uptime equivalence or global acceptance claim; broader publication/Mists/check/build gates remain coordinator-owned and pending. Docs-only update.

## [2026-10-09] ingest | Patch 4.3.4 pinned source

[Audit](investigations/patch-4-3-4-api-audit.md): complete default-parser inventory (10 additions, one removal), one metadata context, zero prose/signatures; full caller scans retained. Registered own retail discovery case with actual 5.0.1/5.0.4 successors; no runtime changes. Targeted discovery RED at 5c3bccdf7: seven gaps, three superseded removals, one absence. Reviewed fixture/precise model limits recorded before GREEN; coordinator owns final gates.

## [2026-10-09] ingest | Wrath Classic Patch 3.4.3 source audit

[Audit](investigations/patch-3-4-3-api-audit.md): frozen identity/hash validated before copying; seven rows, five metadata/two UNPROVEN prose limits. Supported Wrath profile and 42 historical cache entries (including one empty `.missing` marker, not 42 usable documentation payloads) observed separately from source TOC 30403/configured 38001; no runtime/native or unsupported-client claim. Existing extractor flags reused, own historical tools sealed, no linked-page or shared-classifier expansion. Targeted RED recorded; GREEN 7/7 plus extraction/source replay pass at 84274cf67. Sealed proof-log tampering rejected and bytes restored; receipt/docs-only additions preserve tested source/tool/validator scope. Broad gates remain main-owned.

## [2026-10-08] maintenance | Compact patch-audit evidence

[Portability investigation](investigations/patch-audit-validator-portability.md): seven rebase mappings reduced from 179,843,580 to 1,306,144 bytes using tree/blob pins, exact sparse inventory reconstruction and retained historical exceptions; four mappings without `pinned_inputs` unchanged. Subsequent-rebase labels resolve through master-ancestor snapshots, with missing bytes/patches hash-preserved. Gate at `e434bdf22` PASS: clean 52/52, later audit 53/53, no evidence file over 5 MB. All eight tool-test files pass (105 tests). Tampered recorded `src` tree rejected by both artifact seal and tree-content check; restored validator PASS. Reachable-only clone passes all 14 affected entrypoints with 166 absent historical-commit checks. Only changed artifact seals refreshed; original large mappings remain at `a82b8eb1c`. Index unchanged; existing log bytes preserved; no runtime/vendor edits, bytecode caches, push, merge or delegation.

## [2026-10-08] investigation | Retail Patch 5.0.4 API audit

## [2026-10-09] investigation | Retail Patch 5.0.4 API audit

[Audit](investigations/patch-5-0-4-api-audit.md): bounded 626-occurrence discovery and 704-ID accounting; one concrete pet-type read with RED/GREEN, no retirement. Exact gaps, full consumer scans, pinned successors and compressed retail results retained. Bounded acceptance complete: retail sweeps 63/63, own prefork/bare 2/1, affected integration/prefork 36/7, namespace lib 24, Mists controls/state read 6/1, Python 101, format/default+Mists checks and startup `[]` pass. Negative 159 → 160; source/log tampering rejected and restored. Portable gate at 2ffcc12e0 passes 57/57 clean and 58/58 later audit, zero failures. Coordinator owns integration/migration/CI; no push or merge.

## [2026-10-08] integration | Patch 5.5.4 Mists Classic API audit

[Audit](investigations/patch-5-5-4-api-audit.md): rebased onto bebcc5830; nine commit mappings and 188 historical artifacts preserved. All 9,740 observations on 55 retail pages equal master; both sweeps 56/56, Mists 2/2 and retail line controls 3/3 pass. Mists check has zero non-vendor warnings; format and 87 Python fixtures pass. All 56 registers/53 extracts reproduce with three exact inherited failures. Rerun negative rejects 1 → 0 rows; 38 pinned prior validators pass. SharedXML-only/empty-inventory coverage limits retained. Portable gate passes 40/40 clean and 41/41 later; both validators pass with all nine original commits absent, and both own-log tamper controls fail as required.

## [2026-10-08] investigation | Patch 5.5.4 Mists Classic API audit

[Audit](investigations/patch-5-5-4-api-audit.md): revision 6778083, resources-only stub: zero inventory/four metadata IDs. Mists Classic TOC 50504, separate from the retail chain; prefork requires retail, so Mists uses profile-aware integration loading. No modeled gaps or retirements. 52 retail sweep/factory cases, 2 Mists cases, 3 line controls, 82 Python fixtures and non-vendor warning-clean Mists/format checks pass; 9,051 retail observations unchanged. Full-Game preload self-anchor failure retained; SharedXML scope explicit. Portable gates pass 32/32 clean and 33/33 with synthetic later audit; own tamper rejected.

## [2026-10-08] integration | Retail Patch 5.4.7 API audit

[Audit](investigations/patch-5-4-7-api-audit.md): merged 5.4.8/6.0.1 registers applied against bebcc5830. Nine observations and two gaps unchanged; no supersession replacements. Sweep/factory 57/57 and own prefork 2/2 pass; integration filter selects no cases. 56 registers/53 extracts reproduce, three inherited failures unchanged. Ten own commits and one external pin mapped; historical invariants replay from preserved bytes. All 55 other pages equal fresh master. Negative 2 → 3, Python 85/85, Mists/format and 38 prior validators pass. Portability PASS at e65d0f2fb: clean 40/40, synthetic later audit 41/41; zero failures.

## [2026-10-08] investigation | Retail Patch 5.4.7 API audit

[Audit](investigations/patch-5-4-7-api-audit.md): pageid 549368 revision 5298169, linked retail TOC 50400; 19 IDs, two upgrade-event gaps and three chat-prose limits. Existing backing behavior passes, no retirements/runtime/tool/vendor changes. Sweeps/factory 55/55, scoped cases 2/3/1/1, Python 84/84, Mists/format, negative 2 → 3 and 54 register/51 extract reproductions pass (three inherited failures unchanged). Gate PASS clean 36/36, later 37/37; tampering rejected. Wiki preserved without shrinkage.

## [2026-10-08] investigation | Patch 5.4.2 retail API audit

[Audit](investigations/patch-5-4-2-api-audit.md): pageid 262849 revision 2543251; parent TOC 50400/build 17688 confirms December 2013 retail, not Classic. All 68 inventory/17 extract IDs retained; 39 publication gaps precisely pending, current enum aliases and explicit roster backing bounded; historical values pending. No new models, retirements or shims; queued 5.4.7/5.4.8 placeholders precede 6.0.1/6.0.2. Sweeps 56/56, own 3/3, guild 22/22, sliders 15/15, 86 Python fixtures, format/Mists pass; 55 registers/52 extracts reproduce with three unchanged inherited failures. Negative 39 → 40; portability gate PASS 37/37 clean and 38/38 later-audit; own-log tampering rejected.

## [2026-10-08] integration | Patch 6.2.4 API audit

[Audit](investigations/patch-6-2-4-api-audit.md): merged 7.0.1/7.0.3 registers integrated on master 846a30663; own zero gaps and seven pending historical contracts unchanged. All 50 sweep/factory cases pass; all 48 other pages match exact master observations. 49 registers / 46 extracts reproduce, three inherited failures retained. Negative 0 → 1, identity/BN regressions, 32/36/8 fixtures and format/Mists checks pass; 32 historical/integrated validators pass. Historical artifacts preserved. Rebase onto 15b417367 supersedes the four-file 7.0.3 allowlist; durable ten-commit mapping and 30 pinned-master validators pass. Fresh sweeps 50/50 and 1/1, fixtures 32/36/8 and format pass.

## [2026-10-08] investigation | Patch 6.2.0 API audit

Pinned parent page 149103/1460518: zero inventory, eleven accounted extract rows. Retail spell-link cost omission was modeled (superseded on 2026-11-04 by [WM98 eligibility](../specs/spell-tooltip-cost.md)); two item-link contracts recorded pending. All targeted tests, fixtures, format/Mists and matching addons-enabled startup [] pass; 49 registers/46 extracts reproduce, three inherited failures. Thirty prior validators plus own portable gate pass; no retirements. Wiki files preserved without shrinkage.

## [2026-10-08] investigation | Patch 6.1.0 API audit

[Audit](investigations/patch-6-1-0-api-audit.md): pinned revision 1216027; four inventory/fourteen extract IDs, one retained SendChatMessage publication gap, eight substantive extract limits and no retirements or runtime shims. Automated diff retained unexpanded; ordered 6.2.0/6.2.2/6.2.4 placeholders. 50 sweep/factory cases, 8/6/1 scoped recap/legacy cases, 32/36/8 Python fixtures, 49 register reproductions, format/Mists and all 30 prior validators pass; own validator passes locally, in a clean checkout and after synthetic later changes, and rejects own-log tampering. Master clean/later-audit validator gate also passes (27/28).

## [2026-10-08] investigation | Patch 7.0.1 redirect audit

[Audit](investigations/patch-7-0-1-api-audit.md): pageid 336026 revision 3241525 redirects to 7.0.3; zero API entries, one metadata-only ID, no retirements or runtime changes. 48/48 sweep/factory cases, fixtures 30/34/8, format/Mists and 28 validators pass; 47 registers/44 extracts reproduce with three inherited failures. Independent-clone expanded-scope/tamper portability proof passes.

## [2026-10-08] investigation | Patch 6.2.4 API audit

[Audit](investigations/patch-6-2-4-api-audit.md): revision 2072181, 35 inventory/46 extract IDs, zero publication gaps after 8.2.5 supersession; current parent/game backing bounded, seven historical/model rows pending. No runtime retirements. Whole-word grep scans and master/p703 re-addition checks retained. 48 sweep/factory cases, targeted 1/1/11/3 tests, fixtures 31/35/8, format/Mists and 27 prior validators pass; 47 registers/44 extracts reproduce with three unchanged inherited failures. Own validator and all 28 relocated validators pass; expanded audit/wiki scope passes, own/prior-source tampering fails.

## [2026-10-08] investigation | Patch 7.1.0 API audit

Pinned 3742660; ten inventory/twenty-one extract IDs. Publication discovery passes; custom intrinsic gap retained, no retirement. Added [audit](investigations/patch-7-1-0-api-audit.md), bounded probes and opt-in generator. Forty-five sweeps plus factory, scoped tests, fixtures, format/Mists and 22 validators pass; 45 registers/42 extracts reproduce, three inherited failures unchanged.

## [2026-10-08] investigation | Patch 7.2.5

[Audit](investigations/patch-7-2-5-api-audit.md): page 448509 revision 4311256; all 28 IDs accounted. Three real garrison queries; three exact gaps, no retirements. 43 sweeps plus factory, own bare/cached and garrison/anima callers, Python fixtures, format/Mists check and startup pass; cached explicit-load failure reproduced on base and retained. Reproduction preserves 219 inputs/92 modes; three inherited extract failures. All twenty validators and own checkout/later-scope/tamper proof pass. Index/log preserved.

## [2026-10-08] integration | Patch 8.1.0 API audit

## 2026-10-08 — Patch 7.3.2 API audit

Pinned page 230850/revision 6200179. [Audit](investigations/patch-7-3-2-api-audit.md) accounts for seven identities and closes two insecure session-action gaps with a retail active-stack taint gate. No retirements; complete grep scans retained. All 41 sweeps plus factory, scoped regressions, Mists check, format and 18 validators pass; relocation/tamper proof passes. Native-policy/countdown and inherited extract boundaries remain explicit.


[Audit](investigations/patch-8-1-0-api-audit.md): real 8.1.5/8.2.0 registers, ReportPlayer/gxMTOpaque supersessions close two own gaps (60 → 58); later pages unchanged. Forty registers reproduce, three inherited extract failures unchanged. Forty sweeps plus factory, 58 → 59 negative control, requested provider/calendar/map regressions, Python fixtures, format and warning-clean non-vendor Mists check pass. All seventeen validators pass with pinned historical scopes and exact replacement checks; relocated validation rejects protected-input drift. Cached filter rejection split without reducing coverage; obsolete source-name ban replaced by provider-composition behavior.

## [2026-10-08] ingest | Patch 8.0.1 API audit

Recorded [audit](investigations/patch-8-0-1-api-audit.md), source ledger, retirement scans and targeted receipts; preserved repaired wiki index/log from ee7aebea7 before adding this entry.

## [2026-10-08] ingest | Patch 8.1.5 API audit

[Audit](investigations/patch-8-1-5-api-audit.md): pinned current revision 3789732; exhaustive 85-ID accounting, one modeled toy-fanfare producer and twelve consumer-free retirements. 24 exact publication gaps retained. Integrated after 8.2.0: real 8.2.0 register in `later_registers`, no gap changes, refreshed negative control and runtime receipts; all sixteen retained validators pass.

## [2026-10-08] investigation | Historical audit validator portability

[Portability](investigations/patch-audit-validator-portability.md): per-validator causes, exact authorized later blobs, pinned historical scope and read-only proof boundary; 8.1.5/8.2.0 historical scopes added.

## [2026-10-08] investigation | Prefork migration batch 3

[Test-suite performance](investigations/test-suite-performance.md): 25 cases moved with exact assertions and retained non-retail/shared KEEP fixtures; four deferrals preserve distinct startup/keybind boundaries. Cast-bar and both chat editbox equivalence probes fail in prefork but pass unchanged on master; originals restored. All 25 moved cases pass; 65 KEEP cases and all four deferrals pass; integration listing excludes exactly the 25 moved names. Format and final Mists tests-check pass with zero non-vendor warnings at test-source revision `26e2c5a67`.

## [2026-10-08] investigation | Prefork migration batch 2

[Test-suite performance](investigations/test-suite-performance.md): 38 ADAPT publication/load cases moved across seven modules with unchanged assertions, per-module fixture equivalence and retained non-retail Plunderstorm wrappers. All 38 prefork cases pass; integration listing excludes all 38; format and Mists tests-check pass with zero non-vendor warnings at `331515ca9`. No batch-2 deferrals or vendor changes.
## [2026-10-08] evidence | 8.2.5 page audit

[Audit](investigations/patch-8-2-5-api-audit.md): resumed/rebased p825-page, installed actual 8.3.0 supersession register, retained both opt-in parser behaviors and fixed duplicate extractor CLI option with RED/GREEN. All 216 IDs accounted; fourteen retail-only absence closures, 61 exact publication gaps and four prose contracts pending. All 37 sweeps plus factory, one-ID negative control, bare/cached/Mists lookup and scoped regressions, 49 fixtures, format/default/Mists checks and exit-0 startup `[]` pass. Validator derives counts from files; 37 registers reproduce, 72 prior extraction outcomes preserved, three inherited extract failures unchanged. Single 9.2.5 ReportPosting row closes (34 → 33 gaps); all other rebased inputs unchanged. Whole-word scans use grep because rg is unavailable; outputs untruncated. No cwd changes, agents, push, merge, full suite or vendor-source edits. Older-page enumeration ends at 1.0.0.
## [2026-10-08] evidence | 8.2.0 API page audit

[Audit](investigations/patch-8-2-0-api-audit.md): all 223 IDs accounted. Opt-in legacy-caption parsing retains repeated handler/command tables and API prose. Modeled voice ducking, retired one unused retail widget query after untruncated whole-word grep scans, corrected colon-qualified handler probe. 59 inventory gaps / ten prose contracts remain precise recorded-problematic cases. 37 sweeps plus factory, targeted affected tests, negative control, 48 Python fixtures, format/default/Mists checks and startup `[]` pass; dynamic validator passes. 188 prior inputs / 74 extract outcomes preserved, all 37 registers reproduce; three inherited saved-extract failures unchanged. 8.2.5 placeholder reserved; no p825 worktree, vendor/cache/Wowless, agents, push, merge or full-suite actions.

## [2026-10-08] evidence | 9.0.1 page audit

[Audit](investigations/patch-9-0-1-api-audit.md): all 894 IDs accounted, opt-in spaced-heading deprecated-table retention, eleven retail-only retirements and 273 exact retained gaps. All 33 publication sweeps plus factory, one-ID negative control, bare/cached/Mists lookup, format/default/Mists checks and exit-0 startup `[]` pass. Prior inputs/outcomes unchanged; all 33 registers reproduce. Eleven retained-gap intersections with read-only 9.0.2 snapshot; main-thread placeholder awaits integration. No agents, push, merge, vendor/cache/Wowless or sibling working-file edits.

## [2026-10-07] evidence | 9.1.0 API audit

[Audit](investigations/patch-9-1-0-api-audit.md): all 192 IDs accounted; opt-in plain Scripts label recovery, 21 bounded retirements and 53 exact publication gaps. Post-load tooltip re-registration reproduced and epoch-gated; current-scope sweep, negative-control, bare/cached/Mists, format/default/Mists-check and exit-0 startup `[]` proof retained. Earlier 153 inputs/58 mode outcomes and all 30 register reproductions preserved. Read-only 9.1.5 comparison identifies two likely gap supersessions; placeholder reserved for integrating main thread. No agents, push, merge, vendor/cache or sibling working-file edits.

## [2026-10-07] evidence | 9.2.5 API audit

[Audit](investigations/patch-9-2-5-api-audit.md): revision 2301036, all 220 IDs accounted, warning/inline-structure/CVar-default boundaries recovered, nine retail retirements and 34 exact retained publication gaps. All 28 sweeps plus factory, exact 34 → 35 negative control, behavioral/cached/Mists/report regressions, 38 fixtures, format/default/Mists checks and exit-0 startup `[]` pass. Existing 143 inputs and 54 mode outcomes unchanged; all substantive extract contracts remain pending. Initial relative artifact writes briefly reached canonical cwd, immediately restored and documented; tracked canonical/vendor/cache files unchanged. No agents, push or merge.

## [2026-10-07] evidence | 9.2.7 API audit

[Audit](investigations/patch-9-2-7-api-audit.md): revision 5227425, 27 accounted IDs, event-only extraction fix, three publication OK / zero gaps. All 27 sweeps plus factory, exact negative control, 34 fixtures, format/default/Mists checks and startup `[]` pass. Fourteen extract contracts and payload semantics remain unproved; 138 prior inputs / 52 mode outcomes preserved. No runtime API retirement, classic/vendor/cache edit, agents, push or merge.

## [2026-10-07] evidence | 10.0.0 page audit

[Audit](investigations/patch-10-0-0-api-audit.md): 1,082 unique IDs, 466/639 publication OK, 173 precise retained gaps and all extract behavior pending. Corrected markup/shared-reference/factory boundaries; 26 current-scope sweep proofs, exact 173 → 174 negative control, helper regressions, format/default/Mists checks and exit-0 startup `[]`. Prior sources/registers/ledgers/gaps and extraction outcomes unchanged; no runtime/vendor/classic/canonical edits.

## [2026-10-07] investigation | Test-suite performance

[Test-suite performance](investigations/test-suite-performance.md): isolated nextest baseline (integration 45 min on 4 workers; 78% of test time in ~1.7k tests taking >=1s), ranked deletion candidates (source-shape fluff ~1.7s total), publication sweeps moved to the prefork harness (128.8s -> 18.1s, identical results), unapproved sharded CI design kept on branch `test-perf`.

## [2026-10-07] evidence | 10.0.2 page audit

[Audit](investigations/patch-10-0-2-api-audit.md): 583 unique IDs, 267/416 publication OK, twenty bounded retirements, 149 exact gaps, 156 substantive extract rows pending. All 25 isolated sweeps, negative control, cached prefork, Mists preservation/check and startup `[]` pass; prior inputs and extract outcomes unchanged.

## [2026-10-07] evidence | 10.1.0 page audit

[Audit](investigations/patch-10-1-0-api-audit.md) accounts for revision 2236681, 129 inventory + 287 extract occurrences, ten unused retail-only namespace retirements and 36 exact publication gaps. Level-two Structures extraction omission reproduced and fixed; all prior extraction-mode results preserved. Twenty-two isolated sweeps, exact 36 → 37 negative control, behavior/cached-prefork proof, format/default/Mists checks and exit-0 startup `[]` pass. All 416 IDs accounted; 134 prior inputs preserved. Substantive extract contracts remain pending; no vendor/classic/canonical working-file changes or sibling target reuse.

## [2026-10-07] evidence | 10.1.5 page audit

[Audit](investigations/patch-10-1-5-api-audit.md) retains revision 3807695, 101 inventory / 98 extract rows, level-two heading fixtures and two retail-only retirements. Thirty-two exact gaps and one historical default mismatch remain. Twenty isolated sweeps, exact negative control, retirement/regression/prefork proof, Mists warning boundary and exit-0 startup `[]` pass. All 199 IDs accounted; 122 prior inputs preserved.

## [2026-10-07] evidence | 10.2.5 page audit

## [2026-10-07] evidence | 10.1.7 page audit

[Audit](investigations/patch-10-1-7-api-audit.md) accounts for 48 inventory + 55 extract occurrences, stale header counts, fourteen retained publication gaps and omitted runtime XML template attributes. Nineteen isolated sweeps, exact negative control, behavior/cached prefork, Mists tests check zero non-vendor warnings and exit-0 startup [] pass; 116 later inputs preserved.


[Audit](investigations/patch-10-2-5-api-audit.md) retains revision 5993852, 59 inventory and 356 extract occurrences. Exact fourteen gaps reviewed; animation probe corrected without endpoint credit, verbatim Lua/XML retention added. Seventeen isolated sweeps, factory RED/GREEN, cached color-picker prefork, exact 14 → 15 negative control, Mists warning boundary and exit-0 startup `[]` pass. Artifact validation confirms all 415 IDs and 101 preserved later inputs. No runtime/vendor/classic changes; no predicted 10.2.6 gap supersession.

## [2026-10-07] evidence | 10.2.0 page audit

[Audit](investigations/patch-10-2-0-api-audit.md) retains revision 6473470 and all 284 source IDs. Eight retail-only retirements and two corrected Object probes close ten discovery gaps; ClearParentKey gains bounded state behavior. Thirty exact publication gaps, five numeric-equal default-format mismatches and 116 substantive extract contracts remain pending. Eighteen isolated sweeps, RED/GREEN, exact 30 → 31 negative control, new cached Game prefork, existing parent-key cases, format/Mists check and exit-0 startup `[]` pass at their recorded scopes. Twenty parser/extractor fixtures and eighteen byte-identical registers pass; 102 later inputs preserved. Read-only 10.2.5 register has no add/remove intersection with retained gaps. No vendor edits, sibling target reuse, agents/models, full suite, push or merge.

## [2026-10-07] evidence | 11.0.0 page audit

[Audit](investigations/patch-11-0-0-api-audit.md) retains revision 6726780 and all 842 source IDs. Nine namespace retirements close bounded absence gaps; 166 publication gaps and 328 substantive extract occurrences retain exact contract/proof boundaries. Fifteen isolated sweeps, RED/GREEN, full cached Game retirement prefork and 166 → 167 negative control recorded. Final format/Mists test check (zero non-vendor warnings), existing one-case major-faction prefork, eighteen parser/extractor fixtures and exit-0 startup `[]` pass at accounting revision 2636acc12. Artifact validation passes at e1e3a63bf; source hashes, 842 unique IDs, chronological expectations, fifteen exact sweeps, 92 preserved inputs and portable proof validated. Subsequent result/doc-only edits preserve these scopes. Later registers/ledgers unchanged; no vendor edits, sibling target reuse, agents/models, full suite, push or merge.

## [2026-10-07] evidence | 11.0.5 page audit

[Audit](investigations/patch-11-0-5-api-audit.md) retains revision 6726778, exhaustive 82-row accounting and per-ID review/scout. Two autostub retirements, host alternate-race availability and two mutable Chroma CVar defaults close five publication gaps; ten remain. Thirteen isolated sweeps, exact 10 → 11 negative control, three behavior tests and three one-filter prefork cases pass. Mists has zero non-vendor warnings; exit-0 startup returns `[]`. Seventeen extractor/register fixtures, formatting, deterministic extract, thirteen byte-identical register regenerations and portable artifact validation pass at `2bf022deb`. [Proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/11.0.5-session-2026-10-06/p1105-proof.json) records exact revisions and failed/superseded development scopes. Later inputs/vendor sources unchanged; no sibling target reuse, agents/models, full suite, push or merge.

## [2026-10-07] evidence | 11.0.7 page audit

[Audit](investigations/patch-11-0-7-api-audit.md) retains revision 6726777, exhaustive 181-row accounting and per-ID review/scout. Four autostub retirements and modeled GUID clear-all close five publication gaps; 28 remain. Twelve isolated sweeps, exact negative control, two behavioral tests, three prefork cases, formatting, Mists warning boundary and exit-0 startup `[]` proven. Sixteen extractor/register fixtures, extract reproduction, twelve byte-identical regenerated registers and artifact validation pass at `45e5d932a`. Later inputs/vendor files unchanged; no sibling target reuse, agents/models, full suite, push or merge.

## [2026-10-06] investigation | Prefork catalog contract drift

[Investigation](investigations/prefork-catalog-contract-drift.md) records first-bad category/base-selector/product migrations, retained cached wrappers, explicit full-UI fixtures and independent redeemable-count producer. [Proof](investigations/prefork-catalog-contract-drift.md#verification): all requested filters, formatting and Mists check pass, zero non-vendor warnings. No vendor changes or runtime seed restoration.

## [2026-10-06] investigation | DamageMeter panel fixture

[Bisect](investigations/damage-meter-panel-fixture.md) identifies `1a9fcd1ec`; `d1a2a0250` also fails alone, parent `97f7edd2d` passes. Explicit test input replaces reliance on removed synthetic sessions. Original assertions and runtime empty defaults preserved; temporary bisect worktree removed. At `51b8b5322`: isolated test 1 PASS, DamageMeter 16 PASS, LoD 20 PASS / 8 existing ignores; fmt/check clean, Mists tests compile with zero non-vendor warnings. Publication behavior unchanged.

## [2026-10-06] evidence | 11.2.7 producer follow-up

[Audit](investigations/patch-11-2-7-api-audit.md#publication-gap-follow-up--2026-10-06) links all 121 original gap outcomes: 25 modeled, two permanent 3D workarounds, 94 retained model/source boundaries. [Proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/11.2.7-session-2026-10-06/p1127-gaps-proof.json) covers behavioral fixtures, unchanged-master subsystem comparisons, six isolated sweeps, Mists warning scope and startup `[]`. Page-coverage/vendor/11.2.5 files unchanged.

## [2026-10-06] investigation | Catalog ScrollBox regression

[Bisect and root cause](investigations/patch-12-0-1-api-audit.md#catalog-section-enumeration-regression): `9ff0ff93c` section migration leaves stale seeded enumeration. Stored-key query replaces it without restoring synthetic products or weakening the original UI test. [Revision-scoped verification](investigations/patch-12-0-1-api-audit.md#catalog-verification--f1ca398299ca536acccf74ec50b32919c04b6af6) records local checks and the unchanged product-provider failure.

## [2026-10-06] evidence | Remaining 12.0.1 extract

[Audit](investigations/patch-12-0-1-api-audit.md#remaining-extract-follow-up) links 133 per-ID outcomes and revision-scoped verification. Concrete restricted aura, faction snapshot, secret formatting and creature-ID tests establish 41 rows; resistant historical/model boundaries remain pending. Ledgers and vendor files unchanged.

## [2026-10-06] investigation | Branch reconciliation

[Audit](investigations/branch-reconciliation.md) records every positive cherry patch, historical master counterparts, five port commits, RED/GREEN proof, source-identical rebase and integrated local check/startup. Abandoned renderer/VM/profile snapshots remain outside per-commit audit; deletion safety is conditional on master integration. No pushes, branch deletions or vendor edits.

## [2026-10-06] evidence | 12.0.1 extract B01–B04

[Follow-up](investigations/patch-12-0-1-api-audit.md#b01b04-extract-follow-up) records source-specific proof and withheld closures, enum/charge/numeric setter root causes, real catalog DTO inputs, isolated sweeps and original-master failures. Secret duration RED remains failing; startup emits `[]` but times out. No page-ledger edits or vendor patches.

## [2026-10-06] system | Crafting reagents

[Model](systems/crafting-reagents.md), [contract](../specs/crafting-reagent-contracts.md) and [per-source proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/12.0.0-session-2026-10-05/p1200-b8-prose-report.md) record typed inputs, rooted outputs, required host snapshots, committed item identities and resistant prose/historical boundaries. No coverage ledger edits.

## [2026-10-05] investigation | Retirement successor fallout

[Follow-up](investigations/patch-12-0-0-api-audit.md#retirement-fallout-follow-up) records all 17 reproduced failures and six reproduced successor gaps. Model tests use current APIs, legacy-only assertions retain epoch gates, and state-backed successors replace autostubs. [Contract and final proof](../specs/retirement-successors.md#verification--2026-10-05) define bounded scope, full-suite results, corrected post-suite controls and original-base reproductions. Page-coverage ledger unchanged.

## [2026-10-06] evidence | 12.0.0 DTO extract producer proof

[DTO follow-up](investigations/patch-12-0-0-api-audit.md#dto-extract-batches-b02b04b05b06) links 34 source-ID outcomes, full cached parent probes, LFG input roundtrips, host DTO snapshots and cast-driven recovery/GCD events. [Proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/12.0.0-session-2026-10-05/p1200-b2-proof.md) retains exact revisions, baseline comparisons, isolated sweep passes, startup `[]` and inferred/native limits. Page-coverage JSON unchanged.

## [2026-10-05] investigation | Cast duration rounding

[Investigation](investigations/cast-duration-rounding.md) records the captured one-ULP loss and deterministic RED. Cast state preserves configured spans; queries no longer recover duration from rounded deadlines. [Proof](investigations/cast-duration-rounding.md#verification--2026-10-05): targeted/module GREEN, 95 integration controls, three full parallel lib runs with only six known failures, startup `[]`, check/fmt pass. GC audit attribution updated.

## [2026-10-05] evidence | 12.0.0 enum/deprecated extract proof

[Follow-up](investigations/patch-12-0-0-api-audit.md#enum-and-deprecated-extract-proof) records loaded enum publication, falsified seed conflicts and deprecated retirement root causes. [Contract](../specs/patch-12-0-0-extract-enums-deprecated.md) links exact per-source outcomes, pending successor results, master comparisons and historical compilation limits; coverage ledgers unchanged.

## [2026-10-05] evidence | 12.0.0 non-inventory extraction and scout

[Supplement](investigations/patch-12-0-0-api-audit.md#non-inventory-extract-supplement) records additive pending rows, deterministic extraction and every-row proof planning. Source-derived enum conflicts and historical test reuse are distinguished from fresh runtime acceptance.

## [2026-10-06] system | Retail publication input queries

[Models](systems/retail-publication-inputs.md) link namespace query fields to the [remaining-row closure contract](../specs/patch-12-0-0-publication-sweep.md#remaining-namespace-closure--2026-10-06). Evidence retains every assigned outcome, exact revision/command proof and native limits; no page-coverage ledger changes.

## [2026-10-05] investigation | Plain-global publication attribution

[Investigation](investigations/plain-global-publication.md) records why direct cached Blizzard aliases lack Deprecated debug sources. [Contract](../specs/patch-12-0-0-publication-sweep.md#plain-global-closure-contract) owns state, epoch gates and two pinned-VM blockers; page-coverage files unchanged.

## [2026-10-05] system | C_Secrets publication queries

[Shared queries](systems/secrets-publication-queries.md): original selector authentication, same aura/cooldown/identity predicates as outputs, explicit INFERRED public defaults for absent backing models. [Final proof](../specs/secrets-publication-queries.md#verification--2026-10-05): six behavioral tests pass, four isolated publication sweeps pass, startup `[]`; unchanged pre-change master filter failures retained. Source page-coverage ledgers unchanged.

## [2026-10-05] investigation | Host Lua rooting audit

[Audit](investigations/gc-rooting-audit.md): 41 recorded candidates, 18 fixed sites, 23 false positives. Forced-GC DTO/event/cast/token negatives, 173 targeted passes, startup `[]`; final lib 1,972 pass/six baseline-reproduced failures. Original duration-flake cause remains unproven.

## [2026-10-05] investigation | Tooltip GC regression

[Investigation](investigations/patch-12-0-0-api-audit.md#tooltip-gc-regression-exposed-by-retirement-registration) records original failure, unchanged host line order, retirement-only allocation control, and forced-color-callback GC RED. Root item DTO/line tables across Lua callbacks; keep API retirements and stat assertions.

## [2026-10-05] evidence | Transmog selector and final proof

[Proof ledger](../specs/patch-12-0-0-publication-sweep.md#transmog-verification--2026-10-05) records integration/prefork filters, four isolated sweeps, startup `[]` and seven lib failures reproduced on master. [Consumer boundary](systems/transmog-outfits.md#consumer-boundary) distinguishes cached inventory selectors from outfit construction data. Page-coverage JSON unchanged.

## [2026-10-05] implementation | Retail transmog outfit state

[Outfit system](systems/transmog-outfits.md) documents catalog/pending/situation state, enum-slot topology, set imports, cursor actions and structured visual successors. [Contract](../specs/patch-12-0-0-publication-sweep.md#transmog-outfit-closure-contract) separates modeled behavior from inferred/native-unverified choices. Publication and final proof reconciliation remain pending at this entry.

## [2026-10-05] evidence | 12.0.0 wikitext publication sweep

[Audit supplement](investigations/patch-12-0-0-api-audit.md#wikitext-supplement) records revision 6747189, parser and classifier corrections, 64 exact namespace retirements, all 270 initial-gap reviews, 812 OK / 198 final known gaps, source comparisons and proposed statuses. Four isolated sweeps, one-gap negative control, local check/build, fmt and startup `[]` pass. Six vendor manifest warnings match master; ledger/coverage JSON unchanged.

## [2026-10-04] evidence | 12.0.5 pending non-sweep follow-up

[Audit follow-up](investigations/patch-12-0-5-api-audit.md#pending-non-sweep-follow-up--2026-10-04) records all24 row boundaries, leadership subset RED/master/GREEN, unchanged vendor mouse proof, 55 selected GREEN, checks/startup and pinned-rilua limits finding. Coverage JSON unchanged; aggregate blockers remain explicit.

## [2026-10-04] docs | 12.1.0 publication sweep accounted

778 inventory symbols swept: 631 match, 147 gaps baselined. [Audit page](investigations/patch-12-1-0-page-audit.md#round-2--publication-sweep--2026-10-04); 1,111 rows; 391 pending /151 bounded /505 partial /64 metadata.


## [2026-10-04] docs | 12.1.0 sweep gaps closed (round 3)

Sweep gaps 147 → 21: LoD bootstrap preload fix, 31 added Global API functions, widget/event/CVar surface. [Audit page](investigations/patch-12-1-0-page-audit.md#round-3--closing-sweep-gaps--2026-10-04); 265 pending /157 bounded /625 partial /64 metadata.

## [2026-10-04] docs | 12.1.0 extract rows round 4

Enum values fixed and proven (58), struct shapes (26), deprecated wrappers (9). [Audit page](investigations/patch-12-1-0-page-audit.md#round-4--extract-rows-enums-structs-deprecated-wrappers--2026-10-04); 156 pending /224 bounded /652 partial /79 metadata.

## [2026-10-04] docs | 12.1.0 strict removals fix and deprecation-fallback sweep rule

Post-startup strict removals deleted Blizzard deprecation wrappers; fixed at namespace setup. Sweep accepts deprecation-file fallbacks for removed symbols (gaps 25 → 11). [Audit page](investigations/patch-12-1-0-page-audit.md); 135 pending /239 bounded /658 partial /79 metadata.

## [2026-10-04] docs | 12.0.7 wikitext supplement

Extract missed 65 of 174 collapsed-table symbols; shared publication sweep added (147 OK, 27 gaps). [Audit page](investigations/patch-12-0-7-api-audit.md#wikitext-supplement--2026-10-04). 12.1.0 now 22 pending after leftovers; rilua pinned at a76ffa8 (intern GC fix).

## [2026-10-04] docs | 12.0.5 wikitext supplement

Crawler register missed 216 of 363 collapsed-table symbols; sweep 306 OK / 57 gaps. [Audit page](investigations/patch-12-0-5-api-audit.md#wikitext-supplement--2026-10-04).

## 2026-10-04 | Club membership model

Added [club membership](systems/club-membership.md) and contract; retired temporary management defaults. Verification pending.

## 2026-10-05 | Club host inputs

Added synchronous member snapshots/departures and stable historical chat authors to [club membership](systems/club-membership.md). New proof pending.

## 2026-10-05 | Guild opaque-ID regression

Cached GuildRoster rank menus require `guid` independently of member IDs. Added stable projected GUIDs; no vendor/UI patch. Retest pending.

## 2026-10-05 | Club membership proof

Recorded [development proof](../specs/club-membership.md#development-proof--2026-10-05): five host/member event rows, 12 behavior tests, club/guild/communities/bnet green, publication green, startup `[]`, fmt/check green. Chat failure reproduced on untouched master. No coverage ledger edits.

## 2026-10-05 — Console registry

Live CVar catalog extended with epoch-scoped Command records; shared command publication probing closes two 12.0.7 gaps. [System](systems/console-command-registry.md); [contract](../specs/console-command-catalog.md). Baseline console empty assertion was stale since `2c78bff73`.

## 2026-10-05 — Neighborhood initiatives

Added [host-backed initiative state](systems/neighborhood-initiatives.md), deferred request ordering and explicit diagnostic-workaround limits. Contract lives in [publication spec](../specs/patch-12-0-0-publication-sweep.md#housinginitiative-closure-contract).

## 2026-10-06 | 12.0.1 publication and extract audit

Added [page audit](investigations/patch-12-0-1-api-audit.md), retained revision 6747895, 225-row exact-gap sweep, four epoch-gated retirements and exhaustive 252-row extract scout. New 477-row ledger distinguishes publication-only, superseded, behavioral-pending and editorial scope. Existing page ledgers unchanged; 12.0.0 fixture reconciled against 12.0.1 supersession. [Contract](../specs/patch-12-0-1-publication-sweep.md) owns final proof.

## 12.0.1 gap closure follow-up

Updated [audit](investigations/patch-12-0-1-api-audit.md), [spec](../specs/patch-12-0-1-publication-sweep.md) and per-ID review: 48 closed / three retained; runtime `eeccdea61`, five isolated sweeps, startup `[]`, bounded producer/inference limits. Page-coverage ledgers unchanged.

## 2026-10-06 | ingest | Patch 11.2.7 page audit

[Investigation](investigations/patch-11-2-7-api-audit.md) links retained revision 6726771, parser fixes, 508-row sweep, all-later supersession, four retail retirements, ten Command records, exact gap review and 19-row scout. New 527-ID ledger preserves publication-only limits; no existing page coverage edited.

## [2026-10-06] evidence | 11.2.5 page audit

[Audit](investigations/patch-11-2-5-api-audit.md) links 163 inventory + 73 extract rows, two modeled-global profile-gate fixes, 45 exact retained gaps and exhaustive scout. Seven isolated sweeps, negative control, Mists check and startup `[]` pass; deprecated aliases distinguished from absence. Existing coverage ledgers and concurrent 11.2.7 producers unchanged.

## 2026-10-06 | ingest | Patch 11.2.0 page audit

[Audit](investigations/patch-11-2-0-api-audit.md) retains revision 6726773, 162 inventory + 82 extract rows, twelve bounded simulator publication fixes, 26 exact gaps and exhaustive scout. Eight isolated sweeps, one-row negative control, local retail/Mists checks and exit-0 startup `[]` pass. New 244-ID coverage ledger distinguishes publication, absence, cached aliases and pending behavior; existing ledgers/registers/raw sources/later fixtures unchanged.


## [2026-10-07] evidence | Rilua capability rows

[Helper audit](investigations/patch-12-0-0-api-audit.md#rilua-secret-helper-follow-up--2026-10-07) and [string/budget audit](investigations/patch-12-0-5-api-audit.md#rilua-capability-follow-up--2026-10-07) link bounded secret closures and retained shutdown-wide throttle gaps. [Proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/rilua-rows-2026-10-07/proof.md) retains revisions, targeted results, bytecode-cache precondition and vendor warning limits.
## 2026-10-07 | ingest | Patch 11.1.7 page audit

[Audit](investigations/patch-11-1-7-api-audit.md) retains revision 6726774, 48 inventory + 27 extract rows, four bounded closures and eight exact producer/policy gaps. New 75-ID ledger: 28 partial, five bounded, 24 pending, 18 metadata. Nine isolated sweeps, negative control, two behavior tests, extraction fixtures, formatting, Mists test check and exit-0 startup `[]` pass. Existing later fixtures/ledgers unchanged; older 11.2.7 observations differ only by 27 closures already on starting master.


## [2026-10-07] evidence | 11.1.5 page audit

[Audit](investigations/patch-11-1-5-api-audit.md) retains revision 6726775, exhaustive 224-row ledger, eight closures and 36 publication gaps. Ten isolated sweeps, exact negative control, behavior/environment/prefork regressions, Mists check and exit-0 startup `[]` pass. [Validator](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/11.1.5-session-2026-10-06/p1115-validate.py) checks portable evidence; later fixtures/ledgers unchanged. Current UpdateUIParentPosition consumers preserved. Temporary canonical cwd violation restored and recorded, not concealed.

## 2026-10-07 | ingest | Patch 11.1.0 page audit

[Audit](investigations/patch-11-1-0-api-audit.md) retains revision 6726776, 116 inventory + 100 extract rows and exhaustive 216-ID ledger: 71 partial, 18 bounded, 106 pending, 21 metadata. Parser indentation omission fixed; three bounded publication closures and 19 retained gaps. Eleven isolated sweeps, negative control, two behavior tests, two prefork filters, fifteen extraction/register fixtures, formatting, Mists check and exit-0 startup [] pass. SetSpecialization retained for cached classic consumer; later fixtures/ledgers unchanged. Sibling build-cache artifact path violation recorded; canonical source untouched.

## [2026-10-07] evidence | 11.0.2 page audit

Retained revision and all inventory/extract source IDs; [audit](investigations/patch-11-0-2-api-audit.md) links capability boundaries and proof.

## 2026-10-07 — Patch 10.2.7 page audit

Created [[patch-10-2-7-api-audit]]: revision 6268738, exhaustive 187-ID accounting, three runtime closures, four corrected FontInstance probes and 36 retained publication gaps. Sixteen isolated sweeps, precise negative control and stable/PvP targeted proofs retained; final Mists/build/startup gates pending. Existing later registers/ledgers/fixtures unchanged.

## 2026-10-07 — Patch 10.2.7 targeted gates

Updated [[patch-10-2-7-api-audit]]: formatting, Mists tests check with zero non-vendor warnings, retail binary build and bounded exit-0 startup `[]` pass at f837ecf18. Added portable artifact validator; retained failures as development-only evidence. No broad suite rerun.

## 2026-10-07 — Patch 10.2.7 artifact validation

Validated [[patch-10-2-7-api-audit]] at facc0076f: source hashes, all 187 IDs, sixteen exact chronological sweeps, three runtime closures, four interface-probe corrections, 36 gaps and 98 preserved later inputs. Native behavior remains explicitly unclaimed. Corrected validator proof-scope label; runtime checks not rerun.

## 2026-10-07 — Patch 10.2.6 page audit

Created [[patch-10-2-6-api-audit]]: page 582132 revision 6268742 exists; all 358 inventory/extract IDs accounted. Three unused retail retirements close bounded absence gaps; twenty exact publication gaps, one historical CVar default mismatch and 121 substantive extract occurrences remain explicit. Seventeen isolated sweeps, exact 20 → 21 negative control, retirement RED/GREEN, one cached Game prefork, eighteen parser/extractor fixtures, formatting, Mists tests check with zero non-vendor warnings, separate retail build and exit-0 startup `[]` pass at 1ef2ed7b4. All sixteen existing registers regenerate byte-identically; 104 later inputs preserved. No vendor edits, sibling targets, agents/models, full suite, push or merge.

## 2026-10-07 — Patch 10.2.6 artifact validation

Validated [[patch-10-2-6-api-audit]] at 7d8d11fff: pinned source hashes, all 358 unique IDs, seventeen chronological sweeps, exact retained gaps, default mismatch, negative control, command log hashes and 104 preserved inputs. Supplemental bare-token searches confirm RAF references use the namespace successor and camera references use the preserved global; no retired-API consumer found. Runtime checks not rerun for result/doc-only changes.

## [2026-10-07] ingest | 10.0.7 API page

Pinned revision 1063344; [audit](investigations/patch-10-0-7-api-audit.md) links all 2,284 source IDs, exact 26 gaps, eighteen unused retail retirements, parser/extractor RED/GREEN and 22 isolated sweep proofs. Targeted verification passes: exact 26 → 27 negative control, cached prefork, retained social regressions, Mists preservation/check with zero non-vendor warnings, format/default check and exit-0 retail startup `[]`. All 134 prior inputs and prior extract-mode results preserved.

## [2026-10-07] evidence | 10.0.5 page audit

[10.0.5 page audit](investigations/patch-10-0-5-api-audit.md): pinned revision, complete occurrence ledger and retained-gap reasons; three unused namespace retirements. Targeted proof preserves all existing sources/registers/ledgers/fixtures and extract-mode boundaries. No vendor or classic behavior edits.

## [2026-10-07] investigation | 9.2.0 page audit

Retained revision 4788278 and 80-row register; corrected unbolded Commands/HTML defaults, retired two unused retail PvP lazy lookups. See [[patch-9-2-0-api-audit]]: all 95 IDs accounted, 28 exact sweeps plus factory case, negative control, Mists isolation/check and retail startup `[]` pass; 26 publication gaps/six summary contracts retained.

## [2026-10-07] evidence | Patch 9.1.5 publication accounting

[[patch-9-1-5-api-audit]]: retained page 219137 revision 5920444, 169 inventory/18 extract/one context ID; eleven retail-only retirements, 122 OK/47 precise publication gaps. Ledger 188 IDs separates publication from eight pending extract contracts and historical/default boundaries. All 29 sweeps, exact negative control, bare/cached/Mists proof and startup `[]` pass; prior inputs/modes/registers preserved. 9.2.0 snapshot has no retained-gap intersection.

## 2026-10-08 | ingest | 9.0.5 API page

[Audit](investigations/patch-9-0-5-api-audit.md) records pinned source, all 32 IDs, one gated retirement, fourteen precise gaps, complete targeted proof and 9.1.0 GamePadSmoothFacing supersession. Existing source inputs preserved; no vendor/classic behavior changes.

## [2026-10-08] evidence | 9.0.2 API audit

[Audit](investigations/patch-9-0-2-api-audit.md) records pinned source, every inventory/extract/caption occurrence, conservative retail retirements, per-ID model boundaries and targeted acceptance. Prior inputs and reproduction outcomes preserved; read-only 9.0.5 comparison has no gap intersections.

## [2026-10-08] evidence | 8.3.7 page audit

[Audit](investigations/patch-8-3-7-api-audit.md): revision 1572710, two inventory/eight extract IDs, opt-in bullet inventory parser, one retained area-text gap and one superseded CVar absence. All 34 sweeps plus factory, exact negative control, 42 fixtures, format/default/Mists checks and startup `[]` pass. Prior 173 inputs/66 extract outcomes and all 34 register reproductions preserved; no runtime changes or predicted 9.0.1 gap supersessions.

## [2026-10-08] ingest | 8.3.0 API changes

Pinned page 109654 revision 6471393; 220 inventory rows, command-column identity and inline reference retention. [Audit](investigations/patch-8-3-0-api-audit.md); acceptance pending.

## [2026-10-08] evidence | 8.3.0 complete publication accounting

[Audit](investigations/patch-8-3-0-api-audit.md): 244 IDs (224 inventory, sixteen extract, four captions), six retail-only closures, 41 exact gaps and one pending revamp summary. All 37 publication tests, 46 parser fixtures, negative control, five affected Mists cases, checks and startup [] pass. Broader Mists selection retains unrelated HonorFrame diagnostic assertion failure. Dynamic validator, 183 preserved inputs, 70 preserved extraction outcomes and 36 byte-identical registers verified.

## [2026-10-08] investigation | Slow integration prefork classification

[Test-suite performance](investigations/test-suite-performance.md): complete >=1s fixture classification, original source traces, class/module time totals and disjoint module priorities. Eligibility is source-level; migration execution proof follows.


## 2026-10-08 — 8.1.0 API page audit

[Audit](investigations/patch-8-1-0-api-audit.md): refetch/pin revision 4462737; exhaustive API/rename/CVar/extract accounting, supplied calendar ordering, three consumer-free retirements, configuration-provider retention, complete grep callers and reproducible opt-in tooling. Validator preserves original shared inputs via pinned git trees, not post-merge path/digest assumptions.

## [2026-10-08] Patch 8.0.1 integration

Integrated merged 8.1.0/8.1.5/8.2.0 extraction modes; 41 registers and 38 extracts reproduce, three inherited failures unchanged. Bounty removal closes one own gap (18 → 17); no later closures. Forty-one sweeps plus factory, exact negative control (17 → 18), cached/model/map checks and warning-clean non-vendor Mists check pass. [Audit](investigations/patch-8-0-1-api-audit.md).

## [2026-10-08] Patch 7.3.2 integration

[Audit](investigations/patch-7-3-2-api-audit.md): real 8.0.1 supersession register, complete revision-scoped receipts, unchanged publication gaps, fresh live logout/quit/camp caller proof and validator matrix. Inherited extract failures and default-mode slash-registration gap remain explicit; no vendor edits, preservation exceptions, push or merge.

## 2026-10-08 — Patch 7.3.0 source and discovery

Pinned page 553643 revision 5335723; additive opt-in table-summary parser, three-row prefork discovery and concrete sound input/request-state test. [Audit](investigations/patch-7-3-0-api-audit.md); acceptance pending.

## 2026-10-08 — Patch 7.3.0 audit proof

[Audit](investigations/patch-7-3-0-api-audit.md): modeled C_Sound request path fixes cached PlaySound aliasing without vendor edits; real inspector lifecycle and all three table publications pass. Eleven IDs, zero inventory gaps, slash/consent pending. Forty-three sweeps, scoped regressions, 33/25/8 Python fixtures, warning-clean non-vendor Mists check, format and startup `[]` pass. Forty-two registers reproduce; three inherited extract failures unchanged. Read-only historical validator and eighteen prior validators pass; 7.3.2 integration placeholder retained.

## 2026-10-08 — Patch 7.3.0 validator portability acceptance

Second temporary clone: all nineteen validators pass from the original cwd. Future register/sweep additions leave historical counts unchanged; source tampering is rejected; evidence remains read-only. [Receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/7.3.0-session-2026-10-08/p730-validator-portability.json). Temporary clone removed; existing other worktrees untouched.

- 2026-10-08: 7.3.0 integration refresh pins the merged 7.3.2 register, retains sealed historical evidence and adds independently scoped fresh validator receipts.

- 2026-10-08: 7.3.0 integrated proof passes 44 sweeps with unchanged gaps, sound/menu/popup/panel regressions, 26/34/8 fixtures, format and warning-clean non-vendor Mists check; branch/master startup error lists both [].

- 2026-10-08: Final 7.3.0 integrated gate: all 20 evidence validators pass at 69306a0f0; original historical artifacts and exact later-replacement policy unchanged.

## [2026-10-08] integration | Patch 7.2.5 API audit

[Audit](investigations/patch-7-2-5-api-audit.md): real merged 7.3.0 register; own and later gap sets unchanged. 45 sweep/factory cases, own/garrison/order hall/diversion integration gates, fixtures 27/34/8 and format/Mists checks pass; garrison cached failure matches exact master, zero cached diversion cases credited. 44 registers / 41 extracts reproduce; inherited three failures retained. Branch/master addons startup both []; all 21 validators pass, original evidence retained and integrated receipts separately sealed.

## [2026-10-08] investigation | Patch 7.2.0 API audit

[Audit](investigations/patch-7-2-0-api-audit.md): pinned revision 6767100; fifteen IDs accounted, zero publication gaps and four precise prose limits. MaskTexture probe-factory correction; cached mask/vertex/equipment/addon behavior passes. All 45 sweeps, scoped regressions, 34/28/8 Python fixtures, Mists warning boundary, format and separate addons-enabled branch/master startup `[]` pass. 44 registers reproduce; three inherited extract failures unchanged. All 21 validators pass, including relocated/additional-register/tamper proof. No retirements; 7.2.5 integration placeholder remains.

- 2026-10-08: [7.2.0 integration](investigations/patch-7-2-0-api-audit.md) uses the real merged 7.2.5 supersession register after rebasing onto 8b6131f36; historical proof remains separately revision-scoped.

- 2026-10-08: Integrated 7.2.0 commands pass: branch 46 sweep/factory cases versus exact master's 45, all 44 existing pages unchanged, own gaps zero. Prefork 4, scoped integration 25/10/6, library 7, fixtures 29/34/8, format/Mists and exact 0 → 1 negative control pass; bare own filter has zero cases, no coverage credited. Sources reproduce 45 registers / 42 extracts with three inherited failures; all 22 historical validators pass and all 155 sealed artifacts remain unchanged.

- 2026-10-08: Final 7.2.0 integrated gate passes at ed80b2ef0: 23/23 validators (22 required historical scripts plus the separately sealed integrated validator), fixed 45-register/46-case scope, exact-master per-row comparison and negative receipt validated. No runtime/tool source changes or repeated broad checks.

- 2026-10-08: [7.1.0 integration](investigations/patch-7-1-0-api-audit.md) uses merged 7.2.0 after rebasing onto aa57dd8f8; separate integrated scope retains all historical artifacts. 46 registers / 43 extracts reproduce; own ten observations unchanged. Archived custom-intrinsic failure persists after the shared probe-factory change. Remaining command queue runs asynchronously.

- 2026-10-08: Final [7.1.0 integrated proof](investigations/patch-7-1-0-api-audit.md): 47/47 sweep/factory cases versus exact master 46/46; all 45 existing pages unchanged, zero own gaps. Prefork 3, screen/item/known-intrinsic 9/100/1, fixtures 30/34/8, format/Mists and 27/27 validators pass. Bare own integration selects zero cases, no coverage credited. Corrected negative control changes exactly one row 0 → 1; initial wrong-env attempt explicitly invalidated. All 127 historical artifacts remain unchanged; custom intrinsic failure persists.

## [2026-10-08] ingest | Patch 7.0.3 API audit

Pinned Legion revision 5295335; all 178 IDs accounted. Modeled recipe search and two scoped mount retirements; 52 exact publication gaps/34 prose contracts retained. [Audit](investigations/patch-7-0-3-api-audit.md) records 47 passing sweeps, targeted caller/Mists/fixture proof, startup [] equality and portable historical validation; integration placeholder remains.

## [2026-10-08] integration | Patch 7.0.3 API audit

[Audit](investigations/patch-7-0-3-api-audit.md): merged 7.1.0 register after rebase to 25fbde058. Fresh proof: 48/48 sweep/factory cases, own 52 gaps unchanged, all 46 existing pages unchanged; exact 52→53 negative control. 47 registers/44 extracts reproduce with three inherited failures. Professions/crafting/trade/mount integration and prefork coverage, Mists regressions/check, 31/35/8 fixtures and format pass; separately built addons-enabled startups both []. Original 243 artifacts and recorded Git history retained with seven explicit patch-ID mappings; 28 existing validators plus the new integrated gate pass.

## [2026-10-08] investigation | Fresh patch-validator gate

[Portability](investigations/patch-audit-validator-portability.md): clean detached checkout and committed unrelated later-audit phases reproduce ignored scratch/shared-input dependencies. Integrated 6.2.4 pins shared source/runtime/tool/prior-validator proofs; only two uncommitted PLAN seals removed, historical execution evidence retained. Handoff requires the gate before merging.

## 2026-10-08 — Patch 6.2.2 API stub audit

Pinned pageid 122147/revision 6209268; exact navigation template only, no redirect. [Audit](investigations/patch-6-2-2-api-audit.md) records zero inventory/gaps/retirements and one metadata-only extract row. Prefork 1/1 and all sweeps/factory 49/49; fixtures 31/35/8, 48 register/45 extract reproductions (three inherited failures), Mists/format pass. All 25 prior validators plus own gate and relocated/future-file/tamper/restoration proof pass. No runtime/tool changes, full suite, push, merge, agents, or other-worktree mutation.

## 2026-10-08 — Patch 6.2.0 integration

Integrated merged 6.2.2/6.2.4 registers; retained zero publication gaps and two pending item-link contracts. Fresh 52/52 sweeps and exact 50-page master comparison, 51/48 register/extract reproduction, 33 prior validators, 80 Python fixtures, format/Mists and addons-enabled startup `[]` verified. Rebase identities and historical records preserved; negative controls retain zero-row/source provenance invariants. See [[patch-6-2-0-api-audit]].

Final integration proof: spell-line modules 190/190, prefork tooltip cases 34/34; extra viewport-clamping failure reproduced on pinned master at the same assertion. Both portability phases PASS at a8b719035: clean 31/31, unrelated later audit 32/32. Final updates only retain proof outputs and wiki results.

- 2026-10-08 integration: [[patch-6-1-0-api-audit]] — merged 6.2.x registers, six-commit rebase mapping, historical receipt preservation, unchanged own gap and fresh targeted/publication proof.
- 2026-10-08 verification: [[patch-6-1-0-api-audit]] — all 51 other pages match pinned master; committed two-phase validator gate PASS, clean 33/33 and later audit 34/34.

## [2026-10-08] investigation | Patch 6.0.2 API audit

[Audit](investigations/patch-6-0-2-api-audit.md): 657 API occurrences, 100 prose rows and 79 enum members; two scenario-backed queries and three consumer-free retirements. 382 bounded/275 API gaps; 51 sweeps, 3 cached/2 bare cases and 11 scenario regressions pass; 50 registers/47 extracts reproduce with three inherited failures. Both addons-enabled startups []; Mists warning-clean outside vendor; portability gate clean 29/29, later 30/30.

- 2026-10-08 integration: [[patch-6-0-2-api-audit]] — real 6.1.0/6.2.x registers, unchanged 275 own gaps and all 52 other pages, 54/53 branch/master sweep cases, 53/50 reproduced registers/extracts, 84 Python fixtures and scoped scenario/tracker/vignette proof. Broader scenario source assertion fails identically on master; preserved without weakening. Historical receipts/invariants and 12-commit rebase identities retained.

- 2026-10-08 verification: [[patch-6-0-2-api-audit]] — both addons-enabled startups [], negative control 275 → 276, sealed gate 076a89d78 PASS clean 35/35 and unrelated later-audit 36/36; historical/integrated tamper checks reject mutations and restore exact bytes. No push, merge, agents, vendor changes or broad suite.

## [2026-10-08] investigation | Patch 6.0.1 redirect audit

Pinned pageid 3058 revision 31159 without following redirect to 6.0.2; empty register and one metadata-only context ID. Added prefork sweep, preserved queued-page order and recorded zero retirement candidates. [Audit](investigations/patch-6-0-1-api-audit.md).

## [2026-10-08] verification | Patch 6.0.1 redirect audit

[Audit](investigations/patch-6-0-1-api-audit.md): own sweep 1/1, all sweep/factory cases 52/52, Python fixtures 4/36/32/8, format and non-vendor-warning-free Mists pass. 51 registers/48 extracts reproduce with three unchanged inherited failures. Sealed validator gate at `352ebb471` passes 30/30 clean and 31/31 after synthetic later audit. No runtime changes or retirements; required queued-page placeholders retained.

## [2026-10-08] ingest | Patch 5.4.8 retail source

[Audit](investigations/patch-5-4-8-api-audit.md): pinned revision 1736772; parent TOC 50400 / May 20, 2014 confirms retail, not Classic. 27 CVar changes and one UI visibility restriction; no retirements.

## [2026-10-08] verification | Patch 5.4.8 bounded combat models

[Audit](investigations/patch-5-4-8-api-audit.md): 60 IDs accounted, 14 meaningful models, seven publication gaps/14 inactive historical contracts. All 54 sweeps/factory and targeted callers pass; all 52 prior pages unchanged. 82 Python fixtures, format and warning-clean non-vendor Mists pass; addons-enabled startup matches master `[]`. 53 registers/50 extracts reproduce, three inherited failures retained. Portable gate PASS: clean 47/47, later 48/48; own-log tampering rejected/restored.

## [2026-10-08] gate | Patch 5.4.8 API audit

[Audit](investigations/patch-5-4-8-api-audit.md): sealed historical proof PASS; portability clean 34/34 and synthetic later 35/35 at e9b815c8d. Own-log tamper rejected/restored. All requested targeted checks complete; seven publication gaps, 14 inactive historical rows, three inherited extract failures and ordered 6.0.1/6.0.2 integration placeholders remain documented. No push or merge.

## [2026-10-08] integration | Patch 5.4.8 API audit

[Audit](investigations/patch-5-4-8-api-audit.md): real 6.0.1/6.0.2 registers integrated on pinned master a9d7c9566. Seven own gaps unchanged; every observation on 54 other pages unchanged. Sweeps 56/55, prefork 250/248 unique cases, source-unit 68 retail/64 Mists, 85 Python fixtures, format and warning-clean non-vendor Mists pass. Retail three/Mists seven failures reproduce exact master assertions; addons-enabled startup [] on both. 55 registers/52 extracts reproduce with three inherited failures; nine audit/one external mappings preserve 226 original artifacts and all historical invariants. All 36 prior validators pass; clean/later gate 38/38 and 39/39 at 588a36543, with own-log tampering rejected. No simulator/vendor changes during integration; no push, merge or full suite.

## 2026-10-08 — Patch 5.5.3 Mists Classic audit

- Resolved ancestor TOC 50503 against current 50504 Mists profile; retained blocker history. Zero inventory, four metadata rows, SharedXML-only harness and 5.5.4-only successor chain. [[patch-5-5-3-api-audit]] records pending proof boundaries.

## 2026-10-08 — Patch 5.5.3 acceptance proof complete

- [[patch-5-5-3-api-audit]]: all requested proof retained; clean/later validator gate 41/41 and 42/42 PASS at 1882e7c99, own-log tamper rejected/restored. Retail observations unchanged; no runtime changes, API coverage credit, push or merge.

## [2026-10-08] investigation | Patch 5.5.2 Mists Classic API audit

[Audit](investigations/patch-5-5-2-api-audit.md): pinned revision 6778080, ancestor TOC 50502 in the 505xx Mists Classic line. Zero inventory/four metadata rows; no positive API credit, gaps or retirements. Only 5.5.3/5.5.4 in the Classic chain. Branch/master sweeps pass 57/57; all 9,749 observations on 56 retail pages identical. Mists cases 4/4, retail controls 3/3, warning-clean non-vendor Mists check, injected-row negative 1 → 0, format and Python 87/87 pass. All 59 registers/56 extracts reproduce; three inherited failures unchanged. Own validator seals 151 inputs; sealed-log tampering rejected/restored. Branch gate PASS at 0a030682a: 44/44 clean and 45/45 later, exact pinned prior set preserved. SharedXML-only/empty-inventory limits remain explicit; no runtime/vendor changes, push, merge or delegation.


[2026-10-08] 5.4.2 integration: preserved 123 historical artifacts, nine rebased/two external identities and original sealed validator invariants; all 59 registers/56 extracts reproduce with three unchanged inherited failures. Runtime unchanged versus pinned master 896086537. Fresh receipt driver running.

[2026-10-08] 5.4.2 integrated audit complete: 39 gaps unchanged; 58 other page snapshots equal master 896086537. Retail sweeps 58/57, own prefork 3/3, separate Classic 3/3 each (two page sweeps plus line control), Python 89/89, format/Mists and negative 39 → 40 pass. Portable gate PASS at dcb39b5d4d3e60502056b1907db44aee4016de38: clean 45/45, synthetic later audit 46/46; zero failures. Historical/integrated own-log tampering is rejected at the exact seal and all bytes restored.

## [2026-10-08] investigation | Patch 5.5.1 Mists Classic API audit

[Audit](investigations/patch-5-5-1-api-audit.md): pinned revision 6778077, TOC 50501 in the Mists Classic 505xx line. Zero inventory/four metadata IDs, no API credit, gaps or retirements. Only Classic 5.5.2/5.5.3/5.5.4 successors; real cached SharedXML harness. Runtime and portable-gate proof pending; all 60 registers/57 extracts reproduce (three unchanged inherited failures), Python 87/87 and formatting pass. No shared runtime or vendor changes.


## [2026-10-08] acceptance | Patch 5.5.1 Mists Classic audit complete

[Audit](investigations/patch-5-5-1-api-audit.md): pinned revision 6778077, ancestor TOC 50501 in the Mists Classic 505xx line. Zero inventory/four metadata IDs; no positive API credit, gaps or retirements. Only Classic 5.5.2/5.5.3/5.5.4 successors; real cached SharedXML harness. Branch/fresh-master sweeps 57/57 each; all 9,749 observations on 56 retail pages identical. Mists page/line cases 5/5, retail controls 3/3, non-vendor warning-clean Mists check, injected-row negative 1 → 0, Python 87/87 and formatting pass. All 60 registers/57 extracts reproduce, three exact inherited failures unchanged. Own validator passes with 157 sealed inputs; source and sealed-log tampering rejected/restored. Branch gate at ea5fb94cd: 45/45 clean and 46/46 later PASS, exact Git-pinned prior sets preserved. No shared runtime/vendor changes, positive API/full-Game/native parity claim, push, merge or delegation. Final gate-report/wiki/spec-only commits preserve the sealed runtime scope and all preceding wiki index/log byte and line counts.

## [2026-10-08] investigation | Patch 5.4.1 API audit

Pinned API revision 2150406 and parent 6428967: 2013 retail, not Classic. [Audit](investigations/patch-5-4-1-api-audit.md) records 25 IDs, two publication/two prose limits, ordered queued retail placeholders and 72 whole-word grep scans. Targeted proof: 56 sweeps/factory, 2 own cases, 86 Python fixtures, 55 registers/52 extracts (three inherited failures), format/Mists. Validator gate 37/37 clean and 38/38 later-audit; own-log tampering rejected.

[2026-10-08] 5.4.1 integration refresh: master 279a38f3d, seven rebased identities/three external pins and 205 historical files archived; master parser replaces copied provenance, only lowercase-reflist remains new. Reproduction 61 registers/58 extracts, three unchanged inherited failures. Logged acceptance ongoing.

[2026-10-08] 5.4.1 integration complete: two gaps unchanged, no replacements/runtime edits; 60 other retail/Classic pages equal master 279a38f3d. All requested command results in integrated/command-results.json. Portable gate PASS at 1abffe22473b501b1fceed6c5d38fd5988cb76e4: clean 48/48, synthetic later audit 49/49; zero failures. Historical/integrated own-log tampering rejects the exact seal and restores all bytes. Relocated replay passes with all ten original pre-rebase objects absent.

## [2026-10-08] investigation | Patch 5.5.0 Mists Classic launch API audit

[Audit](investigations/patch-5-5-0-api-audit.md): pinned current revision 6303391, ancestor TOC 50500. Zero identities/removals, five metadata IDs and one problematic Mainline-through-11.1.7 synchronization assertion. Mists empty-inventory discovery uses real cached SharedXML; no positive publication, full-Game or native parity credit. Only Classic 5.5.1–5.5.4 successors. Retail branch/master sweeps 58/58 each; all 9,817 observations on 57 pages identical. Mists page/line 6/6, retail controls 3/3, warning-clean non-vendor Mists check, injected-row 1 → 0, Python 89/89 and formatting pass. All 62 registers/59 extracts reproduce with three exact inherited failures. Own validator passes with 153 sealed inputs; source/log tampering rejected and restored. Branch gate at 3aea1d5d1 passes 48/48 clean and 49/49 synthetic-later-audit, zero failures; exact Git-pinned prior set preserved. All acceptance inputs committed, no runtime/vendor changes, push, merge or delegation. Publisher-specific loader guidance retained for Classic Era identities.


## [2026-10-08] investigation | Patch 5.4.0 API audit

Retail page and transcluded diff pinned; all 159 IDs accounted. [Audit](investigations/patch-5-4-0-api-audit.md) records 22 gaps, 27 pending contracts, bounded existing instance/forbidden behavior, complete grep removal scans and no runtime retirement. Targeted proof passes: 57 publication/factory, 2 prefork/2 standalone, 24 caller/6 source-unit cases, format and warning-clean non-vendor Mists; portable acceptance PASS 39/39 clean and 40/40 after a synthetic later audit; own-log tampering rejected and exact bytes restored.

[2026-10-08] 5.4.0 integrated: exact 5.4.2 securerandom removal replaces one gap (22 → 21); 62 other retail/Classic pages equal master 3c60ac0ea. No runtime/vendor changes. Portable gate PASS at 4e006fb15493e10c9a02081d7921e08af5ec5ea1: clean 51/51, synthetic later audit 52/52; zero failures. Historical/integrated own-log tampering rejected and all bytes restored. Relocated replay passes without all 17 original pre-rebase objects.

## [2026-10-08] investigation | Retail Patch 5.3.0 API audit

[Audit](investigations/patch-5-3-0-api-audit.md) integrated against a82b8eb1c: real 5.4.x successors leave all 44 observations and 15 gaps unchanged; every other retail/Classic sweep equals master. Compact patch-ID/directory-tree rebase mapping and committed-input receipts preserve historical records. All requested source, targeted, fixture, format and warning-clean non-vendor Mists checks pass; historical contracts remain pending. Integrated portability gate PASS: 54/54 clean, 55/55 later; all 52 prior validators preserved. Largest written evidence file 482,854 bytes; index/log did not shrink. No runtime changes or compaction-branch imports.

## 2026-10-08 — Retail Patch 5.2.0 API audit

Pinned page/transclusion and confirmed 2013 retail TOC 50200. Added opt-in parser reuse, owner-preserving handler normalization, discovery sweep and whole-word retirement evidence. [Audit](investigations/patch-5-2-0-api-audit.md).

5.2.0 targeted proof: publication 58/58, own prefork 2/2, scoped integration 15/15, alias 1/1, lib 3/3, Python 89/89; 59 registers/56 extracts with three inherited failures. Mists and format pass; runtime/vendor unchanged.

5.2.0 final gate at 676fb8b24: clean 44/44 and synthetic later audit 45/45, zero failures. Own-log tamper rejected and exact bytes restored. All 191 source IDs accounted; 57 publication gaps/16 prose contracts remain explicitly pending; no runtime changes or retirements.

## 2026-10-08 — Retail 5.2.0 integration

Integrated real 5.3.0–5.4.2 registers against pinned master 5e4e82ef6. Exact 5.4.0 arena-team and 5.3.0 transmog removals resolve gaps 57 → 55, no new gaps. Historical receipts preserved; compact own/external patch-ID and directory-tree mappings replace parser-copy provenance. All 66 registers/63 extracts and supplemental diff reproduce; inherited extract failures unchanged. Logged branch/master retail and Classic acceptance running; no runtime/vendor edits.

5.2.0 integrated acceptance: retail branch/master 62/62 and 61/61; Mists 6/6 each. All 65 other pages/9,990 observations identical. Own prefork 2/2, integration 1/1, Python 98/98, format and Mists check pass; zero non-vendor warnings. Negative rejects exactly 55 → 56. Historical 294 artifacts unchanged; compact mapping 15,523 bytes, largest evidence 568,492 bytes.

5.2.0 integrated portability gate at f4c9e5b5048de4812411c8ebe677a7c33debe4c5: PASS 56/56 clean, 57/57 synthetic later audit, zero failures. Integrated own-sweep log tampering rejected at exact seal; original bytes restored. All acceptance inputs committed; pinned prior-validator inventory 54. No runtime/vendor edits, push, merge or agents.

## 2026-10-08 — Retail Patch 5.1.0 audit

Pinned retail 2012 source/diff, added exhaustive ledger and prefork sweep. Two no-consumer C_PetJournal ID spellings retired at namespace synthesis boundary; existing interval model gets bounded behavior coverage. See [[patch-5-1-0-api-audit]]; targeted proofs pass, including exact same-root/full-frozen-addon startup comparison to master (505 inherited errors), 61 register/58 extract reproductions and 92 Python fixtures. Portable gate PASS: clean 47/47, later 48/48; own-log tampering rejected/restored.

## 2026-10-08 — Retail 5.1.0 integration refresh

Rebased onto 7c3bbbfd3, retaining both parser behaviors and wiki histories. Real 5.2.0–5.4.1 retail successors replace placeholders; eleven original/rebased identities and historical artifacts retained. Worktree-local acceptance in progress; no vendor/canonical/sibling edits or delegation. See [[patch-5-1-0-api-audit]].

5.1.0 refreshed branch checks pass: 17 gaps unchanged, no supersessions; retail sweeps 63/63, Mists 6/6, Python 101/101, own and affected callers, format and non-vendor warning-clean Mists. 67 registers/64 extracts and supplemental diff reproduce; inherited failures unchanged, negative 17 → 18. Archived original validator replays with all fifteen original own/external pins denied. Same-worktree master comparison and final portability/tamper gates pending.

5.1.0 same-worktree master comparisons pass: all 66 other pages/10,153 observations equal pinned master; retail 63 branch/62 master, Mists 6/6 each. Affected journal/namespace integration and library cases match; master pet 21, branch 22 adds only the own absence case. Command ledger and sealed integrated validator derive all counts from files. Final clean/later and two owned-log tamper gates pending.

5.1.0 final integrated gate at 79d15621c07df93096a7ad11e4ff1da16ab9a910: PASS 58/58 clean, 59/59 synthetic later audit, zero failures. Historical and integrated owned-log tampering rejected at exact seals and byte-exact restoration verified. All 311 historical artifacts retained (original validator archived verbatim); compact eleven-own/four-external mapping is 24,005 bytes, largest session file 1,215,071 bytes. All requested proofs committed; no push, merge or delegation.

## 2026-10-08 — Cataclysm Classic 4.4.0 source accounting

[Audit](investigations/patch-4-4-0-api-audit.md): pinned CLASSIC4.4.0 page 580953/revision 6163701/TOC 40400. All twelve nonblank occurrences accounted: six metadata and six UNPROVEN prose rows (seven contracts). Source response, plaintext, ledger, provenance and receipt sealed; nine source-proof tests pass with per-row omission/fabrication/tamper rejection. Existing comma/suffix parser observations do not prove native behavior. No Cata profile, runtime/Cargo, stand-in probes, external expansion or integration changes. Pending 4.4.1 newer-first integration coordinator-owned.

4.4.0 committed source revision `aa465cba4`: nine source tests/extractor pass, disk source/receipt tampering rejected and bytes restored. Shared gate via disposable clones: 60/60 clean, 61/61 later, no failures/oversized files. Acceptance/log seals add two source-proof tests; final current-HEAD replay follows the proof-results commit. [Receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/4.4.0-session-2026-10-08/acceptance.json).

## 2026-10-08 — Cataclysm Classic 4.4.2 source accounting

[Audit](investigations/patch-4-4-2-api-audit.md): page 619773/revision 6303388, literal TOC 40402. Exact ledger: five metadata rows and one substantive modern-auction-house/`C_AuctionHouse` contract UNPROVEN because Cata runtime profile is unsupported. Returned content equals pinned source bytes; external diffs remain unexpanded. No publication register, retail/Mists stand-in, runtime/profile/classifier changes, native proof, delegation, push or merge. Source-proof acceptance at `b5ee99e5b`: five tests and exact plaintext reproduction pass; [receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/4.4.2-session-2026-10-08/source-proof.json) records unchanged tested scope. Source accounting complete; runtime contract remains open independently.

## [2026-10-08] investigation | Cataclysm Classic 4.4.1 source accounting

[Audit](investigations/patch-4-4-1-api-audit.md): page 608915/revision 6234252, TOC 40401. Nineteen exact source rows: seventeen metadata/markup, two API occurrences UNPROVEN without a Cata profile. Direction 4.4.0 → 4.4.1, four literal x counts and incomplete date preserved. Source/serialized-ledger tests include negative controls; no runtime, shared tooling, register, retail retirement or supersession changes. [Receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/4.4.1-session-2026-10-08/source-proof.json): four tests/19 negative cases, extractor pass, clean 60/60 and later 61/61 at 8c93152af; zero failures.

## [2026-10-09] integration | Retail Patch 5.0.4 refresh

[Audit](investigations/patch-5-0-4-api-audit.md): pinned master 1c9984d2e; two merged 5.1.0 pet-ID retirements resolve 159 → 157 gaps, no new gaps or retirements. All 67 other pages / 10,216 observations equal master byte-for-byte. Retail 64/64, Mists 6/6, own cached/bare 2/1, pet-battle integration/prefork/library 36/7/2, namespace 24, Python 115 pass; 68 registers/65 extracts reproduce with three inherited failures. Format/default/Mists checks and startup [] pass, zero non-vendor warnings. Negative rejects 157 → 158. All 54 historical byte streams preserved; compact rebase mapping 13,475 bytes and seven-object pack 77,355 bytes. Gate at 933a32cde passes 63/63 clean and 64/64 later, zero failures; three source/log tamper controls reject and restore. Largest session file 482,854 bytes. Final committed-HEAD replay recorded at completion.

## [2026-10-08] ingest | Patch 5.0.1 retail redirect audit

[Audit](investigations/patch-5-0-1-api-audit.md): pinned revision 5344081 redirects literally to 5.0.4; zero inventory, one metadata-only context ID. Separate p504-page owns destination. No runtime or retirement changes; verification pending.

## [2026-10-08] verification | Patch 5.0.1 redirect boundary

[Audit](investigations/patch-5-0-1-api-audit.md): own 1/1 and retail publication/factory 64/64 pass; fabricated-entry 1 → 0 rejection. Both own outputs `{}` are harness evidence only. Python 119/119, 68 registers/65 extracts plus supplemental diff, format and zero-non-vendor-warning Mists pass; three inherited extraction failures unchanged. Historical sealing and clean/later gates pending.

## [2026-10-08] complete | Patch 5.0.1 redirect audit

[Audit](investigations/patch-5-0-1-api-audit.md): historical redirect to separately owned 5.0.4 complete. Empty inventory and metadata-only context; own `{}` observations give no positive API proof. Own 1/1, publication/factory 64/64, Python 119/119, format and non-vendor-warning-clean Mists pass; 68 registers/65 extracts plus supplemental diff reproduce with three inherited failures unchanged. Historical validator seals 112 own records and 58 prior identities. Clean/later gate at `4de10030584362eb4c1fe37a6e512b4e6e5d555a` PASS 59/59 and 60/60, zero failures; source/log tampering rejected and restored. No runtime, retirement, vendor, push/merge or full-suite changes.

## [2026-10-09] integration | Patch 5.0.1 redirect audit

[Audit](investigations/patch-5-0-1-api-audit.md#integration-and-portability--2026-10-09): canonical `60c203907` rebase, actual 5.0.4 successor at `4cfd86bb2`; zero API rows/one redirect context unchanged. Compact historical replay and absent-object fresh-clone proof recorded through `a0ca448c4`. Retained integrated [own-sweep receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/own-sweep.proof.json) records 1 passed/0 failed with exit explicitly null. Shared gate at `a0ca448c4` [log](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/validator-gate.log)/[SHA-sealed receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/validator-gate.proof.json): exit 0, clean 64/64 and synthetic-later 65/65, zero failures. Independent verifier 159 checked applicability at `189283bce`: 119 retained files/eight archive IDs/seals match, no integration blocker. Historical counts/gaps/extraction limits preserved; zero API rows/one context give no API/native parity or CI-green credit.

## [2026-10-09] development proof | Bounded Patch 4.3.4 API audit

[Audit](investigations/patch-4-3-4-api-audit.md): exact 11 inventory/12 ledger IDs; seven gaps, three retail supersessions and one current absence, zero prose/signature contracts or runtime fixes/retirements. Discovery RED at 5c3bccdf7; own reviewed GREEN 1/1 and negative 7 → 8 at 04f6f5ce1. Own default register/extract replay byte-identical; exact logs, derived accounting, full caller scans and 274,982-byte sparse historical archive retain 74 input files including 64 retail successors. Formatter passes. No unmodeled/native parity, dedicated validator or final acceptance claim; coordinator owns broad/check/Classic/smoke/CI gates. No push/merge/deploy/delegation.

## 2026-10-09 — Patch 4.3.0 source accounting

Pinned source retained; default generator handles 83 identities, both headers match. Existing extractor retains navigation only. [[patch-4-3-0-api-audit]]; own discovery pending.

## 2026-10-09 — Patch 4.3.0 bounded discovery

[[patch-4-3-0-api-audit]]: own sweep 1/1 at df53a1b9e; 58/83 observations satisfy publication/absence, 25 precise gaps retained. Seven removals already absent; full cached-retail/src/tests scans saved. No runtime changes or final gate.

## 2026-10-09 — Patch 4.3.0 bounded handoff

[[patch-4-3-0-api-audit]]: focused accounting/source/seal fixtures 8/8 and added tree identity fixtures 2/2. Publication negative 25 → 26 rejected. Compact root-identity manifests retained below 5 MB per artifact. No final gate; queued 4.3.4 replacement and acceptance remain coordinator-owned.

## 2026-10-09 — Patch 4.2.0 source accounting

Pinned revision 3045158: 63 additions/two removals, one navigation metadata row, no prose/signatures. Existing flags; own retail sweep with two pending successors. [Audit](investigations/patch-4-2-0-api-audit.md).

## 2026-10-09 — Patch 4.2.0 friend index model

Retail-only `BNGetFriendIndex` reads the existing ordered friend list; two missing-global RED cases retained. No native parity; unknown-ID nil inferred. [Audit](investigations/patch-4-2-0-api-audit.md).

## 2026-10-09 — Patch 4.2.0 bounded publication accounting

Own sweep 1/1; ledger 34 bounded/31 gaps/one metadata. Local friend-index 2/2; same-size negative rejects 31 → 32 gaps. Full caller/cache scan retained; no retirements or native parity. Pending 4.3.0/4.3.4 remain coordinator-owned. [Audit](investigations/patch-4-2-0-api-audit.md).

## 2026-10-09 — Patch 4.2.0 development receipts

Source/accounting fixtures 6/6 at `a0db0fa0d`; compact per-command scope/revision ledger and SHA seals retained. Runtime proof remains 2/2 model and 1/1 own sweep; no redundant reruns or final-gate claim. [Audit](investigations/patch-4-2-0-api-audit.md).

## [2026-10-09] source audit | Retail Patch 4.1.0

[Audit](investigations/patch-4-1-0-api-audit.md): local pinned revision 4094671; opt-in Cataclysm bullet parser, complete default extraction. Accounting/development tests pending; no runtime/native proof.

## [2026-10-09] development | Retail Patch 4.1.0 accounting

[Audit](investigations/patch-4-1-0-api-audit.md): 81 publication occurrences, 86 extraction rows, four signatures; 171 IDs, 31 publication/eight prose/four signature limits. Retail happiness absence fixed, Mists state retained. Own prefork 1/1, retail 1/1, Mists 2/2, parser 1/1; negative 31→32. Main owns final acceptance and queued successor integration.

## [2026-10-09] development | Seal retail 4.1.0 receipts

[Audit](investigations/patch-4-1-0-api-audit.md): own validator fixture passes clean copied/no-Git replay and restored source/own-log tamper controls; 23 sealed files, three selected trees, 78 deduplicated blobs in 333,799-byte archive. Frozen register/extract reproduce. Historical proof only; at this capture boundary, main retained final-gate and queued successor integration ownership.

## [2026-10-09] integration | Current retail Patch 4.1.0 accounting

[Audit](investigations/patch-4-1-0-api-audit.md#integration-boundary): actual 4.2.0/4.3.0/4.3.4 successors; sole overlap is 4.3.0 IsIPv6Available removal, 51 matches / 30 gaps, no IPv6 model/native credit. Historical 81 inventory, 50/31 observations, 86 extract rows (78 metadata/eight prose), four signatures and 171 IDs (50 bounded/43 pending/78 metadata) remain frozen; negative 31 → 32 unchanged. Explicit sidecar hashes at 216568b5e preserve all 23 original seals, archive and logs. Retail GetPetHappiness absent; non-retail/Mists state retained. Main reports 69 sweeps pass; Mists missing-file rebase failure awaits retry, runtime build, portability and independent verifier. Native/full-suite/CI unproven. Earlier queued descriptions record historical capture boundaries, not current successor state.


## 2026-10-09 — Retail Patch 4.0.1 source parsing

Added [[patch-4-0-1-api-audit]]: exact supplied source, opt-in labeled inventories, typed breaking references, retained prose/build context and ordered pending successors. Targeted development proof pending.

## 2026-10-09 — Retail Patch 4.0.1 bounded retirements

[[patch-4-0-1-api-audit]]: 419 observations/119 initial mismatches, complete 197-symbol scans, two unused no-op skill headers excluded on modern retail only. 117 publication gaps/four prose limits/one signature gap remain explicit. Parser fixtures 75/75; factory RED retained.

## 2026-10-09 — Retail Patch 4.0.1 targeted GREEN

[[patch-4-0-1-api-audit]]: retail factory 1/1, cached cases 2/2, Mists factory 1/1; exact gaps 119 → 117, scratch negative 117 → 118. Mists cached target requires retail and is not executed. Four historical prose/one signature/native limits remain; no broad/final gate.

## 2026-10-09 — Retail Patch 4.0.1 historical validator implementation

[[patch-4-0-1-api-audit]]: compact own source/tool/successor and cryptographic code-scope pins, historical-only validator and five concrete acceptance/tamper fixtures. Validator RED retained before implementation; no old-object or broad-gate dependency. GREEN pending.

## 2026-10-09 — Retail Patch 4.0.1 validator targeted GREEN/handoff

[[patch-4-0-1-api-audit]]: own validator fixtures 5/5 with Git unavailable, source/log/archive tamper copies rejected and later-state scope preserved. 84 compact inputs, 40 own evidence seals, 2,083,184 archive bytes; no file over 5 MB. At this historical handoff, four retail successors were pending; native limits and final gates stayed main-owned.

## 2026-10-09 — Retail Patch 4.0.1 current documentation reconciliation

[[patch-4-0-1-api-audit]]: actual four retail 4.x successors replace placeholders; 419 rows now have 304 current matches/115 gaps. Only CanTransform/Transform additions are superseded by 4.1 removal, without model credit. Sealed historical 302/117, negative 118 and 42 archive/evidence seals unchanged. Four breaking statements and separate GetItemCooldown numeric-only signature remain UNPROVEN; skill-header retirements remain retail-only, Mists registration unchanged. Separate current receipts and portable-v2 note cross-linked. Main publication 70/70, Mists check/build and built startup `[]` exit 0. Independent formatting check, 75 Python fixtures and v2 fresh-root/no-target/no-Git fixtures 5/5 pass; 74/74 registers reproduce with exits captured, 74/77 extracts reproduce with three inherited failures. Exact v1 validator/context preserved; v2 removes only ROOT/target temporary dependency and updates self-seal metadata. Shared portable gate/current negative/runtime smoke/CI/full suite pending; no all-green acceptance claim. Docs-only reconciliation.

## [2026-10-09] source audit | Wrath Classic Patch 3.4.0

[[patch-3-4-0-api-audit]] records 331 inventory/four summary contracts and 386 raw rows at frozen revision 165668. Partial UnitAura and suffix contracts separate from configured Wrath38001/native30400 proof; no runtime edits. Owned source fixture proof pending.

## [2026-10-09] source fixture | Wrath Classic Patch 3.4.0

[[patch-3-4-0-api-audit]] source accounting GREEN 8/8 at `2497ec7a8`, including 987 omission controls and partial-signature/profile tampering. Source replay/extraction pass; zero runtime/native observations. Portable controls pending.

## [2026-10-09] portable source fixture | Wrath Classic Patch 3.4.0

[[patch-3-4-0-api-audit]] two serialized-source/log seal rejections exit1, originals restored, relocated no-Git replay exit0 with17 historical seals at `30071d654`. Evidence/source scope509611 bytes. Zero runtime/native/factory observations; source-only handoff, parent owns integration/final gates.

## [2026-10-09] investigation | Historical retail Patch 3.3.5 API audit

[Audit](investigations/patch-3-3-5-api-audit.md): local source identity/hashes validated; opt-in list parser, 124 inventory, 69 signatures and 130 extract rows retained. No Classic supersession, runtime changes or native parity credit. Accounting now includes the return-only BNFeaturesEnabled fragment: 324 IDs, 80 matches/44 publication gaps, one inspect-throttle semantic gap and 70 signature limits. Full removed-name scans show no consumers; zero model/retirement changes. Own GREEN 1/1, parser 1/1 and existing chat session test 1/1; negative exits 1 with 44 → 45 gaps. Portable replay GREEN 1/1 at 6c5c8fcf9 passes external relocation without Git/target, synthetic future current closures and source/log/ledger/gap/bundle tamper/restoration. Original archived ledger/gaps/receipts are immutable; later replay proof remains separate. No broad/final gates.


## [2026-10-09] source audit | Retail Patch 3.3.0

[Audit](investigations/patch-3-3-0-api-audit.md): frozen 522376/6055853 identity and hashes match. Eleven literal identities, full summary extraction with opt-in inline XML/attribution. Development accounting pending; Classic history excluded.

## [2026-10-09] development handoff | Retail Patch 3.3.0

[Audit](investigations/patch-3-3-0-api-audit.md): 11 inventory/29 extract/seven signature rows = 47 IDs. Original 9 bounded/25 pending/13 metadata sealed; one literal XML disabled-motion existing-model closure makes current 10/24/13. Own probe 1/1, XML 1/1, real pointer dispatch 1/1, parser 2/2; negative gaps 2→3. Fresh-process portable fixture 1/1 with five serialized tamper/restores, 77 default outcomes unchanged. Separate original/closure archives; queued Retail 333/335/401 main-owned, never Classic3.4. No final gates or native parity claim.

## [2026-10-09] source audit | Historical retail Patch 3.2.0

[Audit](investigations/patch-3-2-0-api-audit.md): supplied page499137/rev4812266 identity and hashes verified; opt-in labelled bullets preserve literal misspelling, signatures, arrays and uncertain removal. Retail queued 3.3.0/3.3.3/3.3.5/4.0.1 slots; actual 4.1+ successors, never Wrath Classic. Accounting and runtime development proof remain open.

## [2026-10-09] development | Historical retail 3.2.0 accounting and receipts

[Audit](investigations/patch-3-2-0-api-audit.md): 43 API/event/array occurrences, 74 full-extract rows, 24 signatures and four slash-tool claims; 145 IDs (30 bounded/88 pending/27 metadata). Own prefork GREEN 1/1, negative 13 → 14 rejected; no model closures or runtime/Classic/vendor changes. Literal typo and uncertain removal retained. Original ledger/gaps/parsers/logs sealed independently of future closures; 81-blob archive, 22 external seals. Fresh-process validator GREEN remains pending; main owns integration/final gates.

## [2026-10-09] development | Retail 3.2.0 portable original replay

[Audit](investigations/patch-3-2-0-api-audit.md#original-receipt-replay): accounting fixtures 3/3 at 106630826, fresh-process clean replay without Git/target/tools or PATH executables. Current future-closure files ignored; serialized source/own-log/ledger/gap tampering rejected at exact seals, bytes restored and clean replay repeated. Original 145-ID/30-match/13-gap history and archive remain frozen. No new models, runtime mutation or independent/final acceptance claim; main owns ordered successor integration.

## [2026-10-09] integration | Retail Patch 3.1.0 documentation handoff

[Audit](investigations/patch-3-1-0-api-audit.md#main-successor-integration--2026-10-09) records integrated `614402d56`, pushed (main handoff). Actual retail 3.2.0/3.3.0/3.3.3/3.3.5/4.0.1 successors applied; `IsPlayerResolutionAvailable` removed from current gaps. Original 49/61, implementer-current 51/59 and two bounded radians fragments remain immutable historical receipts; inferred 52/58 is not observed. Getter reuses nullable facing radians only, no input/default/native parity. Fresh runtime verification/profile/startup/full-suite/CI pending, no acceptance. Documentation-only update; no tests or operational actions.
## [2026-10-09] investigation | Historical retail Patch 3.0.3 source accounting

Initial checkpoint: [audit](investigations/patch-3-0-3-api-audit.md), frozen page560990/revision5407654; source RED retained, historical replay pending then. No runtime/native credit.

## [2026-10-09] evidence | Patch 3.0.2 separate current-retail factory discovery

[Measurement](investigations/patch-3-0-2-api-audit.md#separate-current-retail-factory-measurement--2026-10-09): empty-gap discovery at `982ccc3d9` retains all 373 observations, 185 matches/188 gaps. Exact reviewed identities and classifier limits separate from original 36+1+2 historical seals. Corrected targeted GREEN 7/7 at `57c9f73e3`, all 373 observations identical; negative 188 → 189 at `1fdb73aa6`, same 373 rows/one changed observation. First 6/7 console-control RED retained; corrected current-retail observation is 14 Command records, distinct from CVars. Historical 36+1+2 seals unchanged. No runtime/model/native credit or broad/final acceptance.

## [2026-10-09] evidence | Patch 3.0.3 bounded source development proof

[Audit/proof ledger](investigations/patch-3-0-3-api-audit.md#historical-replay): source GREEN3/3 at `ce0a0e863`, copied original replay/accounting GREEN2/2 at `e50955ee3`; 16 frozen seals/93 snapshots, 17 serialized tamper/restoration controls, 17 omission controls and two literal/credit controls. Eight IDs remain two metadata/six UNPROVEN; zero meaningful closures/runtime edits. Full101-page registry through1.0.0 preserved. Main owns ordered queued retail inputs, integration and native acceptance; no broad/final gates.
## 2026-10-09 — TBC Patch 2.5.4 SOURCE audit

Added [bounded audit](investigations/patch-2-5-4-api-audit.md), spec and own literal ledger: 461 rows/412 occurrences/414 UNPROVEN contracts, separate actual configured interfaces, 8/8 source-only GREEN. Historical seals/copy controls recorded by own proof artifacts; native/integration owned by main.

Patch 2.5.4 copied historical replay at `ae9cb498a`: 27 original seals/28 copied members pass without Git/target/current tools/runtime; serialized ledger/proof/GREEN-log tampering rejected and restored exactly. Original seals remain unchanged; supplemental portable receipts separately sealed. SOURCE-only; native/main integration gates remain open.

## [2026-10-09] measurement | Retail 3.0.3 bare factory discovery

[Separate measurement](investigations/patch-3-0-3-api-audit.md#separate-supported-retail-factory-measurement--2026-10-09): standalone retail factory target, exact three source CVars and unknown negative control; discovery pending. Fresh proof directory, no runtime edits or inherited native/full-UI proof. Original seals/IDs preserved.

## [2026-10-09] measurement | Retail 3.0.3 factory discovery results

[Separate measurement](investigations/patch-3-0-3-api-audit.md#separate-supported-retail-factory-measurement--2026-10-09): empty-gap discovery at `2f8f3596d` exit 101, 1/2 tests; exactly one match/two gaps. Bindings value/default `"1"`, exact misspelled config/macros nil/nil. Unknown control passes; reviewed exact-result regression added, GREEN pending commit. Fresh ledger/full streams/hashes; original 16 seals/eight historical IDs preserved. No runtime changes, sync/native/full-UI proof or warning suppression.

## [2026-10-09] proof | Retail 3.0.3 bare factory GREEN

[Separate measurement](investigations/patch-3-0-3-api-audit.md#separate-supported-retail-factory-measurement--2026-10-09): reviewed test/observations committed before targeted GREEN at `7ac3902cf`, exit 0 3/3; all three sweep observations byte-identical to discovery. One published bindings CVar (`"1"`/`"1"`), two absent exact config/macros names; unknown nil/nil boundary passes. Fresh full streams/receipts/hashes, original 16 seals/eight historical source IDs unchanged. Warnings retained unsuppressed; no runtime changes or final/native/loaded-UI/sync acceptance. Later docs/evidence-only changes do not invalidate targeted proof. Main owns integration/native gates.

## 2026-10-09 — historical retail 2.1.0 source ingest

[Audit](investigations/patch-2-1-0-api-audit.md) and [spec](../specs/patch-2-1-0-source-accounting.md): full raw/default-rendered accounting; profiling/secure/template/macro/layout/fix boundaries preserved; no linked expansion or runtime/native observations. Source-only targeted proof pending.

## 2026-10-09 — historical retail 2.1.0 bounded development proof

[Audit](investigations/patch-2-1-0-api-audit.md): 92 occurrences/150 raw rows/19 headers/124 signature records, 344 source gaps. Four distinct source fixtures and copied-process fixture GREEN; 971 omissions, one overclaim and 19 serialized seal/manifest tamper-restorations pass. Original 18 seals/101 snapshots unchanged; later receipts separate. Zero runtime/native/model credit; main publication/native/integration gates remain unowned by this source slice.

## [2026-10-09] investigation | Historical retail Patch 2.0.1 SOURCE audit

[Audit](investigations/patch-2-0-1-api-audit.md): initial pins/RED retained; bounded SOURCE audit now has 316 rows, 35 headers, 295 occurrences, 206 signature fragments, 280 UNPROVEN prose rows and 12 unexpanded references. SOURCE 6/6 at 5075cf42b; original/current copied historical fixtures 2/2 at 717009936 and 1/1 at 939d8b73b. 1,655/1,657 omission controls; 19/10 disk rejection-restorations. Eighteen original seals/114 snapshots unchanged, nine separate current seals. Zero runtime/native/model/Classic credit; main owns publication/integration.
## 2026-10-09 — 1.60.1 literal SOURCE accounting

- Frozen 707613/6902509 byte pins and 101-page registry endpoint retained offline; no shared generator default/flag changes.
- Full row/signature/prose/header/reference ledger, two literal count mismatches and configured/source/native identity separation added in [audit](investigations/patch-1-60-1-api-audit.md).
- Owned SOURCE RED 8 failures retained; narrow existing-model player-name probe added, no production runtime change or native credit.

## 2026-10-09 — 1.60.1 bounded SOURCE proof

- Own source fixtures GREEN 8/8 at `88ce70325`, 5,916 omission controls; copied empty-PATH/no-Git/target/current-tools replay and disk ledger/red-log rejection/exact restoration pass.
- Original 19 seals remain immutable (largest 3,326,475 bytes); eight independent current receipts/claims seals retained. Full preparation logs compressed losslessly below 5 MB.
- Existing configured UnitName player-state target is unexecuted: cheap isolated Cargo dependency CoW snapshot failed cross-device, then unsupported on the same filesystem. No original cache/production runtime changes or model/native credit. Scope remains SOURCE only; no broad/final gates.
## 2026-10-09 — Patch 1.15.9 SOURCE audit

- Added [independent audit](investigations/patch-1-15-9-api-audit.md) and [spec](../specs/patch-1-15-9-source-accounting.md); own literal SOURCE RED/GREEN8/8, no runtime/native/model credit or TBC receipt mutation. Historical controls next.

## 2026-10-09 — Patch 1.15.9 compact historical controls

- [Audit](investigations/patch-1-15-9-api-audit.md): source commit07c93b3b5, original history308aeda25; validator/copy8/8/default bytes pass. Serialized ledger/log reject and restore exactly; 18 original seals unchanged, five later receipt seals, 20-member101361-byte archive. No runtime/native/integration/final gates.
## [2026-10-09] investigation | Patch 1.15.6 literal SOURCE accounting

[Audit](investigations/patch-1-15-6-api-audit.md): frozen619994/6281951, TOC11506. Four nonblank rows/three metadata/one UNPROVEN, two unexpanded linked diffs, one navigation template/header; zero explicit APIs/prose/signatures. Configured Era/Anniversary11507 is not native proof. Pending same-Era1.15.7 inflight/1.15.8/1.15.9, no foreign supersession or runtime/model/native credit. Own RED eight expected failures; main integration/native/final gates separate.

## [2026-10-09] proof | Patch 1.15.6 frozen SOURCE replay

[Audit](investigations/patch-1-15-6-api-audit.md): SOURCE8/8 at `910fefc68`; portable3/3 at `d01aae433`, fresh copied SOURCE8/8 and default register byte replay. Serialized ledger/log seal controls reject and restore exactly. Original34 seals/map unchanged; 35-member/101,120-byte archive and six separately sealed later artifacts/map. Four rows/two UNPROVEN links, no runtime/model/native/final credit. Pending same-Era1.15.7 inflight/1.15.8/1.15.9 remain unapplied; main integration/gates separate.

## [2026-10-09] investigation | Era Patch 1.15.3 literal SOURCE accounting

[Audit](investigations/patch-1-15-3-api-audit.md): frozen593663/6114194,11503; six rows/five UNPROVEN summary/link contracts. Dragonflight10.2.7 and Cataclysm4.4.0 subset references unexpanded; distinct Gethe4.4.0/Ketho1.15.2 bases retained. SOURCE-only, own RED10/GREEN10 at4b957a6cf; portable RED3/GREEN3 and copied10/default bytes at7621e4627. Serialized ledger/log reject/restored,50 original seals unchanged;51-member archive/six later receipt seals. Zero runtime/model/native credit. Main owns six ordered Era successors and final gates.
## [2026-10-09] source audit | Patch 1.15.2 literal SOURCE

[Audit](investigations/patch-1-15-2-api-audit.md): frozen583919/6061806 identity/hashes verified; six nonblank rows, four UNPROVEN summary/link contracts, two headers and navigation. Dragonflight10.2.6 subset unexpanded; no explicit APIs/signatures or runtime/model/native credit. Own RED9/portable RED3 retained; GREEN/copied seals pending. Main owns Era integration/native/final gates.

## [2026-10-09] development proof | Era 1.15.2 SOURCE

[Audit](investigations/patch-1-15-2-api-audit.md): own SOURCE GREEN9/9 at24f83c282;20 omissions rejected; historical default register empty, not API compatibility proof. Original54 seals/55-member archive retained; copied GREEN pending. Four contracts UNPROVEN; no runtime/model/native or integration credit.

## [2026-10-09] copied SOURCE proof | Patch 1.15.2

[Audit](investigations/patch-1-15-2-api-audit.md): SOURCE9/9 at24f83c282; portable3/3 at7724baf8a includes copied SOURCE9/9/validator/default-byte replay and serialized ledger/log seal rejections/exact restorations. Original54 seals/55-member archive unchanged; six later receipts sealed separately. Six source rows/four contracts UNPROVEN, Dragonflight10.2.6 subset unexpanded; zero runtime/model/native credit. Main owns Era successor integration/native/final gates.
## [2026-10-09] investigation | Patch1.15.1 frozen source and alias boundary

[Audit](investigations/patch-1-15-1-api-audit.md): frozen577687/5998991;9 rows,2 enum occurrences,7 contracts/no signatures. SOURCE RED8/GREEN8 at3045ff2a9; portable RED3/GREEN3 at714277147, copied SOURCE8/default-byte replay, serialized ledger/log reject/restore;57 immutable originals/9 separate receipt seals. Standalone headless Era GREEN1/1 at714277147: unchanged pinned official Lua uses existing IsPublicBuild=true and raw named values2=2. Two bounded direct-existing-state declaration rows/five UNPROVEN; no native/full-loading/C_Seasons credit. Bare absence loading boundary, not defect. Seven existing simulator warnings +six vendor deprecations retained; main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.14.4 frozen SOURCE audit

[Audit](investigations/patch-1-14-4-api-audit.md): frozen267043/2581777 identity verified before derivation. Own SOURCE RED11/portable RED3 retained; all-Wrath3.4.0/1/2 inclusion and unspecified Dragonflight10.0.0..10.1.5 subset kept separate/unexpanded. Zero runtime/model/native credit; main owns integration/gates.

## [2026-10-09] investigation | Patch 1.14.4 SOURCE GREEN

[Audit](investigations/patch-1-14-4-api-audit.md): SOURCE11/11 at183437dc5; eight rows/four metadata/four UNPROVEN, eleven contracts (three prose/six wiki/two diff), two headers/one unexpanded template, zero inventory/signatures. Original seals/archive captured; portable replay pending. No runtime or foreign supersession.

## [2026-10-09] investigation | Patch 1.14.4 copied SOURCE proof

[Audit](investigations/patch-1-14-4-api-audit.md): portable3/3 atfb6e6ba53; copied SOURCE11/11/validator/default-byte replay and both serialized ledger/log seal rejections/exact restorations. Original67 seals unchanged;68-member archive, four separate current receipt seals. Wrath all-change inclusion and Dragonflight subset stay distinct/unexpanded; eleven contracts UNPROVEN. No runtime/model/native/foreign supersession; main owns ordered Era integration/gates.
## [2026-10-09] investigation | Frozen Era Patch 1.14.3

[Audit](investigations/patch-1-14-3-api-audit.md): page480026/revision4615755, source11403/build43639 distinct from configured11507.412 literal inventory occurrences,463 nonblank rows,188 unspecified signatures,14 headers/14 prose limits/27 unexpanded links. Qualified TBC2.5.4 sync comparison is not foreign supersession. SOURCE/portable RED retained; bounded GREEN/current measurement pending. Main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.14.3 bounded evidence retained

[Audit](investigations/patch-1-14-3-api-audit.md): SOURCE8/portable3 GREEN,54 original seals unchanged; current factory286 matches/126 mismatches and exact126-ID regression GREEN1 at a6a10d654. No model/native credit or production changes. Shared-classifier import adds18 dead-code warnings; seven simulator/six vendor warnings retained unsuppressed. Main owns final gates.
## [2026-10-09] investigation | Patch 1.14.2 frozen SOURCE audit

[Audit](investigations/patch-1-14-2-api-audit.md): frozen236101/2290155, source11402 vs configuredEra11507;36 nonblank/seven inventory/14 UNPROVEN contracts/four unspecified signatures/three hidden defaults. Own SOURCE RED8/GREEN8; no runtime/model/native credit. Portable controls and separate current CVar getters pending; main owns integration/native/gates.

## [2026-10-09] proof | Patch 1.14.2 portable SOURCE and current Era getters

[Audit](investigations/patch-1-14-2-api-audit.md):72 original seals unchanged,73-member145111-byte archive;portable RED3/GREEN3 and copied SOURCE8/default-byte replay,serialized ledger/log rejection/restoration. Separate Era11507 getter1/1 at02df0b0e0:two exact `1` defaults/current values;telemetry and unknown nil/nil. Seven existing warnings;no LED/native/runtime repair. Main owns successors/integration/native/final gates.


## [2026-10-09] ingest | Frozen Era1.14.1

[Literal audit](investigations/patch-1-14-1-api-audit.md) retains59 inventory contracts and full source; meaningful model review records exact remaining boundaries. SOURCE RED/GREEN8; portable/direct-state work remains separate.

## [2026-10-09] evidence | Era1.14.1 portable and current getter proof

[Audit](investigations/patch-1-14-1-api-audit.md): at `a6d38f864`, portable GREEN3/3 includes copied SOURCE8/default-byte register+extract replay and both serialized tamper/restorations;160 original seals unchanged. Offline headlessEra standalone getter-state GREEN1/1, no runtime edits/native/signature/default credit. Actual tested code and later receipts separate; main owns integration/native/final gates.

## [2026-10-09] retention | Bounded Era narrow-helper integration

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#era-narrow-helper-integration-bounded-pass) links retained independent report, receipts/hash scopes/comparison and streams; 32 original files / 1,155,904 bytes preserved byte-identically, original seals untouched. First Era transcript/no-timestamps caveat retained; no native/model/event-producer credit. Existing page only: index unchanged. No tests or runtime changes.

## 2026-10-09 — Patch 1.13.7 frozen SOURCE accounting

Added [literal audit](investigations/patch-1-13-7-api-audit.md) and [spec](../specs/patch-1-13-7-source-accounting.md). Raw25/extract5/inventory5,all behavior UNPROVEN; queued1.14.0/1 and integrated1.14.2–1.15.9 unapplied. SOURCE RED8 retained; targeted GREEN/portable pending.

## 2026-10-09 — Patch 1.13.7 own SOURCE/portable receipts

SOURCE GREEN8/8 at0b39afb17,77 omission controls; portable GREEN3/3 at7fe5edac1 after retained RED3. Fresh copied SOURCE8/default generator+extractor byte equality, serialized ledger/log seal rejections and exact restorations. Original55 seals unchanged,56-member archive/five separate receipt seals. Zero model/runtime/native credit; main owns integration/final gates.

## [2026-10-09] investigation | Patch 1.13.5 frozen SOURCE accounting

[Audit](investigations/patch-1-13-5-api-audit.md): frozen398847/3835002;31nonblank rows,3globals/2events,5unknown signatures,2prose rows,5headings/2matching counts,7links/7templates/2named refs;14UNPROVEN contracts. Threat defaults and generic bag capacity do not model reinstatement/log range/authenticator entitlement. Concurrent1.13.6 queued separately; main orders1.13.6 before1.13.5. Own SOURCE RED8 retained; no runtime/model/native credit. Default register exact; default extractor existing ref-web failure retained. Targeted/copy proof pending; main owns integration/final gates.

## [2026-10-09] proof | Patch 1.13.5 copied SOURCE controls

[Audit](investigations/patch-1-13-5-api-audit.md): SOURCE8/8 atb1a35a773;103 omission controls. Portable3/3 and own historical validator exit0 atb6efab100: copied SOURCE8/default-generator byte replay/default-extractor existing failure, both serialized ledger/log seal rejections and exact restorations.70 original seals unchanged;71-member157330-byte archive and7 separate later receipt seals. All14contracts UNPROVEN; no runtime/model/native credit or final gates. Concurrent1.13.6 placeholder separate; main orders1.13.6 before1.13.5.

## [2026-10-09] ingest | Controlled prefork controller independent retention

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#controlled-controller-independent-epoch): development RED0/3, failed first GREEN0/3 and corrected3/3 preserved; independent controlled3/3 exit0 at96e88494a. Retained35 development/6 independent files byte-identically with separate hash/privacy/exclusion manifests; inspected build incident is narrative only, missing receipts not invented. Earlier103 evidence members unchanged, including original4-body/21-generic epoch. Only literal bounded controlled requirement closes; empty-cache/marker-pack/read-only-hook wiring limits, non-Retail/cache/all-profile/full-suite gates remain open. Main's full-suite-1791579722.service submission only and captured CI in_progress retained; no polling, tests/builds, source edits, delegation, commit/push/deploy or Mists result claim.

## [2026-10-09] ingest | Exact prefork fixture RED/GREEN retention

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#exact-startup-fixtures-retained-redgreen-epoch): immutable initial macro RED and `3de874658` GREEN, 4/4 original bodies postfork, conformance21/21, epoch listings2325/10681. Separate retention manifest binds71 original files/2,758,400bytes with71/71 matching hashes; environment key-name review found no actual secret fields. Spec marks only bounded proven criteria; non-Retail execution and exhaustive per-group coverage open. Pre-repair fmt command/post-repair layout inspection distinguished; six vendor deprecations remain. Full suite `unitfull-suite-1791563703.service` submitted, NOT passed; no parent completion or fresh execution.

## [2026-10-09] ingest | Older Era independent SOURCE epoch

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#era1144-and-113765-retained-independent-source-epoch): 1.14.4/1.13.7/6/5 SOURCE34/34 canonical and copied, portable12/12,280+42 seals unchanged; bare Era factory2/2 at actual `bf8598e1d`, requested `3de874658`. Historical1.14.0 `textureErrorColors` removal differs from current presence; no successor application/native/model credit. Retained70 original files/765,499bytes,70/70 hash matches plus separate manifest; environment key-name review found no actual secret fields. Scratch trees excluded, thirteen diagnostics retained, no fresh execution or parent completion.

## 2026-10-09 — Patch1.13.4 frozen source accounting

Ingested [audit](investigations/patch-1-13-4-api-audit.md): literal SOURCE boundaries and existing current Era totem lifecycle kept separate. SOURCE/portable development proof pending; no native/final acceptance.

## 2026-10-09 — Patch1.13.4 bounded development proof

[Audit](investigations/patch-1-13-4-api-audit.md): SOURCE8/8, Era existing totem lifecycle1/1, separate same-Era successor3/3, portable3/3;112 immutable originals and two exact serialized restorations.18 actual successor ledgers, only1.14.0 commentator removal overlaps; no new runtime or historical/native closure. Main integrates1.13.4 before1.13.3.

## 2026-10-09 — Patch1.13.2 frozen SOURCE implementation

Owned p1132-page/base9252c6cc9; exact frozen115161/6471351, literal2758 inventory,2838raw rows; source RED8 retained. No runtime/model/native claims. [Audit](investigations/patch-1-13-2-api-audit.md); portable replay/current subset pending.

## 2026-10-09 — Patch1.13.2 original seals and separate precedence

SOURCE8/8 ata3cc2a2269, existing bare Era storage1/1 at15d12138f, portable3/3 atc5436865b with89original seals. Actual20same-Era ledger comparison derived581identity overlaps/580source occurrences; no historical/native closures. Targeted successor RED3 retained; GREEN pending. [Audit](investigations/patch-1-13-2-api-audit.md).

## 2026-10-09 — Patch1.13.2 bounded page handoff

SOURCE8/8, current Era generic-storage1/1, portable3/3, actual-successor3/3 and receipt-validator3/3 preserved at their exact epochs. Original89seals/archive unchanged; separate receipt map extended administratively. All5011historical contracts remain UNPROVEN;20same-Era actual inputs yield581identity overlaps, zero semantic/native closures.13existing manifest/library/binary diagnostic warnings retained. No runtime edits or final gates. [Audit](investigations/patch-1-13-2-api-audit.md).

## [2026-10-09] investigation | Historical Retail 1.12.0 frozen redirect

[Audit](investigations/patch-1-12-0-api-audit.md): exact frozen redirect, registry101, SOURCE RED5/GREEN5 and unchanged historical tool default bytes; one UNPROVEN target contract, no meaningful model/native credit. Original Retail successors separate from Classic/Forever; queued1.13.2 integration order only.

## [2026-10-09] measurement | Historical Retail 1.12.0 portable SOURCE epoch

[Audit](investigations/patch-1-12-0-api-audit.md): source361348ba1/log cleanup a14e7e536/archive3364a24c8;23original seals/24members/47,289bytes unchanged. Fresh copied SOURCE5/5, portable3/3, validator/default byte replay pass with PATH disabled; serialized ledger/log rejected and exactly restored. Seven separate receipt seals. Zero model/native credit; main owns integration/final gates.

## [2026-10-09] investigation | Historical Retail Patch 1.11.0 redirect SOURCE audit

[Audit](investigations/patch-1-11-0-api-audit.md): frozen109825/1074793, 45-byte redirect; one metadata row/one unexpanded target/one UNPROVEN contract, zero local inventory/model/runtime/native credit. Own RED5/SOURCE GREEN5 at3d224c81a; portable RED3/copied SOURCE5/portable GREEN3 at27e8ba9c1, serialized ledger/log rejection and exact restoration. Original24 seals unchanged; six separate receipts,25-member48326byte archive. Queued1.12.0 retained separately, pending behind1.13.2 and unapplied. Main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.10.2 frozen redirect SOURCE audit

[Audit](investigations/patch-1-10-2-api-audit.md): frozen465540/4475520, exact45-byte redirect; one metadata row/one unexpanded target/one UNPROVEN contract, zero API/signature/default/model/runtime/native subset. Own SOURCE RED5/GREEN5 atd69bbfdcc; copied SOURCE5 and portable3 at4e34482d2, exact default-byte/error replay and both serialized tamper rejections/restorations. Original26 seals/27-member50,127-byte archive unchanged; six later receipt seals separate. Queued1.11.0 behind1.13.2/1.12.0 unapplied; separate histories. Main owns integration/native/final gates.

## [2026-10-09] investigation | Patch 1.10.0 frozen redirect SOURCE audit

[Audit](investigations/patch-1-10-0-api-audit.md): frozen385987/3714298,45 bytes; one metadata row/unexpanded link/UNPROVEN contract, zero local declarations or model/runtime/native subset. Own SOURCE RED5/GREEN5 at `ea3ae8a44`; portable RED3/GREEN3 plus copied SOURCE5 at `a60968689`, both serialized tamper rejections/exact restorations.25 original seals/26-member49,534-byte archive unchanged; seven separately sealed later artifacts. Frozen1.10.1 queue unchanged; later main integration `3d1a41407` is separate context. Retail/Era/Forever distinct; main owns independent proof/integration/final acceptance.

## 2026-10-09 | Patch 1.8.0 frozen SOURCE implementation

Own exact body/response/manifest-linked registry101 verified before derivation. Retained SOURCE RED5/portable RED3; redirect only, target unexpanded, zero meaningful model/runtime/native subset. [Audit](investigations/patch-1-8-0-api-audit.md); GREEN pending, main owns integration/gates.

## 2026-10-09 | Patch 1.8.0 SOURCE GREEN and immutable archive

SOURCE GREEN5/5 at44ebe2cb2; copied own-base defaults/errors retained. Original source/evidence seals and data-only replay archive frozen; portable GREEN pending.

## 2026-10-09 | Patch 1.8.0 portable SOURCE receipts

Fresh immutable copied validator/SOURCE5/portable3 ata3e47eb41; exact default bytes/errors, both serialized ledger/log rejection/restoration. Original40 seals and41-member52,231-byte archive unchanged; later actual receipts separately sealed. Zero meaningful model/runtime/native subset. [Audit](investigations/patch-1-8-0-api-audit.md); main owns ordered integration/independent/final gates.

## [2026-10-09] investigation | Patch 1.6.0 frozen redirect SOURCE audit

[Audit](investigations/patch-1-6-0-api-audit.md): frozen310843/2998524;45-byte redirect, one row/link/UNPROVEN contract, registry101. Own SOURCE RED5/GREEN5 at61fa2a1fa (25 ledger controls); copied SOURCE5/portable3/validator at a0e7ba901.30 original seals/31-member53,161-byte archive unchanged; both serialized tamper rejections/exact restorations. Seven separate later receipt seals; no runtime/model/native credit or parent acceptance. No local declarations or grounded model/native subset; target unexpanded, queued1.7.0 and1.8.0 behind1.9.0 separately unapplied. Main owns integration/acceptance.

## [2026-10-09] ingest | Patch 1.5.0 SOURCE accounting

Own frozen identity verified before derivation; SOURCE RED6/portable RED3 retained. [Audit](investigations/patch-1-5-0-api-audit.md) bounds empty local inventory and unapplied frozen contexts; no runtime/native/parent credit. SOURCE GREEN6/6 at231bc7d2e; portable GREEN pending.

## [2026-10-09] copied SOURCE proof | Patch 1.5.0

Own SOURCE6/6 at231bc7d2e; immutable31-seal/32-member53,739-byte archive ata4f4d59ba. Actual copied SOURCE6/portable3 and validator exit0 atd209973b3; default bytes/errors and both serialized ledger/log reject/exact restoration. Seven later receipts separately sealed. [Audit](investigations/patch-1-5-0-api-audit.md); no native/model/runtime/parent closure, main owns acceptance.

## [2026-10-09] retained proof | Historical/headless, GUI, Mists and target discovery

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md): historical Transmog/headless order1/1 each at4163299fa; GUI order/hit-grid1/1 atb02b9f544, compile success output with missing exit disclosed. Mists typecheck exit0, interrupted integration compile and wrappers0/3 executed. Historical target index HTML only, no revision source/behavior closure. Privacy exclusions and byte-identical retention manifests recorded; no broad reruns or parent completion.

## 2026-10-09: Patch 1.3.0 frozen literal SOURCE accounting

Added [audit](investigations/patch-1-3-0-api-audit.md) and [spec](../specs/patch-1-3-0-source-accounting.md). Verified350208/3376287 frozen source/registry101; own RED8/portable RED3 retained; SOURCE GREEN8/8 atbe25624b1, copied SOURCE8/portable3 at3ea5b20ba;46 original seals/47-member62573byte archive immutable, separate later receipts. SOURCE only; no runtime/native acceptance.

## [2026-10-09] investigation | Patch 1.0.0 frozen literal SOURCE audit

[Integrated SOURCE proof](investigations/integrated-source-and-factory-proof-2026-10-09.md#final-literal-retail-pages--integrated-source-pass-only): frozen67688/5580410,37407bytes;854 name-only inventory/854 unspecified signatures,859raw rows/859UNPROVEN contracts,856unexpanded links,2headers/0counts,2prose,1template. Registry101 endpoint is not parent closure. Own SOURCE RED8/portable RED3 retained; SOURCE GREEN8/8 at039cfa29d (4287 omissions); fresh copied SOURCE8/portable3 atf616d6481, default bytes/errors and both serialized ledger/log rejection/exact restoration.42original seals/43-member155329-byte archive unchanged;14later receipt artifacts separately sealed. No model/runtime/native credit; queued1.1.0/1.3.0/1.4.0/1.5.0 separate/unapplied; main owns target research/integration/full acceptance.

## [2026-10-09] integrated proof | Seven Retail redirect slices

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md): actuale20c472ca copiedSOURCE38/38,portable21/21,validators7/7;231original+70separate seals and238archive members intact. Fourteen serialized tamper rejection/restoration controls;249 retained artifacts. No runtime/model/native/parent closure.

## [2026-10-09] integrated proof | Final literal Retail pages

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md):1.4/1.3/1.1/1.0SOURCE30/30,portable12/12,currentcategory3/3,validators4/4. Actuale20c472ca/1b505c7c1epochs;182original+69receipt+3extensionseals intact,8tamper rejection/restoration pairs.54artifacts retained; fullmerged streams, separate channelsunproven. Registryendpoint notbehavior/native/parentclosure.

## [2026-10-09] fixture correction | Typed deterministic duration binding

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md): retained source-equivalent41f1abbebartifactCVar1/1 and scalar-durationRED0/1. Duration consumer now supplies real objects on explicitmanualclock0 and customcallback readsremainingduration; allvisible strings unchanged. No runtimechange; correctedexecutionpending serializedcompile.22proofartifacts retained.

## [2026-10-09] formatter policy | Modern typed setter versus stale callback fixture

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md):4142f3d41compileexit0,batch6/7failure atcustomtableSetFormatter. PinnedAPIrequiresNumericFormatter; modernvalidatorpreventslegacycallback. Fixture/spec nowtesttypedrejectionandretainnumericoutput8; no runtimepatch/nativeparity. EarlierRED/static/compiledreceipts retainedseparately. ExactSHA CI success iscompilecoverage: actualretailtests/Mistssmoke/parity/releaseproof disabled/skipped; fullparentstillopen.

## [2026-10-09] bounded proof | Typed formatter7/7, other failures preserved

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md):941140fd6lockedcompileexit0,formatter7/7 withdocumentedNumericFormattertyping andrealDurationObjects. SeparateManagedAura0/1 flags18; threeEditModeinitializerREDs0/3 beforepostconditions. Original scalarRED and6/7epoch preserved; Garrison actualdependencycheckout foundbutcatalogrowsunproved. Sixmanifestdeprecations/fullparentgates remain; no broad rerun.

## [2026-10-09] fixture correction | Preserve actual ManagedAura phases

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md): exactnativephaseRED flags18 retained. Fixture removes syntheticphase replacement/counters, usesUpdateAllAuras whilehidden, thenassertsarmed/dirty throughhidden tickandclean/Disabled acrossvisibleticks. Runtime/vendorunchanged; correctedexecutionpending.

## [2026-10-09] reference | Preserve observed TOC game-type tokens

[[toc-game-type-tokens]] preserves twelve observed literals with exact local TOC lines, selected-source SHA-256 identities, and cache metadata. Separates filename suffixes, simulator aliases, native recognition, and annotation grammar; BCC and unknown-token semantics remain unproven. Documentation/source-capture only; no inventory rerun, tests, builds, network, vendor/cache mutation, or commit.

## [2026-10-09] evidence | Callstack stage trace and separate failed attempts

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#callstack-stage-trace--compiled-diagnostic-exact-test-fail) retains 31 files /2,442,479 bytes with hash/byte identity and bounded privacy counts; [GC audit](investigations/gc-rooting-audit.md#debug-getter-diagnostic-follow-up-2026-10-09) reconciled. First trace compile exit0, exact lib test FAIL101; Nil until temporary bootstrap then Function through final GC/pre-probe, no first writer/GC cause. Source line7 GetCallstackHeight is not VM-offset proof. Same-chunk follow-up unexecuted: orderly reboot SIGTERM at17:26:57CDT, retry two links FAIL101/build-finished false; complete compiler-message records retained separately. No binary, broad artifact copy, builds/tests/checks or cleanup; six selected invalidation paths undeleted pending shared lock. Standalone warning count unverified; parent OPEN.

## [2026-10-09] investigation | Controlled linker rebuild evidence integration

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#linker-controlled-rebuild--compile-pass-bounded-runtime-2-pass--1-fail) and [GC audit](investigations/gc-rooting-audit.md#secret-wrapper-boundary-observation): held-lock six-path invalidation, source equality, compile exit0/JSON success, currency/search one PASS each, debug one FAIL101 before secretwrap completion/getter calls. Source-line callee inference rejected; no precise linker cause/runtime fix. Now-present independent audit plus bounded worker/controller/epoch/maps and selected primary-source errata retained:70 files/2,490,261 bytes, hash/privacy manifest, no binaries/raw whole-cache/other secrets. Six manifest deprecations; marker/wrapper follow-up unexecuted in this epoch. Separate230718 startup verifier/counts excluded; frozen receipts/index/runtime/tests unchanged. Parent OPEN; docs/evidence only, no execution gates or operations.

## [2026-10-09] evidence | Test-only fixture precondition supplement

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#test-only-fixture-preconditions--bounded-documentation-supplement) fills detail not recorded by ff4585f30: explicit enUS grouping, saved/disabled/restored OnTextChanged with preserved counts, Big21/Buff22 metadata22/23, owned B28 tempdir and explicitly visible GameTooltip ordering controls. Existing audit505/source1fac gives only 611 two exact PASS cases; 21b four exact cases remain unexecuted pending main build. Relevant specs audited without contract rewrite; main errata/native-probe absence limits retained. Eleven bounded development files/61,758 bytes retained with SHA-256/privacy manifest; no whole raw logs/binaries/new native credit. Only proof/log/evidence changed; no tests/builds/checks or operational actions. Parent OPEN; no final acceptance.

## [2026-10-09] investigation | Standalone startup-warning evidence integration

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#standalone-startup-warnings--independent-audit-complete-not-clean): independent230718 capture audit COMPLETE at compiled1fac15bd0e, normal full third-party/noSavedVars/soundDisabled, normal exit0;4995 lines/one marker,7 distinct Lua errors/89 suppressed/96 occurrences,8 warnings/1 loading Lua-error addon/0 load failures;7 warning details conditional. EditMode cache still loaded; binary and4044 cache hashes match. Clean startup FAIL, not current21b test proof or other-profile acceptance; older Mists/audit96 unchanged. Seven screened artifacts123339 bytes plus byte-hash/privacy manifest retained; no raw streams/private payload. Proof/log only; no tests/builds/checks/push/deploy/delegation. Parent OPEN.

## [2026-10-09] evidence | Bounded producer and 88-file audit retention

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#independent-88-file-retention-audit--unchanged-historical-scope) retains independent report/proof for unchanged ff4585/5e4/287 scope:88 files/2,675,358 bytes, immutable/working/available-original identity88/88. Separate report/proof retention:2 files/60,566 bytes. [Producer boundary](investigations/integrated-source-and-factory-proof-2026-10-09.md#ellesmere-producer-boundary--bounded-saved-diagnostic) retains screened audit report/proof/privacy and private-safe submission/outcome selections:5 files/8,476 bytes, separate SHA-256/size manifest. Saved232433 epoch/source1fac: IsUsingGamepad=nil, C_GamePad=table, IsEnabled=function after nil-call headline; candidate hashes equal, not selected-root/loaded-byte/original-capture provenance. No raw streams/addon-source files/private profiles/account payload copied; no native parity/runtime fix/current-HEAD acceptance. Original three bundles unchanged;40d2 cooldown GREEN pending, parent OPEN. Evidence/SSOT/log only; no tests/builds/checks/network/operations/delegation/push; .code-index.db preserved.

## [2026-10-09] pending proof | Explicit-wrap clamp precondition

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#tooltip-clamp-fixture--hidden-sizing-cause-corrected-green-pending) records inspected `ce485eb623`: owned400×300, unchanged geometry/anchors and four edge assertions, long row explicitly wrapped. Original unwrapped416.7 rectangle remains RED; compiler40d2 excludes ce/0769/1fb/f448, current GREEN unexecuted. No production width/clamp change or native overflow guarantee. Inspected `93d100546` is whitespace-only spell_api formatting; reported direct main file-check exit0 lacks inspected receipt, no rerun. SSOT/log only; parent OPEN.

## [2026-10-09] evidence | Completed 40d2 six-case independent audit

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#marker-and-three-fixtures--independent-5-pass--1-fail) integrates existing audit20261009T233707Z: compiler ended October9 23:38 UTC; runtime/audit October10 UTC. Cases1–4/6 each selected1/PASS1; case5 selected1/FAIL1 exit101.33 screened files/54,638 bytes plus SHA256/size/privacy retention manifest; no raw stderr/identity traces, binaries, whole compiler streams, private addon/WTF/profile/account payload copied.3,839 snapshot equality/11 scoped commit hashes verified; full commit comparison INCOMPLETE after cancelled cat-file incident/missing log, compile-time binary-hash gap explicit. Old marker RED and later f448 roundtrip/0769/1fb/ce exclusions preserved. Source-goal OPEN; no full/native/current-HEAD acceptance. Docs/evidence only; no reruns/reconstructed logs/tests/builds/checks/network/ops/delegation/push.

## [2026-10-09] evidence | Four-case October10 UTC audit and hidden-tooltip correction

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#native-four-case-audit--3-pass--1-tooltip-fail): existing epoch20261010T003551Z/source2d6, audited October10 00:50:21 UTC, three exact PASS/Tooltip FAIL101; wrapped right416.7/height58, bottom assertion unreached. SetOwner hides/AddLine does not Show/renderer skips invisible sizing; eager51*14*.55+24=416.7 and17+15+2+24=58 explain rectangle, not evidence for viewport cap. Supersedes earlier wrap-only precondition interpretation, preserves both RED epochs. Inspected96baf restores original nonwrapped row and shows both clamp controls; geometry/edge assertions unchanged, no production change, latest GREEN pending. a2 warning-report source/docs separate, compiled pending; no clean-startup claim. Two screened byte-identical audit receipts24,211 bytes plus hash/size/privacy manifest; no raw logs/private payload. Snapshot equality3839, bounded10-file commit comparison, six deprecations and provenance exclusions retained; parent OPEN. Docs/evidence only; no code/build/test/check/network/ops/delegation/push.

## [2026-10-09] evidence | Owner-budget metadata audit and retained local frame

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#owner-budget-error-metadata--source-audit-only-goal-open): `1f50ffbc` source-only stderr failure metadata under existing timing flag; actual owner/event and public limit/usage snapshots, not native cause. No quota change/error suppression; compilation/startup capture pending, source goal OPEN. Separate SAFE metadata-only loopback5903 Raw1920×1080/8294400B/one rectangle/1.233s receipt retained with hash/privacy manifest; no pixels/authentication/input/remote-viewer/tunnel credit. Older browser200 separate. Docs/evidence only.

## [2026-10-09] investigation | TOC locale root and pending BOM repair

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#toc-locale-selection-and-bom-metadata--later-runtime-green-pending) records inspected `9131dd8f9`, main-reported fresh startup/BOM evidence, and separate pending BOM implementation/runtime proof. Existing fc824 14-case PASS remains epoch-bound; next combined build not queued. Docs only; no raw payload copies or execution credit.

## [2026-10-09] confirmation | BOM source implemented, GREEN pending

Updated [SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#toc-locale-selection-and-bom-metadata--later-runtime-green-pending), pipeline and linked sanitized aggregate after inspecting `958ea1ad0`. Preserved epoch-specific proof; compile planning remains main-owned after integration. Docs only; no native/raw/private copies, builds/tests/delegation/operations.

## [2026-10-09] confirmation | Completed TOC runtime audit retained

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#completed-86f272-toc-runtime-audit--parent-open) links three byte-identical sanitized audit outputs; historical proof and remaining startup failures stay epoch-bound. [Later source-only changes](investigations/integrated-source-and-factory-proof-2026-10-09.md#later-mists-oracle-and-finite-budget-probe--source-only-runtime-pending) receive no runtime acceptance. No raw/private streams, builds, pushes or delegation.

## [2026-10-09] docs | Frame metatable source correction

[Current source representation](investigations/method-dispatch-refactor.md#current-state-fixed): shared registration, attached filtered `__index` clones, no `is_method_allowed` registry or established all-type dispatch. Historical491-row/31-name delta differs from11,985-row baseline total; docs-only source inspection, no runtime/native proof.

## [2026-10-09] audit | Fresh default probe and Mists sanitized retention

Updated existing [proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#fresh-default-probe-and-mists-runtime-audits--exact-epochs-parent-open) and index; twelve sanitized audit files retained byte-identically with retention hashes. Exact epochs and bounded acceptance remain separate;741 runtime pending, historical NotFound failures not behavior RED. No raw/private captures, source/AGENTS edits, builds/tests, delegation, operations or push; `.code-index.db` untouched.

## [2026-10-09] audit | Bounded881 saved evidence retention

[Existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#saved-three-owner-timing-full-suite-and-mists-evidence--bounded-881) retains sanitized three-owner, timing, frozen6751 comparison and Mists014 reports/aggregates/hashes. Main review controls withheld currency claims; fresh518 audit excluded, autohide unchecked/unexecuted, current CurrencyGREEN unproven. Historical failures and production10M unchanged; parent OPEN. UTC October10 receipts are October9 US local. Docs only; code-index preserved.

## [2026-10-10] correction | Mists014 original panic evidence

[SSOT correction](evidence/bounded-881/mists-currency/correction.md) supersedes prior absent-evidence withholding: main regex missed parenthesized thread IDs. Original860 field RED accepted at120 nil/false versus true/true and149 nil/nil versus90/90; supplemental518 confirms values in a separate RED epoch. Historical entry/reports/review and original seals retained unchanged; updated main review retained separately with new hashes. Field fix4231/fixture4b GREEN unverified; autohide518 pending; parent OPEN. Docs only, no raw streams/vendor payloads; code-index preserved.


## [2026-10-10] correction | Bounded native units do not require container lock

[Current bounded native workflow](investigations/integrated-source-and-factory-proof-2026-10-09.md#current-bounded-native-workflow-correction--2026-10-10) supersedes the native shared-lock instruction; historical epochs remain unchanged. Exact submission receipts, unchanged jobs12/CPU12/memory16GiB/resource guards and required Mists sealed-copy artifact recorded there. Three old units finished without cancellation; no runtime PASS claim. SSOT/index/log only; code-index preserved.

## [2026-10-10] audit | Mists source refresh, runtime incomplete

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-source-refresh--matched-source-historical-incomplete-runtime-sync): matched Gethe classic/local product5.5.4.70268; exact path accounting and failed055426 sync recorded separately. Historical proof epochs retained; current vendor-input proof and baseline acceptance OPEN. Resource/credit claims unchanged/unverified.

## [2026-10-10] audit | Mists GlobalColor source rows; bounded GREEN, startup FAIL

[Existing proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-globalcolor-rows--independently-checked-source-rgb-only-correction) records four actual70268 rows and independent extraction/reader checks. Literal AARRGGBB is RGB-only correction; encoded alpha0 retained, native GetRGBA/alpha parity unproven. Tests committed4cc371997; two RED cases exit101, unchanged GREEN2/2 exit0 at46dedc057. Startup still FAIL: one self-anchor plus wrapper. Matching2974-path inputs and failed baseline reconciled together; no native parity or startup acceptance. Private vendor payloads not published.

## [2026-10-10] correction | Current Mists source-refresh summaries

[Current SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-globalcolor-rows--independently-checked-source-rgb-only-correction) now names committed `8fda45877` and final independent source/cache/baseline continuity proof. Index points to that current scope; incomplete-sync and38/42 startup epochs remain historical. Corrected bounded-GREEN headline; startup/native limits unchanged. Wiki-only audit; no evidence copies, commits, builds or delegation.

## [2026-10-10] correction | Installed native full-suite runner

[Current workflow SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#current-bounded-native-workflow-correction--2026-10-10) records independent installed/source receipt proof for `488cd43ec`; historical `aa9004` wrapper proof preserved. Six subprocess fixtures are not real-suite acceptance. Reported `bc58b43b5` unit `full-suite-1791621531` has no result/PASS; CI unverified. Existing absent admission guard and live-enforcement limits explicit. Docs only; no builds, delegation or commits.

## [2026-10-10] docs | Separate Mists fade PASS; original cast RED

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#mists-separate-cast-fade-probe--pass-original-cast-red) records inspected091411 build/source-equality/exact exit0 receipts and normal0.25/0.55s fade observations. Original immediate-hidden assertion remains RED; fixture decision pending, not3/3/native parity. Earlier0854 epoch2 chat PASS, self-anchor baseline and Garrison/snapshot full-suite gaps preserved. Docs only; no code, commits, builds or delegation.

## [2026-10-10] audit | Patch 3.3.0 normal-file TOC varargs coverage

Updated [existing private-table row](investigations/patch-3-3-0-api-audit.md#current-bounded-reconciliation) after test commit `9d074f6a8`: direct-helper proof separate from actual TOC-driven normal-file name/shared-table/isolation assertions. New runtime PENDING; bootstrap-to-normal identity unknown per existing spec. XML acceptance and broader SSOT unchanged; no native/all-profile claim. Docs only; no builds, operations or commits.

## [2026-10-10] audit | Normal TOC private-table exact bounded PASS

[Proof SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#normal-toc-private-table--exact-bounded-pass): saved164122/test9d074f6a8 compile0/source equality, exact reached1/PASS1 exit0, artifact hash/unchanged and fmt0 independently checked; sanitized receipts sealed. Later count-map3c36 separate; no current whole-checkout/bootstrap/native/all-profile acceptance. Docs/evidence only; no builds, operations, delegation or commits.

## [2026-10-10] audit | Child auto-hide and manual prefork guard

[Bounded acceptance](investigations/integrated-source-and-factory-proof-2026-10-09.md#auto-hide-child-rectangle-and-manual-prefork-rejection--bounded-acceptance): genuine-driver AutoHide3/3, original cases unchanged; unsupported manual capability reaches exact target compile_error with valid Retail profile. [c6bc suite delta](investigations/fullsuite-c6bc-2026-10-10.md) retains14,999PASS/3unchangedFAIL/19skips and corrected cached21 PASS. Current-source5aa suite queued asynchronously; native/profile/parent gates remain open.

## [2026-10-10] audit | Saved b048 receipt retention — FAIL

Updated [saved b048 investigation](investigations/fullsuite-b048-2026-10-10.md), integrated SSOT and scoped index/log statements from external independent report/handoff:15,006PASS/4FAIL/19skips,15,010executions without deduplication. Original3 failures historical; newly observed CPU threshold not proven regression. Later helper/event/map excluded. Collected service cannot prove invocation/acceptance or erase saved successful executions. Sanitized report and byte-identical results JSON sealed under `data/patch-api/evidence/narrow-repairs-2026-10-09/integrated/fullsuite-b048/`; older receipts preserved. Docs/receipt update only; no builds/checks/tests/commits/delegation/cwd change/Bash. Main owns commit; parent OPEN.

## 2026-10-10 — MapDisplay bounded docs/retention

Reconciled [contract](../specs/map-display-info.md), [existing model investigation](investigations/map-display-info-model.md), integrated SSOT/index with independent default86 PASS and P8011 PASS/historical validatorPASS; retained sanitized PTR33+51=84 receipts/correction/hashes. Final PTR independent audit admits84/84 PASS; other five shared-state compile checks exit0/source equality, current getter excluded, six dependency manifest deprecations each. Native/runtime acceptance unknown; parent OPEN. No tests/check/build/source edits/commit/delegation; frozen history untouched.

## [2026-10-11] observation | Fresh Wrath factory/control capture

Added separate [Wrath receipt boundary](investigations/patch-3-4-2-api-audit.md#fresh-simulator-factorycontrol-capture--2026-10-11-utc): six actual factory/control cases independently admitted PASS/exit0 on a previously sealed integration artifact;155 observations byte-identical,72matches/83pinned mismatches. No fresh compilation or155behavior/native/loaded-UI acceptance; historical accounting and parent OPEN unchanged.

## [2026-10-11] observation | Four-profile stock startup — not clean

Added separate [stock receipt matrix](investigations/stock-api-startup-2026-10-10.md#later-four-profile-normal-captures--2026-10-11-utc): provenance admitted, Mists marker/exit0 with2Lua signatures/2occurrences; Wrath/Era/Anniversary missing-source/install aborts. Four cached normal artifact materializations exit0;653fresh each, not fresh compilation/speedup. Original Mists hidden assertion, native/full-addon/all-profile cleanliness and parent remain OPEN.

## [2026-10-11] audit | Shared legacy-aura controls — limited assertions

Added separate [retry receipt](investigations/patch-3-1-0-api-audit.md#later-shared-legacy-aura-controls--2026-10-11-utc):16/16 executions admitted,8distinct existing controls×Wrath/Mists, initial0case resource block preserved. Previously sealed artifacts, no rebuild; only default-fixture existence/nil/count/three non-nil fields. Tuple/caster/order/native gaps, frozen historical ledger and parent OPEN unchanged.

## [2026-10-11] audit | Saved469 suite — FAIL

Added [469 investigation](investigations/fullsuite-469-2026-10-11.md) and small sanitized receipts:15,021PASS/3FAIL/19skips,15,024executed, no deduplication. Unit2/Boolean3, Retail aura8 and original prefork auxiliary4 PASS are already inside totals. Same three failure identities as956; Garrison new-label not regression evidence. Budget test PASS this execution not timing repair/stability. Parent/native/other-profile acceptance OPEN; no replay.

## [2026-10-11] audit | Seven-profile legacy-aura controls — limited scope

Added [seven-build matrix](investigations/patch-3-1-0-api-audit.md#remaining-profile-aura-controls--2026-10-11-utc) with four admitted32case partitions; combined separate Wrath/Mists16 and Retail8alreadyinside suite469 yields56profile cases of8distinct limited tests. No rebuild/native/tuple/caster/fullhandoff claim. User-directed source-input blocks remain, no transfer/sync; frozen historical ledger unchanged.

## [2026-10-11] audit | Mists corrected-parent follow-up

[Retained follow-up](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/mists-source-fade-phase-2026-10-11/parent-followup/README.md): authenticated171434 epoch, corrected original1PASS and fade-control1PASS, two unique executions. Later strict lock/anchor checks pass; earlier4e parentFAIL/fade1PASS preserved. Startup errors/native uncertainty/full handoff remain open. Garrison7635fef91 import repair follows duplicate-macro COMPILE_FAILED/zero cases, not query RED.

## [2026-10-11] implementation | Approved C API query producers

[Current stage](investigations/integrated-source-and-factory-proof-2026-10-09.md#garrison-addon-compatible-catalog--testspec-stage-2026-10-11): b58020420 implements explicit achievement relation projection and seven school-mask/enUS Garrison labels after authenticated runtime RED8+3 failures. Only two current publication-gap rows removed; frozen history unchanged. GREEN/preservation/startup pending; generic secret RED boundaries remain unproved. Full handoff OPEN.

## [2026-10-11] audit | Query partial GREEN and color-root correction

[Retained packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/achievement-garrison-policy-2026-10-11/README.md): authenticated b580174814,121PASS/1consumerFAIL/122unique; achievement/reward/catalog/originalGarrison/publications PASS, normal[]0,fmt/check0. Authentic consumer advances to niltextColor129.33 restores four missing engine globals using explicitMists-source simulatorpalette, notfakefixturedependency/Retail-nativeclaim; follow-up pending. EarlierRED/zero-case/fullsuitFAIL records preserved; handoffOPEN.

## [2026-10-11] audit | Authentic Garrison consumer reaches strict messages

[Color follow-up](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/adventures-color-green-2026-10-11/README.md): authenticated33/180245,fourGarrcolor/catalognames+original1PASS,fiveunique,normal[]0,fmt/check0. StrictFire/Holyformattedmessagesexecute; oldnilcatalog/niltextColor failures preserved. ba413gatingkeepsRetailbodiesandenablessixremainingpureprofiles;matrix/finalasynchronoussuitepending,notnative/fullhandoffcompletion.

## [2026-10-11] audit | Shared query profile partial matrix and compile CPU

[Retained packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/shared-query-profiles-2026-10-11/README.md):five remaining-profile lanes47PASS plus earlierRetail11=58/sixconfigs; independent2316/2326. Forever pending,67conditional. Five compile-window unit-cgroup samples/freshness records retained; logicalCPU-eq notexclusiveRust/physicalcores/controlledspeedup. No old builds rerun or vendor-input acquisition; broad/handoffOPEN.

## [2026-10-11] audit | Shared query matrix completes pure-model coverage

[Final packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/shared-query-profiles-2026-10-11/README.md):2336authenticatesForever9PASS afterfivefailedadmissions;56new+Retail11=67pure/sevenconfigs, matrixFINISHED/fmt0. Earlierpartial58 preserved. Six unitcompileCPUwindows retained, notnative/loadedaddon/controlledspeedup. Finalbroad stillcapacity-gated, handoffOPEN.

## [2026-10-11] audit | Final-suite queue exhausts capacity admission

[Admission packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/query-final-suite-admission-2026-10-11/README.md): ten checks declined, RESOURCE_BLOCKED/zero cases/no submission. Last load63 exceeds required<24; guards preserved. Historical suite failures,67 pure query executions and separate116 currency executions remain revision-scoped. Final broad proof and handoffOPEN.

## [2026-10-11] audit | Inline XML scroll saved proof reconciled

[Contract](../specs/xml-scroll-arguments.md) and [packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/xml-scroll-saved-suite-2026-10-11/README.md): three exact saved1dcc PASS rows, already within totals. Two reports retain selected source comparison, not fresh current-HEAD/cache/native proof. Historical RED, unrelated prefork failure and parentOPEN preserved; no build or suite rerun.

## [2026-10-11] audit | Frozen final-suite retry submitted

[Submission packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/query-final-suite-submission-2026-10-11/README.md): admitted20:07:30Z/load16.76/RAM29.62GiB/no relevant Cargo or duplicate. Installed runner submitted frozenba413e8e1 as full-suite-1791749250.service; outcome pending, not PASS/FAIL or acceptance. Initial ten-check zero-case block and67/116/XML3 scopes preserved. ProductChoice waits for actual job completion and its own capacity guard; parentOPEN.

## [2026-10-11] audit | Frozen ba suite complete — FAIL

[Final packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/query-final-suite-result-2026-10-11/README.md): independent2406 authenticates15,038PASS/3FAIL/19skips/15,041executed, phase exits100/0/100. Original Garrison plus8achievement/4Garrison-bootstrap PASS already inside totals. Startup/talent budget assertions and cold CASC encoding-key lookup fail; unchanged relevant test/source paths and priorPASS do not establish causality. Native/input/resource provenance remains bounded; full handoffOPEN. No broad replay for docs.

## [2026-10-11] investigation | Reduced ProductChoice and isolated ba controls

[Anchor packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/productchoice-declaration-probe-2026-10-11/README.md) retains215919 compile/run0 and two fresh reduced inputs: returned self-anchor Err/recorded[] versus parent/sibling controlOk. [Controls](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ba-isolated-perf-controls-2026-10-11/README.md) retain220436 two logicalPASS, startup3.68s and talent rounded delta59.66µs; shared existing binary/no Cargo rebuild. Independent2430/2438 authenticate new artifacts once. LoadedFAIL3 remains; no source fix/native claim/causality, full handoffOPEN.

## [2026-10-11] verification | Reversed StatusBar range preservation

[Contract](../specs/widget-range-validation.md) and [SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#reversed-statusbar-range--preservation-coverage-2026-10-11): test-only6a4801a40 adds pending interpolation/reversed bounds assertion. Independent2445 authenticates16 widget +1 distinct lifecycle PASS, compile/fmt/check0 and readability; new seal authenticated once. No producer/native-policy change; ba broad FAIL unchanged, full handoff OPEN. Nonbinary packet retained; no rerun.

## [2026-10-11] observation | Talent tick stage ledger

[SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#talent-stage-diagnostic--private-observations-2026-10-11) records one private compile/runtime0 and54 observations, not tests. Retained absent-cache/count/whole-call and Cargo-metadata identity limits; independent2459 pending. Initial epoch collision occurred before Rust; retry1 compiled once. No production/vendor/threshold change, rerun or loaded-failure repair. Broad FAIL/full handoff OPEN.

## [2026-10-11] verification | Talent observational coherence

[Independent gate](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/talent-stage-diagnostic-2026-10-11/independent-report.md)2459 authenticates only the new probe once and verifies54 raw observations/source/readability/exact aggregates. Total steady-baseline mean594197/12ns; all visible-cache snapshotsnull, tracked647→653 not fired counts. Reports copied; no runtime/check/hash rerun. This closes observational coherence only, not loaded ba FAIL, native or full handoff acceptance.

## [2026-10-11] observation | Current CASC encoding prefix

[Prefix SSOT](investigations/integrated-source-and-factory-proof-2026-10-09.md#casc-encoding-candidate--current-prefix-2026-10-11) retains one34-byte main observation and cached interpretation. Rejected old11186 absence claim; currentdata174 has BLTE/+30 and matching9-byte key prefix. Full-key/BE-size differences are ignored by asset-resolver, not failure cause. Zero new index/payload reads; metadata/retention gate pending. Effective historical lookup/decode/cold-cache and broad FAIL/full goal OPEN unchanged.

## [2026-10-11] verification | CASC cached-prefix coherence

[Independent gate](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/casc-encoding-header-2026-10-11/report.md)2463 verifies cached34-byte math/packed decoding/primary-source limits and initial4copies6439bytes/10paths. ZERO game-file reads by verifier; archive existence/read-count/stat remain main snapshot metadata. Reports copied by main; no historical/effective lookup/payload/root repair or native acceptance. Broad FAIL/full handoff OPEN.

## [2026-10-11 local] regression | Authentic visible-count RED

[Counter packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/talent-visible-count-2026-10-11/README.md) retains c7/newcase0PASS1FAIL: collector0vs1 after public visibility/name/script/callback1 preconditions, independent2469 newartifactauthonce. Hidden/re-show assertions unreached; oldperformancecontrols0executions. Replaced optional-cache default with visible registered IDs through existing ancestor predicate, test-only; GREEN/final checks pending. No vendor/production/threshold change or loaded/native acceptance.

## [2026-10-11 local] verification | Registered-update collector GREEN

[Final gate](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/talent-visible-count-2026-10-11/green/green-independent-report.md)2472 closes boundedcollectorrepair:3logicalPASS0FAIL (newcallback/ancestorvisibility/name regression+original2), not5recapcases. First2470source/artifact/readability/fmt proof reused; defaultcheck0/six inheritedwarnings. Literalregisteredset includesOnUpdate OR OnPostUpdate andancestorvisibility, not mode/firedcounts. Rawlatency baseline435.58µs/talent450.17µs/max489.31µs/roundeddelta14.59µs; no loadedcause/native/addon/fullhandoff acceptance. GREENpacket retained, no rebuild/rerun/rehash.

## 2026-10-12 — Friend-name committed source; acceptance pending

[Current Friend audit](investigations/patch-8-1-0-api-audit.md#current-retailptr-friend-name-query--2026-10-12) links [status spec](../specs/friend-info-name-query.md). Docs-only reconciliation; requirements/historical counts unchanged, no current-retry GREEN or public packet.

## 2026-10-12 — Friend query and unchanged popup bounded proof

[Status spec](../specs/friend-info-name-query.md) records independent current behavioral/source/check acceptance; [packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/friend-info-exact-2026-10-12/README.md) keeps new/reused executions, original failures and authentication receipts separate. Retention gate independently PASS; no native/full-handoff promotion.

## 2026-10-12 — Suite533c and current publication reconciliation

[Suite investigation](investigations/fullsuite-533c-2026-10-12.md) links public full-count/limit SSOT; [dated publication subsection](investigations/patch-8-1-0-api-audit.md#current-publication-reconciliation--2026-10-12) separates saved FAIL, independent2877 original-prefork bounded PASS and frozen8.1/BA history. Current direct map owns classification; validator9424/e48 final9/9 tests and real validator independently2879 PASS/capture unchanged; combined retention/link/privacy independently2886 PASS, parent OPEN. Old BA selectors PASS without causal repair/body-time/cache-provenance or historical-equivalence credit. Four-file wiki-only ingest; no commits, builds, tests, seals, operations or delegation.

## 2026-10-12 — Live Retail GUI publication packet

[Packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/live-retail-gui-providers-2026-10-12/README.md) · [Existing publication investigation](investigations/patch-8-1-0-api-audit.md#current-publication-reconciliation--2026-10-12).

## 2026-10-12 — GUIDIsPlayer source-stage inventory

[Existing API investigation](investigations/patch-8-1-0-api-audit.md#guidisplayer--source-stage-2026-10-12) links modeled source `d6d8de29a`, Retail/PTR registration gates and owning spec without duplicating its contract. Retail RED0/9 at `76f405e1d` retained; GREEN async pending. Required-string/closed-world policy is not native validation; no runtime/publication credit or changes to 533c FAIL, frozen BA or gap captures. Wiki-only update; no tests/build/ops/commit.

## [2026-10-12] docs | GUID bounded final reconciliation

Updated [GUID contract](../specs/guid-is-player.md), [publication spec](../specs/patch-8-1-0-publication-sweep.md) and [current audit](investigations/patch-8-1-0-api-audit.md#guidisplayer--bounded-current-verification-2026-10-12) from main-verified reports: bounded behavior/publication/check/retry-validator PASS, historical failures preserved. Packet owns details; independent2939 retention/link/privacy PASS at19988, original RED JSON NOT_RECOVERED and async broad-suite result PENDING. Reconstructed RED JSON not byte-exact/original NOT_RECOVERED; native/earlier-profile/external/gaps/full handoff OPEN. Only five authorized docs edited; no execution, authentication, delegation or commit.

## [2026-10-12] docs | Saved d21 broad PASS reconciliation

[Current audit](investigations/patch-8-1-0-api-audit.md#saved-d21-broad-result--2026-10-12) records saved broad PASS and main-confirmed original BA/auxiliary rows; [new broad packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/fullsuite-d21-2026-10-12/README.md) owns counts/raw result/log/proof, creation by main and retention verified by independent2944 checks/2945 semantic correction. Original word-only checker FAIL preserved/rejected as noncontract. Existing GUID independent2939 retention PASS unchanged. Historical533cFAIL/BA3FAIL, source-stage pending history and RED JSON NOT_RECOVERED/disclosure preserved. No successful body-timing/cache-content/historical-equivalence/causal/native credit; GUI authenticated-user review, native/other-profile acceptance, credits, Pi provenance and full handoff OPEN. Five authorized docs only; no tests/build/ops/commit/authentication/delegation.


## [2026-10-12] audit | EditMode active selection — source repair, GREEN pending

[Selection investigation](investigations/editmode-layout.md#active-selection-correction--2026-10-12) preserves the superseded savedordinal/remap rationale: unchanged Blizzard prepends Modern/Classic without offset; character active2 selects Classic, simulator remap incorrectly selected4/Widescreen. Genuine fresh file-import whole-startup RED at `653e829f1` failed selection, geometry unreached. Committed `057b65d3d` removes setup remap; explicit name uses preset count + savedordinal, existing positive numeric custom ordinal/ID resolution moves into override producer, no provenance flag/fallback. Named/snapshot tests and fresh override full-consumer control added; Later Retail GREEN at `7d9d9f621`: startup2/cache10/Enter3, corrected normal Classic329×40/zero Lua errors, fmt/default check PASS. [Packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/edit-mode-enter-2026-10-12/README.md) retains failures and scoped outputs. Current owned GUI observes horizontal Classic; user/native/PTR acceptance and full handoff open. [Contract](../specs/edit-mode-layout-selection.md). Wiki-only audit; no builds/tests/delegation, vendor/WTF writes or commit.

## [2026-10-13] docs | UI widget manager state

Added [bounded system inventory](systems/ui-widget-manager-state.md) and index link for `67775404d`: C_API records versus ordinary frames, cached Blizzard manager ownership, exact 36-set demo initializer, and synchronous membership feeds with independent snapshots. Preserved `6a852c322` cached-container RED, pending current validation, and remaining HUD/unit/StatusBar/CaptureBar gaps. Only page/index/log changed; no tests, builds, source/spec edits, commits, or delegation. Main owns immediate docs commit.

## 2026-10-13 — Separate saved receipts

Linked [Mists](investigations/mists-cast-startup-visibility.md#current-selected-body-receipt--2026-10-13) and [performance](investigations/test-suite-performance.md#separate-current-phase-observation--2026-10-13) owning checkpoints without changing historical payloads.


## [2026-10-14] docs | Registered supplied widget source checkpoint

Updated [manager inventory](systems/ui-widget-manager-state.md#doublestatusbar--textureandtext-scaffold-checkpoint--2026-10-14), both owning contracts and 8.2.0 owner/audit after `8645aaf0a` + `a62c81768`. Preserved initial absence-only4 PASS versus genuine populated Retail4 PASS /8 FAIL, pending independent4706 classification and no behavioral GREEN. Row135 alone reconciled; requested54→53 differs from committed53→52, explicitly retained. Row134 unchanged; zero evidenced DoubleStatusBar publication rows. Docs-only; no workloads/builds/delegation.

## [2026-10-14] source | Tagged symbolizer protocol

[Performance source checkpoint](investigations/test-suite-performance.md#upstream-tagged-symbolizer-source--2026-10-14) establishes upstream v7.2.10 framing/default5000ms only. Installed-build equivalence and execution cause remain unproved; failed controls retained.


## [2026-10-14] evidence | Two-widget bounded final documentation

[Manager](systems/ui-widget-manager-state.md#doublestatusbar--textureandtext-scaffold-checkpoint--2026-10-14) and [coverage](reference/coverage-matrix.md#two-supplied-widget-producers--bounded-update-2026-10-14) link independent Retail/PTR17-case gates, Retail owning1 and format/default check; historical failures/zero-launch receipts retained. [983 page](investigations/fullsuite-983f02-2026-10-14.md) links new215-text packet without replacing historical FAIL. Async broad submission has no result credit.

## [2026-10-14] evidence | Terminal broad run independently accounted

[Suite owner](investigations/fullsuite-983f02-2026-10-14.md#terminal-broad-run-4fc115b93--2026-10-14) records `4fc115b93` integration11039 PASS/19 unidentified skips, prefork2324 primary+4 supplemental PASS, lib1999 PASS, exact argv and sampled resource limits. Warnings, historical983 FAIL and artifact-identity limits preserved; later TextWithSubtext and broader acceptance remain separate.

## [2026-10-14] source | TextWithSubtext producer after populated RED

[Manager owner](../specs/ui-widget-manager-state.md#textwithsubtext-producer-checkpoint--2026-10-14) records `e37f5426a` complete27 projection/shared selector policy after independent Retail1 PASS/7 FAIL. Cached activation was not reached in that RED.

## [2026-10-14] evidence | TextWithSubtext bounded profile gates

[Manager gate](../specs/ui-widget-manager-state.md#current-bounded-textwithsubtext-verification--2026-10-14) records independent Retail/PTR11 each, complete supplied queries/security and cached two-line lifecycle. Startup/check limits, historical failures and setup discrepancies remain; [owning publication status](../specs/patch-10-0-2-publication-sweep.md#owning-after-checkpoint--2026-10-14) and broader acceptance are separate.

## [2026-10-14] source | TextureAndTextRow passive scaffold

[TextureAndTextRow checkpoint](systems/ui-widget-manager-state.md#textureandtextrow-passive-checkpoint--2026-10-14) records the input/test scaffold; modeled getter and behavioral RED/GREEN remain pending.

## [2026-10-14] source | TextColumnRow passive inputs and authored tests

[Manager checkpoint](systems/ui-widget-manager-state.md#textcolumnrow-passive-checkpoint--2026-10-14) links supplied records/type-21 feeds and six uncompiled/unexecuted cases. Populated RED precedes getter implementation; native parity remains unproved.

## [2026-10-14] source | TextColumnRow producer after eight-case RED

[Manager checkpoint](systems/ui-widget-manager-state.md#textcolumnrow-passive-checkpoint--2026-10-14) and [owning contract](../specs/ui-widget-text-column-row.md#current-source-checkpoint--2026-10-14) supersede the passive-stage status above: `dcd2fbd12` adds getter/projector/registration after actual eight-case Retail populated-result RED at `9a60ded79`. Producer GREEN, cached lifecycle/security and native parity remain unproved.

## [2026-10-15] docs | Windows evidence filename portability

Updated [existing Windows investigation](investigations/windows-port-build.md#evidence-filename-portability--2026-10-15) and [index](index.md): main-supplied 115-name correction, unchanged raw logs, one live `/log` exception with refreshed digest, five candidate metadata/live-reference documents and preserved private originals. Historical scope/snapshot/source paths remain historical. Lexical/static proof only; native Windows checkout open, no general long-path or Docker stderr resolution, release/tag/push change or independent adoption claim. Docs only; no code/tests/evidence edits, commits, builds/runtime/network or delegation.

## [2026-10-15] source | Forever explicit watch membership

[API checkpoint](systems/lua-api.md#forever-supplied-quest-difficulty) links the [owning membership contract](../specs/forever-quest-difficulty.md#ordinary-watch-membership-follow-up--bounded-model-execution) for historical `df5bc6537`: bounded source/format audit PASS; runtime then UNEXECUTED and real unchanged whole-vendor Track All/Untrack All, POI toggle and tracker consumer verification pending. Historical source40a28 PASS and startup10/14 FAIL remain separate, including the earlier mutation/event RED. Reconciled only touched quest/watch summaries; no new compile/runtime/native/profile/startup acceptance.

## [2026-10-15] evidence | Public offer rich-log RED

[Existing quest wiki](systems/lua-api.md#public-offer-rich-log-state-split) links the [owning coherence contract](../specs/quest-offer-rich-log-coherence.md) and [central saved receipt](../baselines/README.md#public-offer-rich-log-coherence-red--2026-10-15): sourcef94 public acceptance0 PASS/1 FAIL at final Rust assertion; separate lightweight controls13 PASS. First source90 compile failure is not RED. Independent saved-runtime reconciliation PASS; user rich-metadata choice pending, with no production/default/baseline changes. Prior sourcef91 watch/normal GREEN and startup10/14 FAIL remain separate.

## [2026-10-15] docs | DoubleIconAndText passive scaffold and selector RED

[Manager checkpoint](systems/ui-widget-manager-state.md#doubleiconandtext-passive-scaffold-and-selector-red--2026-10-15) and index now link the owning contract SSOT: `4cb2b5e98` supplied record/empty environment map/type5 normal feed is UNCOMPILED/UNEXECUTED, with no projection/getter registration/demo/native defaults. First actual selector RED at `a56e11267` is one unique FAIL/exit101 after the existing-manager control passed; nested summaries are not two cases. Exact independent audit and private main erratum paths recorded; mode0700 correction leaves frozen evidence unchanged. Broader lifecycle/popup/performance/parent remain open. Owning spec and unrelated subtext preserved; docs only, no builds/tests/code/delegation/commit. Earlier log's selector-unrun wording is historical and superseded by this checkpoint.

## [2026-10-15] evidence | C2/C7 independent bounded saved-runtime acceptance

[EditBox receipt](../specs/editbox-text-position-selection.md#saved-retail-execution--2026-10-15) owns exact reached counts and completed independent audit; [C7 owner](../specs/button-active-font-state.md#saved-retail-execution--2026-10-15), current matrix/index and inventories updated. Earlier pending-audit entries remain historical. Unexpected ESC nil-call is not an injected control or fixed by prior baseline acknowledgement. Saved scroll failures remain: fixture repair `d374c9520` committed but UNCOMPILED/UNEXECUTED. Genuine scrolling probe reaches PASS but exits1 with MailFrame XML argument failure; consumer acceptance remains open, Wrath guard intact; all-profile/startup/check/full-suite/parent gates OPEN. No broad C2 GREEN. Docs only; no code/tests/build/check/runtime/commit/delegation.

## [2026-10-15] docs | Saved03769 XML/scroll and genuine Retail consumer acceptance

Updated [shared owner](../specs/editbox-text-position-selection.md#saved-xmlscroll-and-genuine-consumer-acceptance), XML/scroll owners, widget inventories/matrix and index from independent saved build/seal/runtime reports. Actual font ticks and original cached consumer accepted within bounded Retail scope; stdout marker order is libc/Rust buffering, not pre-tick error collection. Historical REDs and earlier proof totals retained; ESC diagnostic unfixed, Wrath guard/shared gate intact. Wrath build ACTIVE; full suite submitted without verdict, not polled. Broader gates OPEN. Docs only; no code/tests/build/check/runtime/commit/delegation.

## Source audit | Fullsuite39 bounded follow-ups

Reconciled source-only attribution for `f00f230fe`, `593e543f5` and `655f0698b`: deferred ScrollFrame fixture observation, exactly two resolved 9.1.0 widget gap removals, and top-eight phase diagnostics with unchanged budgets. See [fixture owner](../specs/scrollframe-script-bindings.md#library-fixture-reconciliation), [publication owner](../specs/patch-9-1-0-publication-sweep.md#current-widget-query-reconciliation--2026-10-15) and [diagnostics owner](investigations/test-suite-performance.md#per-addon-budget-diagnostics). Targeted runtime pending; fullsuite39 remains FAIL.

## [2026-10-15] evidence | Bounded saved Wrath018 proof

[Owning receipt](../specs/editbox-text-position-selection.md#saved-wrath-byte-limit-and-bare-font-execution--source0184775) records independent saved build/seal/runtime audits for source0184775 only; button owner, matrix and index link that scope. Historical39d38 RED/setup failures retained; ESC diagnostic, text-error audit limits and UnitRole warning preserved. No native/all-profile/current-HEAD/genuine Wrath consumer proof, guard retirement or broader parent checkoff.

## [2026-10-16] docs | ItemDisplay getter source and pre-getter RED

[Owner inventory](../specs/ui-widget-item-display.md#implementation-inventory) identifies source `64a5576b1` as UNCOMPILED/UNEXECUTED; implementation-only checkbox updated without behavior checkoffs. [Manager checkpoint](systems/ui-widget-manager-state.md#itemdisplay-getter-source-after-populated-red--2026-10-16) and index distinguish the separate populated Retail compile0/eight-unique-FAIL receipt from pending getter execution. No GREEN, native, PTR or lifecycle acceptance; the owner separately links independent pre-getter RED reconciliation.


## [2026-10-16] evidence | ItemDisplay bounded Retail accepted; PTR pending

[Owning receipt](../specs/ui-widget-item-display.md#bounded-retail-acceptance--2026-10-16) supersedes current uncompiled Retail claims with saved normal build/seal and ten-unique-PASS evidence, completed synchronous cached consumer and actual secret wrappers. [Manager checkpoint](systems/ui-widget-manager-state.md#itemdisplay-bounded-retail-acceptance--2026-10-16) and index link that scope. Separate clean startup/CVar and source/schema/readability proof; historical REDs retained, generic dual-profile checkboxes unchanged. PTR queued only; no current-check/whole-formatter or broader acceptance.

## [2026-10-16] documentation | Container, message history and transform label producers

[Producer notes](systems/lua-api.md#container-message-history-and-transform-producers--2026-10-16) and [widget storage](systems/widget-system.md#message-history-and-translation-target-state--2026-10-16) link the owning [split/use](../specs/container-split-use.md), [quest metadata](../specs/container-item-quest-metadata.md), [Wrath history](../specs/message-frame-access-history.md) and [transform](../specs/animation-transforms.md) receipts. Historical accepted RED remains separate from post-GREEN receipts; Retail and Wrath acceptance reports linked from the owning specs bound the GREEN scope. [Residual container workaround](systems/lua-api.md#remaining-container-default-shapes) owns retained defaults and retirement conditions. No native/full-profile/startup/check acceptance.

## [2026-10-16] source | Cached XML intrinsic-tag application

[XML system](systems/xml-template-system.md#registered-intrinsic-tag-declarations) links [owning contract](../specs/xml-intrinsic-tags.md): original-cache RED, generic tag resolution change, pending GREEN/preservation/startup.

## [2026-10-16] evidence | Cached intrinsic-tag Retail proof

[Owning contract](../specs/xml-intrinsic-tags.md) records focused original-cache GREEN, 170 template preservation PASS/one existing ignored TODO, and separate clean Retail startup at f963b6b18. No native/all-profile claim.

## [2026-10-16] source | Supplied quest objectives

[Lua state checkpoint](systems/lua-api.md#supplied-objective-snapshots) links the QL-1 contract and admin boundary; both-profile behavioral RED precedes the producer, GREEN pending.

## [2026-10-16] source | Supplied quest readiness and dialog phase

[Lua state checkpoint](systems/lua-api.md#supplied-readiness-and-reward-dialog-phase) links the Retail/Forever-only QL-2 model, source gate and original consumer requirements. Both-profile RED recorded; GREEN pending.

## [2026-10-16] source | XML StatusBar/Slider values

[Owning contract](../specs/xml-widget-values.md) records original tracker range RED and shared-parser/default initialization RED; generic application source committed before GREEN.

## [2026-10-16] source | Supplied quest material

[Owning contract](../specs/quest-background-material.md) records nilable signature, original Parchment consumer, passive ingress and two actual Retail REDs before the separately committed getter/cleanup.

## [2026-10-16] source | Bounded quest dialog prerequisites and currency rows

[Temporary inputs](../specs/quest-progress-requirements-empty.md) name five missing domains/retirement and three reached original nil-call REDs; money/currency-count boundaries remained behind earlier calls. [Currency projection](../specs/quest-reward-currency-panel.md) shares existing state/serializer after original populated-row RED, with empty control PASS. Earlier material and XML-value root GREEN/preservation/startup receipts now live in their owning specs.

## [2026-10-16] correction | Typed no-portrait sentinel

[Temporary-input contract](../specs/quest-progress-requirements-empty.md) replaces the rejected no-values draft with original-consumer-typed `0, "", ""`, after direct nil-comparison RED and a hidden/detached-frame assertion. [Currency owner](../specs/quest-reward-currency-panel.md) records exact native container-label/supplied-metadata GREEN at saved24a076873.

## [2026-10-16] evidence | QL-1 / QL-2 saved integration checkpoint

[Owning receipt](../baselines/quest-lifecycle.md) records the saved9fc3d15f9 component/startup proof and the later275f9f09b rebase/B5 preservation gate. Earlier REDs and temporary-domain limitations remain distinct.

## 2026-10-17 — Classic startup producer cascades

Linked A integrated receipts and empty-history attribution in [investigation](investigations/classic-startup-producer-cascades.md); kept marker selection and populated replay outside A credit.

## 2026-10-17 — Classic B bounded checkpoint

Linked implemented-root proof and preservation in [B matrix](../specs/classic-startup-b.md#bounded-proof-ledger); retained R10/R14 dependency and R20 visible-policy blockers without clean-startup claims.

## 2026-10-17 — Wrath U/residual source and attribution

Added [[wrath-startup-u-residuals]] and owning contracts: existing-model publishers, shared empty history, original CombatLog2841/745 four-occurrence chain and generated BaseMip/gamma closure identities. Pending runtime/check and approval boundaries explicit.

## 2026-10-17 — Wrath combined loot/party proof and cursor exposure

Updated [[wrath-startup-u-residuals]] with the original unchanged-text error-display path, raw-stack aggregation limits and same-library historical-input replay. [Loot/party contract](../specs/wrath-initial-loot.md#combined-proof--2026-10-17) owns the combined behavior gate; [inventory](../baselines/README.md#wrath-lua-errors) owns exact failing counts and disclosure. Cursor initialization remains unfixed; no vendor, native-parity or full-suite claim.

## 2026-10-18 — Release ICU packaging

Linked Retail native/Docker packaging and non-publishing rehearsal from client profiles; corrected outdated PTR-only dependency claims. Native platform proof remains separate from helper/static checks.

## 2026-10-18 — Release ICU local acceptance

Linked the release acceptance matrix: actual Linux/Docker/native Windows build, loader and zero-error startup proofs; Windows cache refresh and retained backup; macOS CI remains pending.

## [2026-10-19] ingest | Disabled checks and profile-aware suites

Linked the [disabled-check contract](../specs/disabled-check-emission.md) for bounded original Retail/Wrath LFG emitted-path proof and the [runner policy](../remote-builds.md#asynchronous-full-suite) for seven-profile selection, receipt boundaries and explicit-SHA binding. Documentation/source inspection only; no new runtime or installed-controller acceptance.

- 2026-10-19: Added Wrath manual-watch state/binding/refresh ownership to the legacy-surface wiki and owning spec; twelve genuine REDs recorded, GREEN pending.

- 2026-10-19: Closed bounded N3 manual-watch proof: twelve RED→GREEN cases, zero startup errors/warnings,59 passing controls plus one unchanged generic destructive-marking failure reproduced on exact baseb88ef4c9e. Native sort/cache/progress/automatic gaps remain unmodeled; full-profile check/fmt/readability pass.

## 2026-10-18 — Wrath widget state and stored-size correction

Linked optional EditBox history, direct arrows, byte-mask presentation and MessageFrame row timers from [[widget-system]] to their owning contract. Added [[wrath-tooltip-stored-size]]: the queried-size oracle confused parent-fill geometry with retained dimensions; the unsupported loader change was reverted, and cached dependency repair remains distinct. Source/reconstructed authority and old-library fixture controls are not current-head/native/preservation acceptance.

## 2026-10-19 — Inline XML callback late binding

Updated [[xml-template-system]] with call-time function-family lookup and the distinct direct `function=` binding. All six unchanged-producer fixtures fail behaviorally at `6b03106f9`, including original Wrath GameMenu and unfiltered cursor errors. Producer `c1e98b4cc` uses Lua expressions rather than install-time callback/argument captures. Bounded GREEN: Wrath6/6, Retail5/5; both startups byte-identical `[]`. Original Wrath GameMenu warnings/errors, including cursorOffset-nil, disappear without an EditBox change. Preservation and separately committed conditional/LFG callback follow-ups remain pending; no native/full-suite claim.

## 2026-10-19 — Conditional XML predicate capture removal

Four original-body Wrath KeyRing/Retail ChatConfig regressions are RED. Removed conditional global predicate/getter fast-path captures so the unchanged ordinary Lua compiler owns these bodies and surrounding sequences. Removed the obsolete optimization-selection assertion, not a behavior test. Follow-up GREEN/preservation pending; see [[xml-template-system]].

## 2026-10-19 — LFG XML callback capture removal

Four original LFD/RaidFinder OnClick-body cases are RED: join and leave replacements/hooks are bypassed for category-only and category+slot calls. Removed the specialized capture builder/parser and its optimization-selection assertion; ordinary Lua now owns the unchanged bodies. GREEN/preservation pending; see [[xml-template-system]].

## 2026-10-19 — Original tooltip formatter capture removal

CharacterFrameTab1 OnEnter is behavioral RED after formatter replacement/hook; the literal-first changed-environment case is an existing PASS control, not a fast-path claim. The function-result/three-number builder now emits call-time Lua target/formatter/argument reads. Other unproved object/value captures remain audited, untouched gaps. GREEN/preservation pending; see [[xml-template-system]].

## 2026-10-19 — Bounded final XML late-binding proof

At source `fb2e3961d`, lane fixtures pass Retail13/13 and Wrath8/8; both startups remain byte-identical `[]` and original GameMenu warnings/errors, including cursorOffset-nil, are empty. Retail preservation passes; Wrath retains two unchanged Retail-cache bootstrap failures, explicitly deferred by main to profile-gating before I1. [[xml-template-system]] owns exact counts, source-identity proof, the existing ignored TODO and acceptance limits. No fixture gate, ignore or vendor workaround was added here.
## 2026-10-20 — Wrath addon-load takeover

Classified source-bound fixture receipts (8/13 pass), traced AuctionUI nil calls to Mists-only model registration, and recorded retained legacy boundaries in [fixture diagnosis](investigations/wrath-addon-load-fixture.md). Auction publication is now enabled for Wrath without model changes; original-consumer GREEN and preservation remain pending.

## 2026-10-20 — Wrath addon-load bounded acceptance

[Fixture diagnosis](investigations/wrath-addon-load-fixture.md) records all13 nonzero original consumers (8pass/5retained), unchanged-model auction publication (5→1 errors; missing class catalog retained), Retail17/17 before and after, both stock `lua-errors []`, zero-warning builds/check, fmt and unchanged CVars. Module-cfg compile repair and excluded zero-test launcher receipts remain explicit. No native-client/full-suite acceptance, baseline increases, or other legacy implementation is claimed.

## 2026-10-20 — Wrath legacy LoD native-evidence producer slice

Updated [consumer follow-up](investigations/wrath-addon-load-fixture.md#native-evidence-legacy-api-follow-up) with state ownership, isolated unmodeled branches, code-equivalent original-consumer RED and [held/inferred contracts](../specs/wrath-legacy-lod-apis.md). Current-head runtime proof remains pending.

## 2026-10-20 — Wrath legacy LoD bounded producer GREEN

[Contract](../specs/wrath-legacy-lod-apis.md#bounded-wrath-proof--2026-10-20) records six exact producer/native cases passing at `4270e9876`, source-bound warning-free Wrath ELF and all five original consumers re-run without budget changes. BattlefieldMinimap clears errors; Calendar halves counts; held auction and new getter boundaries retain whole-addon RED. Stock/profile gates pending.

## 2026-10-20 — Authenticated Wrath auction data and native follow-ups

Updated [legacy producer ownership](investigations/wrath-addon-load-fixture.md#native-evidence-legacy-api-follow-up): supplied DBC hashes/record-loader mappings resolve the catalog gap without invented names; source order and 28-value inventory fall-through are retained. [Contract](../specs/wrath-legacy-lod-apis.md) also owns cached group counts, localized repeat options, read-only invite state and fresh-empty profession reads. Expanded native/profile proof pending; initial proof remains recorded.


## 2026-10-20 — Secret numeric spell-link selector

Public-API tests reproduce a whole-link secrecy failure on Retail and PTR before the producer change; public link, one ordinary nil miss and glyph rejection controls pass. [[lua-api]] links the owning presentation contract. The producer now opts into the existing bounded host-number inspector and wraps the complete link; GREEN is pending, with downstream sinks excluded.


## 2026-10-20 — Bounded spell-link selector GREEN

[[lua-api]] links Retail/PTR link GREEN, presentation/tooltip/glyph preservation and isolated stock Retail startup proof in the owning contract. Test-only observer corrections do not change the producer; native parity and downstream sinks remain excluded.

## 2026-10-21 — Wrath autocomplete fixture and query boundary

[Native fixture diagnosis](investigations/wrath-autocomplete-fixture.md) records valid original-consumer argument-width RED, direct-result PASS, a Wrath-only modeled global and preserved modern namespace. The initial small-mask probe's missing alias is excluded from producer RED; its corrected template-based consumer has separate RED→GREEN proof. The [contract](../specs/wrath-autocomplete-results.md) records original33/additional6 native passes, paired Retail67 preservation, empty stock arrays and warning-free checks while retaining modern/glue and identity/recency/UTF-8 gaps.


## 2026-10-22 — F12 native AuctionUI consumer boundaries

[[wrath-addon-load-fixture]] links F12's original-consumer price-column and inactive-close REDs, fixture-only sample isolation and retained modern-only oracles. Reconstructed 12340 facts are distinguished from native execution; final profile proof remains pending.


## 2026-10-23 — F12 bounded proof

[F12](../specs/wrath-fixture-f12.md) records source-bound native3 GREEN, original Wrath11/26 and unchanged Retail22/26, empty stock Wrath startup, warning-free dual-profile checks and formatter success. Fifteen Wrath/four Retail failures remain visible; active close and invalid/identity branches are explicitly excluded. No vendor edits or assertion relaxation.
## [2026-10-15] research | wowdecomp audit navigation

Added [[wowdecomp-audit]] ([reference page](reference/wowdecomp-audit.md)) and index navigation to the [owning audit directory](../wowdecomp-audit/README.md); findings, provenance, security assessment and proof limits remain there. Documentation only; no external code execution.

## [2026-10-15] research | Expanded wowdecomp source navigation

Added direct finding-catalogue and coverage-ledger links to the [existing reference page](reference/wowdecomp-audit.md); the [audit directory](../wowdecomp-audit/README.md) remains the owner.

## [2026-10-15] research | Cataclysm 15595 supplement navigation

Linked the [supplement](../wowdecomp-audit/cataclysm-15595.md) from the [reference page](reference/wowdecomp-audit.md) and index. Findings and proof limits remain in the audit. Read-only source research, not native verification; external code execution remains prohibited.

## [2026-10-23] investigation | Wrath retained-failure fixture programme

[Programme register](investigations/wrath-retained-fixtures.md) centralizes F01–F22 status, standing exclusion mechanics, class (a) boundaries, open decisions and F18-P1. Lane specs retain exact receipts; pending/static work is not runtime acceptance. Documentation only; no builds or tests.

## [2026-10-23] investigation | Consumer selection and standalone RED

[Lessons learned](investigations/consumer-selection-and-red-proof.md): TOC-selected implementations, not cached presence, establish profile applicability. Register applicable tests at compile time; each producer RED selector must independently reject constant/no-op behavior. Static evidence only; preservation boundaries remain separate.

## [2026-10-24] source | TTS preference producer staging

Added [model ownership](systems/lua-api.md#tts-preference-model-edit-only-staging)
and linked [contract](../specs/c-factory-cf2-tts.md): legacy-source defaults,
original-callback static RED, bool/void saved API, UNKNOWN names/keys and ASK-USER
persistence/marker assumptions. Edit-only; no runtime or native acceptance.

## [2026-10-24] source | TTS approved persistence decisions

Updated [model mechanics](systems/lua-api.md#tts-preference-model-edit-only-staging)
and [contract](../specs/c-factory-cf2-tts.md#user-decisions--2026-10-24): reuse
SavedVariables serialization for profile-isolated private preferences and marker;
replace the public-CVar oracle with getter-based reopen checks. Fresh=false/Mark=true
is explicitly user-approved, non-native. Relocated the TTS index entry away from
master's concurrent Reload XML insertion; no merge performed. No builds or runtime proof.
## [2026-10-24] investigation | Wrath companion cooldown and creature-ID source
[Source review](investigations/wrath-companion-cooldown.md) records accepted laptop request11 Q2/Q5, existing cooldown-state reuse, absent generated effect-misc data, and retained UnitHasRelicSlot/cursorOffset blockers. Tests and producer staged separately; no build, test, slot use or runtime-success claim.
## 2026-10-24 | CF-2 SuperTrack edit-only staging
Added supplied-state system/contract and selected original-consumer tests. Retired overlapping target defaults; priority remains explicitly unsupported. Runtime RED/GREEN, mutants and profile preservation remain slot obligations.
## 2026-10-24 — CF-2 pet-battle name staging
Added [pet name projection](systems/pet-battle-names.md) and [contract](../specs/pet-battle-names.md), traced four profile TOCs through original XML/event/name consumers. No build/runtime proof claimed; parent owns frozen RED/GREEN and stock accounting.
## 2026-10-24 — PTR 70493 source refresh
Updated client-profiles runtime-cache/source identity and epoch links from the authenticated 70493 source contract and exact failing startup baseline. Original 4cc resume and host RED precede producer changes; decoded range/content proof and partial-provenance completion remain distinct from compatibility. Retail master 36/42 exact preservation accepted; Forever paired master 78/82 exact preservation accepted; source/CVar guards unchanged.
## [2026-10-24] source | Combat-log filter record staging
[Consumer-selection notes](investigations/consumer-selection-and-red-proof.md#combat-log-processor-filter-staging) link the [bounded contract](../specs/combat-log-event-filters.md): original Retail/PTR lifecycle selector, opaque state-backed Add/Clear, static constant/no-op contradiction. Forever is selected but uncovered. Edit-only; no new runtime RED/GREEN, native matching or validation parity claim.

## 2026-10-24 | CF-2 SuperTrack edit-only staging

Added supplied-state system/contract and selected original-consumer tests. Retired overlapping target defaults; priority remains explicitly unsupported. Runtime RED/GREEN, mutants and profile preservation remain slot obligations.
## 2026-10-24 — CF-2 club self invitations (edit-only)

Updated [[club-membership]] and [bounded contract](../specs/club-self-invitations.md) with supplied incoming snapshot projection, Retail TOC/XML/Lua selection and static standalone contradictions. No runtime RED/GREEN, builds, slots or other-profile acceptance claimed.
## 2026-10-24 — Wrath relic capability staging

Ingested accepted laptop Q1 into the [Lua API notes](systems/lua-api.md#wrath-relic-class-capability) and [spec](../specs/wrath-unit-has-relic-slot.md). Class flags remain explicit inputs; unknown class mappings not invented. Edit-only, no runtime acceptance.

## 2026-10-24 — CF-2 party minimum staging

Linked party-minimum contract and selected ScenarioFinder XML/Lua proof recipe in consumer-selection notes/index. Both standalone selectors vary supplied roster and catalog bounds. No builds, observed RED/GREEN, stock capture or producer changes; Mists IsLFREnabled remains a separate possible setup blocker.
## [2026-10-24] source | Patch 12.1.7 I4a inherited accounting

Updated [source audit](investigations/patch-12-1-7-api-audit.md#i4a-immutable-companion-not-applicability-acceptance), [contract](../specs/patch-12-1-7-source-accounting.md#i4a-inherited-applicability-worklist) and index for immutable companion accounting, explicit per-profile UNKNOWN source/selection/proof boundaries and grouped I4b selectors. I0 artifacts unchanged; no builds, cache observations or native/runtime acceptance.

## [2026-10-24] investigation | S49 same-build refresh and CSV truncation

[Refresh boundary](investigations/wrath-companion-cooldown.md#same-build-spelltrait-refresh-and-csv-boundary) records 70391-only trait/spell receipts, 426 CSV-native dangling occurrences and zero generator-introduced references. Provisional descriptions expose physical-line CRLF truncation. Logical-record reader/loader fixes and concrete tests are staged, not executed; corrected regeneration and runtime GREEN await a released slot.

## 2026-10-24 — Patch 12.1.7 I4b static staging

- Updated [source audit](investigations/patch-12-1-7-api-audit.md#i4b-conditional-selected-source-obligations), [contract](../specs/patch-12-1-7-source-accounting.md#i4b-conditional-static-selection) and index for I3-dependent selected-source obligations. Exact pin/cache authentication, mixed-status rejection controls and separate runtime limits; no effective applicability promotion before the source dependency merges.

## 2026-10-24 — Wrath guild-bank proof reconciliation

Updated the [bank investigation](investigations/wrath-guild-info.md#accepted-runtime-proof), contract, baseline classification and index from static/pending to verifier8738-accepted saved RED/GREEN. Current-master08b423c5c integration remains separate; historical Retail counts are not its expectation.

## 2026-10-24 — Wrath guild-bank current-master integration

[Bounded refresh](investigations/wrath-guild-info.md#current-master-integration-proof) at14606d868 merges master08b423c5c: Wrath/Retail all-target checks0warnings, five bank exact PASS, Wrath stock[], fresh Retail30/34 unchanged with no added/removed keys. All13 CVar receipts preserve original stat/hash; slot0 released. Historical RED/GREEN matrix not repeated.

## 2026-10-24 — Mists pet display identity

- Updated [pet identity](systems/pet-battle-names.md#mists-display-identity) and added the [contract](../specs/mists-pet-display-id.md). Static consumer/receiver trace, optional supplied identity and native-return questions; no runtime proof.
## 2026-10-25 — Stable-path slot build adoption (static)

Added the nonblocking [slot launcher](../../scripts/slot-build.py) and
[usage/owner contract](../remote-builds.md#local-slot-builds): fixed source mount
per slot, exact `.owner` match and literal capacity ADD admission. Focused Python
tests only; no compile or service launch. The normalized lock matches the saved
Cargo rewrite byte-for-byte; runtime acceptance remains pending.

## [2026-10-25] integration | CF-2 TTS fixture deferrals

[Restoration inventory](investigations/cf2-tts-integration.md) records thirteen whole-file deferrals, their passing cases and origin owners, plus the failing mixed-file Gamepad exception. Current Forever TTS cases pass; two newly passing Forever files remain unchanged. Final profile gates remain separate.

## [2026-10-25] test | TTS Alternate UI default oracle

[Source-backed correction](investigations/cf2-tts-integration.md#alternate-voice-oracle-correction) changes the legacy voiceType1 test from0 to1. Pinned Blizzard legacy UI defaults and migration support1; APIDocumentation does not establish native default parity. Forever70532 TTS cases and exact26/26 master stock comparison pass.

## [2026-10-25] verification | TTS bounded integration

[Bounded proof matrix](investigations/cf2-tts-integration.md#bounded-verification) records37 passing exact cases, seven all-target checks with the clarified inherited-warning allowance, seven raw stock comparisons and source-backed Mists additions. Fresh library reuse has dep-info content identity; native parity and full-suite acceptance remain excluded.
2026-10-25: Staged the [landable I4 first batch](investigations/patch-12-1-7-api-audit.md#i4-first-bounded-producer-repair), with original-consumer transitions and aggregate staging tests retained only on the lane.

2026-10-25: Completed bounded I4 landing proof after integrating PTR-input: four exact RED/GREEN pairs, original missing calls at Collections line 37 and GhostFrame line 4, stock 298→296 raw keys with zero additions, zero/known-three Retail/PTR warnings, and formatting. Aggregate I4 and native policies remain outside this acceptance.

## [2026-10-25] Mists corpse map position

[Supplied corpse observations](systems/mists-corpse-map-position.md) bind the pinned nilable vector query to the original DeathMapDataProvider and selected Wrath XML pin. Exact original-consumer GREEN and producer-only RED pass their expected boundaries with identical test bytes. Stock remains 12/18: two corpse keys clear and two existing GroupMembers GetMapDisplayInfo keys are individually traced. Mists/Retail all-target checks have zero warnings; fmt passes.

## [2026-10-25] fix | TTS publication gate

[Verifier repair](investigations/cf2-tts-integration.md#publication-gate-repair) gates namespace creation and persistence by the pinned profile declarations. Wrath publication regression is RED before the fix; legacy applicability retains all TTS assertions and adds positive Wrath absence checks. Both merge-parent log histories remain intact. Checkpoint `7bc8208ca` passes55 fresh exact cases, Wrath/Retail all-target checks without warnings, zero-error sparse Wrath stock and formatting. Other historical all-target/persistence evidence is not relabeled as fresh.

## 2026-10-25 — PTR Edit Mode declaration slice

Recorded [declarations and original consumers](investigations/ptr-edit-mode-declarations.md), separate RED/GREEN selectors, supplied-map boundary, stock delta and the report-only SwingTimerSetting successor. Runtime ACTIVE gating preserves the single compiled implementation. PTR/Retail/Era full-feature all-target checks pass with zero JSON/plain warnings and separate accepted source-binding receipts; formatting and readability pass.

## [2026-10-26] proof | Supplied supertracking restoration

[Restored content obligations](systems/super-track-state.md#deferred-content-coverage-restoration) pass two exact original-consumer selectors on Retail/PTR/Forever. Each rejects the producer-subtracted sibling with identical test bytes. Existing supplied pairs, clear/re-entry and listener-time cache state need no producer changes. Fresh base/restoration stock maps are identical at 10/12, 216/282 and 26/26; zero-warning all-target checks, fmt and manual Rust readability pass. Broader quest/highlight and native-policy obligations remain unverified by this lane.

Follow-up (2026-11-03). Absent quest highlight rows now project an empty set,
which lets the original tracking cache publish its refreshed state for
RXPGuides. The spell catalog also supports subtext queries and supplies the
two Forever reputation spells used by Wowhead Looter.
[Super-track state](systems/super-track-state.md#evidence-bounds),
[Lua API](systems/lua-api.md#spell-subtext)

## 2026-10-26 — Restored PTR loss-of-control consumer proof

Updated the [active-effect model](systems/lua-api.md#restored-ptr-original-consumer-proof-2026-10-26) and [contract](../specs/active-loss-of-control.md#consumer-proof): reauthenticated pinned PTR declarations/selection, original OnLoad prerequisite, two exact byte-identical subtraction RED/GREEN cases, empty/supplied/clear display behavior and two-environment isolation. No producer change; bound PTR stock remains134/154 with no raw-key/count deltas. All seven separate full-feature canonical all-target checks have zero JSON/plain compiler warnings; formatting and changed-line readability pass.

## 2026-10-26 — Mists supplied scenario finder eligibility

Added the [supplied bool/string contract](../specs/mists-scenario-finder.md) and [environment-local model](systems/mists-scenario-finder.md). Pinned Mists declaration and selected original PVEFrame270 support a separate optional input, not party-level/catalog inference. Both original entry selectors and the advanced LFR callback regression reject the missing producer at270 and pass byte-identical full-callback GREEN. Supplied tuples, reasons, level independence, two-environment isolation and unset recovery pass. The LFR successor advance retains every visibility/gap assertion. Mists stock stays6/12 without additions, removals or count changes. All seven full-feature all-target checks have zero JSON/plain warnings; formatting and manual Rust readability pass. Native policy, catalog production and broader startup cleanup remain outside scope.

## [2026-10-26] implementation | Mists supplied party minimum

[Supplied minimum](systems/mists-scenario-finder.md#supplied-active-party-minimum) links the [bounded contract](../specs/mists-party-minimum.md). Three exact producer-subtracted REDs and three GREENs prove the original58 boundary, empty-catalog preservation, direct85/90/isolation and explicit errors. Stock stays6/12 with two individually traced diagnostic replacements; catalog discrimination is blocked. All seven full-feature all-target checks pass with zero compiler warnings. Formatting/readability pass; other-profile runtime parity is not claimed.

## 2026-10-26 — Supplied stable pet slots

Added [slot observations and merged proof](systems/stable-pet-info.md) with the [contract](../specs/stable-pet-info.md). Six exact original-consumer REDs fail at the intended missing-query boundaries, and fourteen GREEN cases pass at GREEN6f1f29349 / RED2c66b42ec. Stock stays Retail0/0 and PTR122/138 without per-key changes; seven all-target checks have zero JSON/plain warnings, including the approved Mists-only field repair. All100 CVar guards pass. Excluded-profile publication remains compiled-not-executed in this lane; full-window and native ownership/default policy remain separate.

## 2026-10-26 — Pinned Mists global strings and reputation exposure

Added the [70268 contract](../specs/mists-global-strings.md) and [source/consumer investigation](investigations/mists-global-strings.md). Full decrypted DB2/CSV agreement covers19,914 rows, including the second section; one byte-identical original-consumer selector rejects the foreign table at Setting34 and passes through131/138 with the real pinned setting name. Stock6/12→8/14 exposes an unchanged Retail temporary reputation seed, not a fabricated-label requirement. Pinned API declarations prevent an unsupported account-wide-concept absence claim; a whole-cache Lua/XML scan finds only the missing label's use and no definition. All seven full-feature all-target checks pass with zero JSON/plain compiler warnings. These checks do not establish other profiles' full runtime localization parity.

## [2026-10-26] reconciliation | Merged engraving availability and settings

Reconciled tracked specs and wiki against merged master `35dedb8b6` and the two lane reports. [Shared engraving availability](investigations/mists-engraving-inputs.md#shared-availability-and-input-supply) is the source of truth for profile publication, literal Rust input supply, the absent Lua admin setter and native-unknown values. [Merged settings proof and stock effects](investigations/mists-engraving-inputs.md#merged-settings-proof-and-stock-effects) replaces the obsolete Mists display-settings blocker and links Era/Anniversary error attribution. Historical receipts remain labeled historical. Documentation only; no new build or runtime proof is claimed.

## 2026-10-26 — Forever Camelot spellbook

Recorded [supplied observations](systems/forever-camelot-spellbook.md), selected-constructor ordering, three exact RED/GREEN pairs, unchanged 26/26 stock and seven zero-warning all-target checks. Linked the shared availability model and retained the item-browsing/device-startup limits.

## 2026-10-25 | ingest | Phase-3 core crate boundaries

Recorded static widget/layout, texture decoding and GPU cuts in [core boundaries](design/core-crate-boundaries.md); retained asset/font cycles and unproven build/CPU status are explicit.

## [2026-10-25] correction | Phase 3 move-only rejection repair

[Crate boundaries](design/core-crate-boundaries.md) now retain Frame/EditBox/layout
and coupled GPU ownership in root to preserve the original profile predicate,
signatures and three exact cfg guards. Neutral types and quads remain extracted.
The handoff recipe warms each revision once, separately recorded, then measures
mtime-only lib.rs and c_club.rs rebuilds. Static-only handoff; no CPU/build proof.

## 2026-10-27 — Mists scenario defaults

- Updated [scenario finder](systems/mists-scenario-finder.md) with user-decided defaults and bounded consumer proof.

## 2026-10-31 — SavedVariables data preservation and input failures

[SavedVariables persistence](../specs/saved-variables.md) documents byte-preserving
serialization, account/character loading and retained input failures. The
[native evidence](../specs/saved-variables-native-evidence.md) distinguishes
simulator preservation from native parity. Shutdown finalization remains unfinished.

- 2026-10-31: Documented casting-bar predicate selection and native secrecy gaps.

## 2026-10-31 — Startup class, race, and specialization

[Startup player settings](../specs/cli-class-spec.md#initial-class-race-and-specialization)
document CLI class/race/spec seeding before addon loading. GUI controls use the
resolved model; reload retains later selections. The late hook reaffirms CLI
selections and emits notifications without duplicate specialization events.
Spec-only input is validated against the initial class and re-resolved against
the current class after startup.

## 2026-11-02 — Writable session storage

[Runtime inputs](../runtime-inputs.md#persistence-destinations) select writable
storage with `--session-wtf-path DIR`. The supplied or default directory is
resolved once before storage initialization and retained through reload.
`WOW_SIM_ADDONS_TXT` supports separate addon-enable reads and saves; real WoW WTF
imports remain read-only. Existing defaults, formats and shutdown behavior are
unchanged.

## 2026-11-02 — Explicit imported character identity

[Character identity](../specs/character-identity.md) supplies the selected name and
realm before addon loading and through ReloadUI. Missing explicit WTF selections
fail startup. Forever name queries follow the build 70450 native first-name/surname
tuple and nil arity; the contract records the native evidence and remaining
unsurnamed-player and regional-consumer limits.

## 2026-11-02 — Forever login startup

[Login investigation](investigations/forever-login-startup.md) records the observed
38/58 login error map, CVar/API and loader causes, and approved offline catalog and
capability defaults. The original Windows capture returned exact `[]` login error
JSON. Review found and fixed the enabled high-resolution texture consumer's missing
BattleNet API, replacing sentinel coverage with complete setting construction.
On the master-based branch, 55 focused integration tests and 14 loader unit tests
pass with persisted CVars unchanged. Native behavior, full interactive GUI
verification, other profiles and the game-screen baseline remain separate.

## 2026-11-02 — Forever 70707 UI cache

[Client profiles](systems/client-profiles.md#runtime-cache) record the 70707 pin,
4,493-path manifest and raw-first Gethe recovery. A CRLF candidate is accepted only
when its bytes match the selected CASC content key exactly.

## [2026-11-03] system | Binary addon encoding

[Binary encoding](systems/binary-encoding.md) documents Base64, compression
and CBOR for the QuestieDB reader. The CVar loader converts recognized legacy
Delves companion data to Base64 CBOR when reading persisted simulator settings.

## 2026-11-02 — Session finalization and reload recovery

[Session finalization](../specs/session-finalization.md) adds explicit GUI
close/Quit completion, shutdown-before-save ordering, protected failed-owner
output and repairable reload reconstruction. Focused native Windows verification
passes 73 Forever and 77 Wrath cases, including all six startup identity cases
under each profile. Four real GUI processes verify saving, process-relaunch
read-back, nonzero serialization failure with prior bytes preserved, and recovery.
Wrath's fixture now respects its existing SavedVariables load order. Original
persisted CVars remain unchanged. Forever's retained 70532 PR binaries consumed
the independently acquired strict 70707 UI cache; the source retarget and local
parser workaround remain excluded. Run receipts are retained locally under
`docs/local/session-finalization-v2/` in `native-gui-completed`,
`forever-identity-completed` and `wrath-identity-corrected`.

## 2026-11-02 — CVar metadata query and native profile maps

[CVar metadata](investigations/cvar-metadata.md) describes the shared query's live
values, seven-return contract and captured native storage/security flags. Static
Retail/PTR/Forever maps retain immutable source pins, hashes and the upstream
license. The standard-library generator supports reproducible check mode;
portable generator, catalog and API regressions cover the bounded contract.

## 2026-11-02 — Addon-message prefix registration

[The prefix contract](../specs/addon-message-prefixes.md) documents the
environment-local `C_ChatInfo` subscription registry, byte-preserving snapshots,
result precedence and publication on all profiles except Wrath. Historical bounds
and inferred embedded-NUL normalization remain distinct from measured native
behavior. Focused regression tests cover registry state, capacity and isolation;
outbound messaging and installed-addon startup proof remain separate.

## 2026-11-02 — Profile-pinned item effects and sparse metadata

The [query contract](../specs/item-spell-query.md),
[item investigation](investigations/shared-addon-api-gaps.md#item-associated-spells)
and [data crate boundary](design/generated-data-crates.md) describe one full
effect mapping per profile, sparse effect metadata and profile-aware selection.
The old shared mapping is replaced while preserving passive, signed, unnamed
and historical Retail data. Provenance records source-column availability,
unresolved associations and the immutable Retail input; missing columns remain
distinct from captured zero values. Classic legacy wrappers,
Retail slot validation and enchantment precedence remain explicit. Non-Retail
candidate ordering preserves the prior catalog policy, including Forever item
`239695` when a non-use effect shares its slot; native parity remains unverified.

## 2026-11-03 — Forever 70707 startup compatibility

Documented the game startup fixes and their selected consumers, plus the MSAA
capability required during login settings registration.
[Game startup](investigations/forever-addon-startup-compatibility.md),
[login graphics](investigations/forever-login-startup.md#msaa-capability)

## 2026-11-03 — Flipped mask coordinates

Documented the clamp panic reproduced with a flipped mask and the
renderer change that preserves the flipped orientation.
[Mask Texture](investigations/mask-texture.md#flipped-mask-coordinates)
## 2026-11-03 — Forever 70707 World Map

Documented the profile registrations and Trivial Quests setting used when the
World Map opens. The quest panel refresh must complete before the map can
initialize zoom.
[World map](investigations/forever-addon-startup-compatibility.md#world-map-after-startup)
## 2026-11-03 — Forever Cooldown Viewer in Edit Mode

Documented the totem count, active slot metadata, and legacy talent lookup
used when Edit Mode refreshes the Cooldown Viewer.
[Cooldown Viewer in Edit Mode](investigations/forever-addon-startup-compatibility.md#cooldown-viewer-in-edit-mode)
## 2026-11-03 — Mouse release outside the game canvas

Documented how ordinary and fixed-resolution displays deliver an outside
release to the frame that received the press and clear the held button state.
[Mouse sizing capture](investigations/mouse-sizing-capture.md#release-outside-the-game-canvas)
## 2026-11-03 — Forever scroll input

Documented wheel targeting and native Slider drag behavior for RestedXP and
EllesmereUI.
[Hit testing](investigations/hit-testing.md#forever-scroll-controls)

## 2026-11-03 — Timed area POI classification

Added [static classification and provenance](systems/area-poi-timed.md).

## 2026-11-04 — NECESSARY Retail scheduling profile

Recorded [integration timing and timeout-capacity contention](investigations/test-runtime-optimization.md#necessary-retail-scheduling-profile--2026-11-04). Stable exact-name sharding preserves test identities. Subsequent measurements led to an approved configurable harness permit policy and explicit private CPU/RAM budgets; measured OOM lower bounds now inform shard headroom. The two sub-600-second proofs remain open.
## 2026-11-04 — Bag-child tooltip selection

Linked [bag-child selection](../specs/tooltip-bag-child.md), generated catalog
inclusion and pinned-data miss limits from the Lua API system page and index.

## 2026-11-04 — Modified-appearance item tooltip

Linked [appearance selection](../specs/tooltip-appearance-item.md), the original
dress-up hover and the shared UNKNOWN failure seam from the system page and index.

## 2026-11-04 — Totem tooltip duration

Linked [Totem tooltip selection and time](../specs/tooltip-totem.md), WM94 numeric
evidence and the explicit nearest-even emulation seam.

## 2026-11-04 — Persistent install path settings

Linked the [install path settings contract](../specs/wow-install-path-settings.md)
and per-product resolution order from the CASC asset cache page.

## 2026-11-07 — Forever 1.60.1.70707 residuals

Recorded three Forever-only publication gaps in the
[Forever startup gaps](investigations/forever-startup-gaps.md#forever-160170707-residuals)
investigation: item container/quiver subclasses consumed by the Camelot auction
data at load, `C_QuestLog.CanAbandonQuest` consumed by the quest-map detail
buttons, and the stock idle target spell. Contracts updated:
[forever finite constants](../specs/forever-finite-constants.md),
[quest abandonability](../specs/quest-abandonability.md) and
[target spell and flyout membership](../specs/spell-target-flyout.md).

## 2026-11-07 — 70493 PTR reclassifies HideItemUpgradeFrame

The [12.1 FrameXML inventory](investigations/patch-12-1-framexml-symbol-inventory.md) now
classifies `HideItemUpgradeFrame` as vendor-present. The pinned 70493 PTR cache ships
`Blizzard_ItemUpgradeUI_Bootstrap.lua` ([path pin](../../data/blizzard/blizzard-ui-files/ptr.txt)), whose
line 13 defines the wrapper; the old reversed-name row described a stale local search list. The
ItemUpgradeUI directory expectation follows the same pin: PTR ships four files and one unified
`[Family]` TOC instead of Retail's five-entry flavor split.

## 2026-11-07 — PTR shares the restricted SetForbidden declaration

[Retail core behavior probes](investigations/retail-core-behavior-probes.md) now records that the
insecure `SetForbidden` no-op is compiled for `profile-retail` and `client-ptr`. The PTR
`12.1.7.70493` `SimpleFrameScriptObjectAPIDocumentation.lua` is byte-identical to the Retail copy
(`HasRestrictions = true` at `:288-292`), and the pinned PTR
`Blizzard_RestrictedAddOnEnvironment/RestrictedExecution.lua:397-400` guards its own
`MakeForbidden` call with `issecure()`. New contract:
[set-forbidden-restriction](../specs/set-forbidden-restriction.md). WowForever publishes the same
declaration but is still gated out.

## 2026-11-08 — Mists voice settings flake came from an unset observation

The pinned `Blizzard_SettingsDefinitions_Shared/Audio.lua` registrant starts a five-second
`C_Timer` ticker that calls `C_VoiceChat.CanAccessSettings()` until the voice proxy settings are
ready. PTR, Mists, Era and Anniversary left the observation unset, so crossing that deadline made
the original ticker raise `settings access has not been supplied`. Whether the deadline was crossed
depended on real elapsed startup time, which is why slow parallel runs failed and isolated runs
passed. Those profiles now supply false (the polling loop's not-ready branch); Retail and Forever
keep their user-approved true default. See
[voice settings access](systems/voice-settings-access.md) and
[the contract](../specs/voice-settings-access.md).

## 2026-11-08 — Mists encounter-journal summary parser was a test-helper false positive

The mists-panels triage cluster A failure was `assert_no_lua_errors` matching the
simulator's clean `Lua errors: 0 unique` summary line. Master already fixes it
(`fe05a05f4`, `224474adf`); the seven affected tests, including
`mists_encounter_journal_panel`, pass. The native
`EncounterJournal_SetBullets` `$bullet;` parser
(`Blizzard_EncounterJournal/Cata/Blizzard_EncounterJournal.lua:1277-1360`) is
correct in the simulator. See
[the investigation](investigations/mists-ej-summary-parser.md).
## 2026-11-08 — PTR gamepad Edit Mode isolation expectation corrected

The Forever isolation test `forever_gamepad_publication_is_absent_from_earlier_profiles`
kept failing on PTR after the PTR Edit Mode declaration module published
`EditModeSystem.GamepadMainActionBar=30`. PTR 12.1.7.70493 declares that value and the
related gamepad settings, preset and RecentAllies filters natively, so PTR now runs a
positive pinned-declaration case and the absence case covers Retail, Wrath, Mists, Era
and Anniversary. See
[PTR Edit Mode declarations](investigations/ptr-edit-mode-declarations.md) and
[the contract](../specs/forever-edit-mode-enums.md).

## 2026-11-08 — Deferred text at frame-level boundaries

Updated [rendering pipeline](systems/rendering-pipeline.md#deferred-text-and-nested-wrappers)
with the lower-text/opaque-modal regression, same-level hoisting boundary,
single emission of nested wrapper regions, and Lua-to-GPU image coverage.
Render bucket tests also cover modal hide/show and cache repair.

## 2026-11-09 — PTR 12.1 evidence reconciliation

VERIFIED (full explicit PTR runtime plus source-token scan): 171 of 175 historical added candidates are callable and source-spelled; exact addon owners are UNVERIFIED. Four candidates remain unpublished, which does not establish native source absence.

VERIFIED (full-LoD runtime): 93 of 99 removed names previously marked vendor-present are non-callable, four RaidNotice aliases are callable, and `getglobal`/`setglobal` are Lua compatibility functions. The 93 runtime misses do not establish native absence.

VERIFIED (strict lifecycle probe): global CVar wrapper identities were unchanged at `BAG_UPDATE_DELAYED`. UNVERIFIED: the strict-removal timing requirement remains open; the separate native-absence test does not prove lifecycle timing.

## 2026-11-11 — Glue login submission

Updated [Forever Login Startup](investigations/forever-login-startup.md#login-submission-model-lt-a667-2026-11-11) with the lt-a667 flow and contract. Distinguished historical startup verification from pending submission acceptance; documented EditBox input, offline connection policy, host-empty roster/capacity, startup eligibility and the erroneous forced pre-login character-select refresh.


## 2026-11-12 — Enter World host handover

Added the [R74 handover contract](../specs/glue-login-flow.md#enter-world-host-handover-lt-81c7-r74) and linked the existing startup investigation. Documents verified selection/dispatch separately from host queueing, VM reconstruction, identity precedence and failure handling. R76 and runtime proof remain pending; no native lifecycle or consumer GREEN claim.

## [2026-11-12] implementation | R73 PvP talent annotations

VERIFIED: [tooltip data](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) now uses shared supplied slot selections and R73 alternative annotation dispatch. Eight exact tests pass on Retail, including original slot hover and original list-template hover; the native virtualized-row realization is not claimed. The [contract](../specs/tooltip-pvp-talent.md) separates host seams, installed 70783 catalog provenance, inferred field names and UNKNOWN native predicates.

## 2026-11-12 — PTR spellbook anchors

Updated [XML templates](systems/xml-template-system.md#texture-template-anchor-inheritance) and linked the [contract](../specs/texture-template-anchors.md). VERIFIED: PTR original locked spellbook and synthetic XML/runtime half-page tests change RED to GREEN after retaining inherited texture anchors. Profile preservation is pending.

## 2026-11-12 — Unit-test cache isolation

Updated addon-loading and the CASC contract: unit-test startup must reject stale/missing UI caches without auto-sync; normal startup remains unchanged. Recorded the concurrent Retail-pin overwrite incident and isolated reload-child regression.

- 2026-11-13: Recorded lt-6cee/R87 Forever StorePublic registration/default boundary; no Shop 2/event parity inferred.

## 2026-11-12 — R82 hyperlink dispatch

Updated the [unit-link investigation](investigations/att-unit-hyperlink-tooltip.md) and identity spec: removed guessed GUID lookup, documented typed substring dispatch and linked the [R82 contract](../specs/tooltip-hyperlink.md). Native UNKNOWN miss shape remains separate from simulator preservation tests.

## 2026-11-12 — FontString anchor-derived width

Added [FontString anchor sizing](investigations/fontstring-anchor-sizing.md). The simulator tests cover resolved width for two opposite horizontal anchors; native sizing remains INFERRED, and the six-symptom EllesmereUI reproduction remains incomplete.

- 2026-11-12: Folded secret-aura native reports and corrected prevention/aspect/anchoring conflation; see [Lua API](systems/lua-api.md#recorded-widget-secrecy) and the [contract](../specs/secret-auras.md).

- 2026-11-13: Recorded lt-a912 R79b/R79c verified host finalization in [[lua-api]]
  and the character-creation spec: sorted neutral keys, rewritten 1-based indices,
  <=32 stable ties, no claim about larger tie order or the missing collector.

- 2026-11-13: Retail TokenTracker startup ownership: corrected low-level-loader fixture, baseline preservation and Retail-only stale repair removal; see [consumer selection](investigations/consumer-selection-and-red-proof.md#retail-token-tracker-startup-ownership).

- 2026-11-13: C Transmog location slice: baseline original startup/cache consumer passed; remove only Retail synthetic location helpers, keep other profiles and unresolved best-item helper unchanged. See consumer-selection investigation.

- 2026-11-13: [Retail container parentArray ownership](investigations/consumer-selection-and-red-proof.md#retail-container-parentarray-ownership): original six XML bags and repeated real enumerator membership preserve Retail-only scaffold removal.

- 2026-11-13: Documented Retail UiMapPoint original constructor ownership, preservation selector, and separate waypoint API prerequisites (lt-6c8e).

- 2026-11-13: Recorded inventory O original Lua/XML ownership retirement, chat history preservation, journal/panel/navigation consumer proof and deferred native/conditional boundaries in [[lua-owned-fallback-retirement]].

## 2026-11-14 | Merchant/LFG R88i boundaries

Recorded verified requirement/request branches and separately inferred data mappings in [merchant-lfg-r88i](investigations/merchant-lfg-r88i.md), with original-consumer and neutral-seam limits.

## 2026-11-14 | J character-label retirement

Added original CharacterSelect label and CharacterFrame active-subframe title evidence to [Lua-owned fallback retirement](investigations/lua-owned-fallback-retirement.md#j-original-character-labels-and-titles), with bounded Retail-only scope and remaining native/owner limitations.

## 2026-11-14 | Retail recipe-rank tooltip

Updated the [Lua API](systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) and [Round 7 contract](../specs/tooltip-r7-getters.md) with the selected `TooltipDataHandler` accessor and evidence limits. **VERIFIED (R88n.4):** the getter uses top-level TooltipData type 17 and the requested recipe ID; text-line type 0 is INFERRED simulator serialization. **VERIFIED (R88n.4a):** native rebuild retains duplicate keys, inserts new keys, appends/counts/grows the display vector, and projects favorite/crafting-order flags before row copy; the simulator cache models key retention and lookup only. **VERIFIED (R88n.4b):** native clear has direct initialization and rebuild callers, and dirty state can reach rebuild. **INFERRED (simulator routes):** `OpenTradeSkill` and profession-spell redirection share a clearing helper; a changed filter clears at `begin_tick` before event dispatch, without rebuilding rows. **INFERRED (presentation):** exact color globals/RGB, rank numbering/boundary, label delimiter, localization keys, blank separators, source placement, wrapping, cycle handling and missing-input failure predicates. **PRESERVATION:** zero-value miss coverage does not prove producer selection. **UNKNOWN:** complete row semantics, upstream acquisition, external clear triggers, learned-status meaning and player/faction source lookup.

## 2026-11-14 | Retail Azerite tooltip rows

Updated the [Round 7 contract](../specs/tooltip-r7-getters.md), [Lua API](systems/lua-api.md#azerite-essence-tooltip-selection-r88n2), and [consumer investigation](investigations/consumer-selection-and-red-proof.md#retail-azerite-essence-tooltip-consumers) from R88p.p4. **VERIFIED (Retail 12.1.5.70688, R88p.p4):** next-rank source behavior and major/minor row order, type, wrapping, and `powerState`. **VERIFIED (generated catalog):** 28 essences and 112 power rows; no rank above four, so gray is unreachable. **INFERRED (70391 export):** source fields map to Alliance/Horde columns. **VERIFIED (repository data):** the available Retail 12.1.5.70783 `ChrRaces.csv` has no `FactionID` column and is not the 12.1.5.70575 runtime pin; it does not support a race-to-selector mapping. The simulator keeps an explicit selector-result seam and a first-field default. **VERIFIED (optional Retail integration tests at `2fbc7adca`):** all 12 exact-listed Azerite tests pass, including the three new original-hover row selectors.

## 2026-11-15 | CatalogShop partial-panel fixture ownership

Recorded lt-05d0's exact parent/child bisection and original eager CatalogShop
publisher omission in [Lua-owned fallback retirement](investigations/lua-owned-fallback-retirement.md#catalogshop-eager-ownership-in-partial-panel-fixtures-lt-05d0).
The correction supplies original Game TOC dependencies only on ACTIVE Retail;
assertions and retired simulator fallbacks are unchanged.

## 2026-11-15 | lt-67d2 spell-count R88p correction

Recorded exact historical first-failing boundaries and cache-freshness qualification; linked native R88k/R88p width, reagent/storage and error evidence to the corrected API tests and explicit UNKNOWN seams.

## [2026-11-15] investigation | R88aa Retail Glue consumers

[Consumer selection and RED proof](investigations/consumer-selection-and-red-proof.md#retail-glue-login-consumers-and-pending-list-cache-call-site-r88aa) records the selected 70783 Mainline Glue source and exact original-call REDs at CharacterSelect.lua:211 and :697. **INFERRED (R88aa):** the cached pending getter call sites correspond to Retail 70688; exact cached-source equivalence remains UNKNOWN. The [Glue login contract](../specs/glue-login-flow.md#r88aa-cached-retail-characterselect-call-site-inferred) keeps that boundary separate from the verified native API behavior.

## [2026-11-17] system | Retail Glue host state (R88ad.7-10)

Added [Retail Glue host state](systems/glue-host-state.md) for lt-fb68. Retail registers the R88ad.7-10 producers and retires their `shared_bootstrap.lua` defaults; other profiles keep them. The [contract](../specs/glue-state-r88ad.md) separates VERIFIED assertions from the INFERRED `IsTestBuild` change and the UNKNOWN host inputs.

## [2026-11-17] system | Retail StoreSecure VAS

Updated the [VAS system page](systems/store-secure-vas.md) with R88al. **VERIFIED (R88al and current-source tests):** Retail `GetBnetTransferInfo` returns the saved GUID and ordered account-name list through the original StoreUI transfer path; two success responses, an error, and a stale response are covered. **UNKNOWN:** the native pre-validation snapshot and context-dependent return-secret marking.

## [2026-11-15] clarification | Retail screen clamp q4

[Screen clamp suppression](investigations/screen-clamp-suppression.md#q4-clarification-1192) replaces interim inputs with the verified threshold, call-local read sample, separate ancestor flags, and existing Window and propagation paths.

## [2026-11-14] implementation | Retail q3 screen clamp producers

[Screen clamp suppression](investigations/screen-clamp-suppression.md) records q3 anchor dependency propagation, the guarded coordinate root, native-unit conversion and rounding, and separate inset notifications and restriction policy. The remaining q4 inputs are host seams, not native defaults.

## [2026-11-29] investigation | Camelot interaction geometry

Updated the [layout system](systems/layout-system.md#intrinsic-region-sizes-and-wrapped-text) for authored ButtonText and atlas-sized textures, based on Forever's original Vanilla-style LFG listing consumer (R88h93; native implicit anchors UNKNOWN). Added the [trade-skill session contract](../specs/trade-skill-session-lifecycle.md) for data-ready and visibility event routing.

## [2026-11-26] implementation | Round 7 keystone consumer

Updated the [Lua API system page](systems/lua-api.md#selected-keystone-info), [Round 7 contract](../specs/tooltip-r7-getters.md), and [ChallengeMode admin API](../admin-api/challenge-mode.md). The Retail original-event test now covers two selected keystones, their visible map/level/affix rows, supplied scaling percentages, and removal. **INFERRED (R88g9 (native evidence pending)):** selected modifier mapping and native power-level scaling remain separate from the simulator's explicit host inputs.

## [2026-11-29] investigation | Forever Camelot catalogs

Added [catalog evidence and model policy](investigations/forever-camelot-catalogs.md) and the [contract](../specs/forever-camelot-catalogs.md).

- 2026-11-29: Record Forever quest list and detail region slot occlusion across nested scroll-child scopes in [[rendering-pipeline]].

## [2026-11-29] investigation | Camelot visible scenario catalog gaps

Updated [Camelot catalog evidence](investigations/forever-camelot-catalogs.md) and its [contract](../specs/forever-camelot-catalogs.md) with exact-build currency, activity and recipe spell rows and their original consumer boundaries.

## [2026-11-29] implementation | Retail and Forever collection and Covenant Renown

Added the [Covenant Renown model](systems/covenant-renown-rewards.md) and updated the [wardrobe investigation](investigations/appearances-wardrobe-api.md#retail-and-forever-source-queries) with INFERRED host-backed query and mutation behavior.

## [2026-12-01] implementation | Social silence observation

Updated the [M3 social contract](../specs/c-factory-m3-social-inputs.md) and [Lua API system](systems/lua-api.md#social-restriction-observations) with R88h148 and a separate social-silence observation.

## [2026-12-01] implementation | Legacy friend mode

Updated the [M3 social contract](../specs/c-factory-m3-social-inputs.md) and [Lua API system](systems/lua-api.md#legacy-friend-mode) with the R88h148 CVar and manager-presence behavior.

## [2026-12-01] implementation | Player mentorship status

Updated the [mentorship requirements](../specs/mentorship-requirements.md) and [Lua API system](systems/lua-api.md#player-mentorship-status) using the resolved-player status evidence in R88h148.

- 2026-12-03: Record [Forever macro audit 14](investigations/forever-visible-ui-audit14.md) and [console presentation](systems/console-presentation.md) producer boundaries.

## [2026-12-09] implementation | Retail audit 52

[Owned item and action tooltip routes](investigations/retail-visible-ui-audit52.md) record the four original consumer failures and inference limits.

## [2026-12-09] investigation | Pet Journal, LFG reward hover and Adventure Map insets

Recorded the selected consumers and handoff evidence for separate species/instance flags, Retail LFG encounter masks, Forever rank progression and Adventure Map inset projection.

## [2026-12-09] implementation | Retail audit 56 pet ability links

Updated [the collection investigation](investigations/retail-visible-ui-audit8.md#collections) with proc-turn ordering and hint-flag boundaries from R88h258.

## [2026-12-17] investigation | Rilua globals enumeration performance

Recorded [generic next/string cache measurements](investigations/rilua-globals-enumeration-performance.md) and the W20 global-count change.

## [2026-12-17] implementation | Rilua leaf-path coherence rework

Updated [generic next/string cache measurements](investigations/rilua-globals-enumeration-performance.md) with the four coherence fixes, differential proptests, and 10-run globals timing medians.

## [2026-12-18] implementation | Rilua taint-path globals completion

Updated [generic next/string cache measurements](investigations/rilua-globals-enumeration-performance.md) with the generic VM changes and intact-suite result: the tainted globals builder now returns a table in 175.40 ms with zero watchdog lines.

## 2026-12-21 — VertexColor item 48

Updated [widget target state](systems/widget-system.md#vertexcolor-animation-target-state) and the [animation section](systems/lua-api.md#vertexcolor-animation--bounded-runtime-proof) for item 48.

## 2026-12-21 — VertexColor item 49

Updated [widget target state](systems/widget-system.md#vertexcolor-animation-target-state) to link the [verified completion contract](../specs/vertex-color-animation.md#native-completion-addresses-item-49).

## [2026-12-23] fix | Chat button anchors come from the client XML

Updated [ChatFrame Scrollbar Anchor Reapply](investigations/chatframe-scrollbar-anchor-reapply.md#chat-buttons-anchor--2026-12-23): the simulator no longer anchors `ResizeButton` and `ScrollToBottomButton`.

## [2026-12-23] fix | Frame fields, Mixin and forbidden views tag like plain tables

Added [table field tags](systems/taint-system.md#table-field-tags) and the [contract](../specs/table-field-taint.md).

## [2026-12-24] fix | Layer textures without a point fill their parent

Clean-room 227 shows that the `CENTER` rule of R88h93 was wrong. Updated [layout system](systems/layout-system.md#intrinsic-region-sizes-and-wrapped-text) and [texture template anchors](../specs/texture-template-anchors.md): one default for layer textures and masks, atlas size for button slot textures, and the highlight keeps its shown state.

## [2026-12-24] fix | Button highlight flags and template default points

Clean-room 229: `LockHighlight` changes a button flag only, drawing depends on lock or hover, and a runtime font string template gives one point by `justifyH`. Updated [layout system](systems/layout-system.md#intrinsic-region-sizes-and-wrapped-text), [button highlight](../specs/button-locked-highlight-rendering.md) and [texture template anchors](../specs/texture-template-anchors.md).

## [2026-12-31] fix | The pointer of the system shows the picture of the game

The scene no longer draws the pointer, thus a move waits for no frame. New page [pointer follows the scene](investigations/pointer-follows-the-scene.md), rules in [the pointer](../specs/cursor-overlay.md). Not compiled yet.
