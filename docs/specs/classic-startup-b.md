# Era/Anniversary startup producers — B

Audited startup roots beyond [A](classic-startup-a.md). [Shared shipped strings](classic-global-strings.md) and [marker active-state](classic-marker-state.md) have separate contracts. Simulator empty-state/selection policies were explicitly approved; they are not native defaults.

## What it must do

- [x] R5: preserve actual required-LoD dependency loading and ordering, but do not force the Vanilla Transmog LoD addon into startup. Manual Transmog correctness is not claimed.
- [x] R7/R8/R9: temporary empty product choices return a fresh collection; empty loot history returns numeric zero and original consumers recycle frames; unmodeled tracking returns nil and original consumer hides the icon. No populated behavior is implied.
- [x] R11: project one-based roster selection over the existing guild member vector; zero means none, invalid/stale selection projects zero. This reset policy is approved simulator policy, not native evidence.
- [x] R15: Classic CombatLogBase consumes public FrameXML masks without being replayed into the isolated secure environment; original color/filter values exist, public/secure writes remain isolated.

- [x] R17: Publish only the existing real quest-background getter on Era/Anniversary. Original QuestFrame chooses Parchment for absent material and receives an explicit supplied map value unchanged; do not enable the rest of LIVE_QUEST_GLOBALS.

- [x] R18: Era/Anniversary have no Retail watched-faction fixture and no Lua reputation state. A new character has no rows in `SimState.factions` and watches nothing. The original ReputationBar receives nil watched data, without inventing REPUTATION_STATUS_BAR_LABEL_ACCOUNT_WIDE. See [reputation rows](wrath-reputation-rows.md#era-and-anniversary).

- [x] R19: Scope Classic expansion level to the selected per-profile cache/runtime, so original Vanilla quest rewards do not enter the TBC-only named-child path. Preserve every other profile's current expansion defaults; no missing XML child is fabricated.

## How it works

- [Addon pipeline](../addon-loading-pipeline.md)
- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- R5: `src/loader/mod.rs` — selected-profile implicit startup roots.
- R15: `src/loader/addon.rs` — Mists/Era/Anniversary CombatLogBase remains public-only.
- R7/R8/R9: `src/lua_api/workarounds/temporary/classic_startup_defaults.rs` — R7 fresh empty choices, R8 numeric zero loot, R9 nil tracking texture.
- R11: `src/lua_api/globals/real/legacy_guild_selection.rs` — existing guild-vector selection, zero/invalid/stale→none policy.

- R18: `src/c_api/vanilla_reputation.rs` — `C_Reputation` over `SimState.factions`. INFERRED: `GetGuildFactionData` is nil outside a guild; [Mists differs](mists-reputation-fixture.md).
- R17: `src/lua_api/globals/quest_surface/register.rs` — narrow publication of existing selected-quest map getter.

- R19: `src/lua_api/workarounds/temporary/client_info_defaults.rs` — selected Vanilla expansion0, other profiles unchanged.

## Tests asserting this spec

`tests/classic_startup_b.rs` contains separate original consumer cases with `classic_startup_b_pins.tsv`. Both-profile RED observed: R5 startup discovers forced Transmog; R7 nil collection length; R8 nil numeric bound; R9 missing global; R11 missing selection API; R15 CombatLogBase replay error. Independent required-LoD preservation passes before producer. Tests/commits remain root-specific; groups share one sealed normal library without repeating logical tests.

## R20 held health-knowledge policy

Historical approval gate below is superseded by the October 17 user decision in the [R20 contract](should-know-unit-health.md). Per-unit supplied state and an unsupplied false result are approved; runtime implementation/proof are tracked there, not inferred from this historical checkpoint.

Original `UnitFrame.lua:737-739` consumes `not ShouldKnowUnitHealth(unit)` by setting `statusbar.showPercentage=true`; `Blizzard_TextStatusBar/TextStatusBar.lua:160-161,196-197` then chooses percentage text. A false result also affects the player's own frame: supplied250/500 can display50% instead of exact values under NUMERIC mode unless a higher-priority numeric override applies. This visible choice requires a user decision. The proposed regression includes the actual FontString consequence but remains RED on preserved branch `classic-startup-b` at `8b510fee9`; it is not implementation approval. R20 test commits `bb6597550` and `c18dc805f` are held off master pending the user's decision. Merge candidate `classic-startup-b-merge` drops only those commits, including their three R20-only source pins; production remains identical to `91b739f1e`.

No historical known-health state was found. `UnitHealth/Max` read vitals; modern unsupported-token authentication and `canaccessvalue` concern value secrecy, not original-game knowledge. `c_api/secrets_queries.rs:205-208` explicitly has no health-max secrecy model. Unit ownership/token-classification helpers exist but do not define historical exact-health knowledge; deriving the policy from those distinct concepts would add an unsupported rule. No empty knowledge-domain query has been implemented. Original `PlayerFrame_OnLoad` aborts during UnitFrame_Initialize before `CombatFeedback_Initialize`, explaining downstream feedback errors without adding guards or dummy widgets.

## R19 selected-profile evidence

This concerns the selected runtime, not Anniversary realms generally or future TBC progression.

| Profile | Its own cache provenance | Actual QuestLog route / Interface evidence |
|---|---|---|
| Era | `AddOns/.wow-ui-sim-blizzard-ui-provenance`: `product=wow_classic_era`, `version=1.15.9.70003`, `build_key=2417084b8b041ee120d02d4adf31b0bc` | Manifest ships Vanilla/TBC/Wrath/Cata variants; selected `Blizzard_UIPanels_Game_Classic.toc:50` uses `[Game]\\QuestLogFrame.xml`; active loader maps Era to Vanilla. That selected XML lacks QuestLogHonorFrame/QuestLogPlayerTitleFrame. TOC declares no Interface; incidental other TOC values0/30001 are not build evidence. Simulator interface11507 is Vanilla-era, not a measured11509 declaration. |
| Anniversary | Its separate provenance file independently records the same product/version/key | Its separate manifest and TOC match Era and the current loader maps Anniversary to Vanilla; same selected XML absence. No claim about a 2.5.x/TBC Anniversary client. Same absent TOC Interface, same simulator11507. |

Both manifest hashes are `6647aded693f013c7ed4e1e1e613450558a781da1bf8a0494d8887e1f7810978`. Both caches' generated `ExpansionInfoDocumentation.lua` declares the existing Classic expansion queries; `ExpansionLevelConstantsDocumentation.lua:13-14,23` declares None0/BurningCrusade1/WarWithin10. Before fix the shared constant10 made `QuestFrame.lua:497,545-549` take TBC branches against Vanilla XML. Only TBC/QuestLogFrame.xml:1007,1016 declares those legacy named frames. The original startup/detail test reproduces the nil honorFrame on both profiles before projection changes. Re-evaluate this profile selection when a selected product/manifest/loader route actually changes; do not infer live realm progression from the profile name.

## Merge candidate excluding held R20 tests

`classic-startup-b-merge` was created from preserved `classic-startup-b` tip `8b510fee9`, dropping only R20 test commits `bb6597550` and `c18dc805f`. Before documentation changes, the exact net tree difference was 56 R20 test lines and three R20-only source-pin rows removed; production inputs have no difference from `91b739f1e`. The original branch remains unchanged for the later user decision.

Fresh complete B component execution at test/document revision `1029f589e`, with no skip/ignore arguments:

| Profile | Private epoch | Result |
|---|---|---|
| Era | `classic-b-merge-era-20261017T033720843124Z` | B14/14 + marker1/1; `--list` inventories15 tests, no R20 |
| Anniversary | `classic-b-merge-anniversary-20261017T033757551756Z` | B14/14 + marker1/1; `--list` inventories15 tests, no R20 |

Both use the previously sealed, profile-matching normal `sound,gui,casc` libraries at production `91b739f1e`, with exact production-equality checks, current committed source snapshots and unchanged original-CVar guards. No Cargo rebuild or startup replay was needed for a tests/docs-only candidate. Existing 24/56 startup receipts remain valid for the unchanged production; main owns verifier/merge/baseline refresh. R20 stays open, with its RED tests held off master—not converted to ignored/passing tests.

## Bounded proof ledger

Evidence root: `/home/osso/.local/state/wow-ui-sim/handoff/classic-build/` (private). Normal production `91b739f1e` is based on master `9c0251fca`; subsequent commits change tests/docs only. Each root has a separate tests commit before its observed RED and a separate producer commit. Tests execute original cached chunks/TOCs/widgets or explicitly identified statement boundaries; none modifies Blizzard Lua.

| Root / capability | Era + Anniversary proof | Remaining limit |
|---|---|---|
| R2 selected strings | Original four cases RED0/4 each before producer, then GREEN4/4; later runtime table cardinality19,624 and absent tooltip pass | Base DB2, not hotfix/native global-publication proof |
| R5 LoD roots | Original startup stops force-loading Transmog; independent required-LoD side effects/order preserve; two tests GREEN each | Manual Transmog load unsupported |
| R7/R8/R9 empty domains | Original product alerts, loot frame recycling, tracking load/event hide all GREEN; separate R7 fresh/mutated-table isolation PASS | Temporary empty domains only |
| R11 selection | Original init/row/detail statements GREEN, invalid reset and later roster-shrink PASS | Not whole FriendsFrame lifecycle/native cursor policy |
| R15 replay | Original ordered CombatLogBase colors/filter keys and secure/public isolation GREEN | Not populated combat-log history |
| R17 material | Original function RED at:856, then Parchment/no-input and supplied Bronze map GREEN | Getter-only publication, no broad quest bundle |
| R18 fixture scope | Original real ReputationStatusBarTemplate Update RED at:148, then empty watch and preserved supplied snapshot GREEN | Retail/PTR preservation bounded to existing reputation tests, not full-profile native parity |
| R19 selected Vanilla | Original detail/startup RED at nil TBC-only honor child, then original QuestLog_Update GREEN with expansion0 and no fabricated children | Selected cache/runtime only, not live Anniversary progression |
| Marker active state | Original startup selection RED both, then GREEN both | No Place/Clear effects |
| R20 held off master | Historical test executes RED both on the missing UnitFrame:737 query; preserved on `classic-startup-b`, absent from the merge candidate | User-owned visible policy decision; no producer; startup errors remain |
| R10/R14 | No integration/claim | Wrath dependency not landed; no duplicate skill/timer model |

Exact current-production receipts:

| Gate | Saved epoch / result |
|---|---|
| Era implemented B / preservation | `classic-b-era-expansion-final-20261017T024932821599Z`: B14/14, marker1/1, A6/6, empty-history1/1 |
| Anniversary implemented B / preservation | `classic-b-anniv-expansion-final-20261017T025752560605Z`: same22 passing cases; separately selected `r20-open-red`0/1 |
| Era R20 held | `classic-b-era-health-open-red-20261017T025825544160Z`:0/1; no test ignored or silent pass |
| R7 freshness / R11 shrink | `classic-b-era-fresh-shrink-20261017T030105399104Z`, `classic-b-anniversary-fresh-shrink-20261017T030113488570Z`:2/2 each, test source `2a9f6a989` |
| Final R2 table/consumers | `classic-b-era-strings-count-20261017T031040280731Z`, `classic-b-anniversary-strings-count-20261017T031050032015Z`:4/4 each, test source `f8d37d184` |
| Retail preservation | `classic-b-retail-preserve-tests-20261017T030705747887Z`: reputation22, plain8, social9; `classic-b-retail-social-neighbor-20261017T030752527011Z`: C_social8. All47 pass on normal library `c18dc805f`, production equal to `91b739f1e` |
| PTR reputation | `classic-b-ptr-reputation-tests-20261017T031818416590Z`:22/22 on normal library `2a9f6a989`, relevant production equal |
| Mists preservation | `classic-b-mists-preservation-20261017T031828328531Z`: cast-colors2, cast-fade1, class-colors2, honor3; all8 pass on source `f8d37d184`. Timeout subprocess summaries are not additional logical tests |
| Retail check | `classic-b-retail-check-20261017T030721786425Z`: `cargo check --no-default-features --features sound,gui,casc,client-retail`, exit0 |
| Startup | `classic-b-era-expansion-green-20261017T024237379149Z/era-startup-expansion`, `classic-b-anniv-expansion-green-20261017T025037584381Z/anniversary-startup-expansion`: each24 unique/56 occurrences, exit1; original CVar guards unchanged |

Startup is **not clean**. R20 tests are held off master on the preserved branch; the merge candidate's bounded B suite does not include R20 and does not claim full-project or clean-startup acceptance. Refreshed A baseline remains36/38; captured B output is retained separately pending the blocked roots/acceptance. The R17/R18 pairs initially unmasked after authentic string selection were fixed under separate approvals; R19 then unmasked R20 and downstream feedback, which remain disclosed. StoreUI's cursor pair disappeared after the separately merged master fix and gets no B producer credit. Runtime uses fresh byte-exact child XDG CVar copies and existing profile caches with `WOW_SIM_CASC=0`; no install extraction/re-pin occurred. Each Classic cache independently records1.15.9.70003/key2417084b8b041ee120d02d4adf31b0bc.

The staged tests had private `rilua_mut`/`state_types` accesses: tests now use the public post-load restoration lifecycle and existing public GuildMember re-export. No passive production ingress was added. An initial R18 supplied-snapshot test replaced the debug global rather than the captured query table; corrected test-only to supply fields in the actual table, with failure evidence retained. Temporary `tempfile` extern is attributed to a saved emitted Cargo artifact from the same owned target slot; copied component inputs, cfgs, hashes and provenance remain sealed.

## Known gaps (current cycle)

- [x] Implemented B roots are bounded GREEN on both profiles: 14 tests, plus marker1 and A7 preservation. R7 freshness and R11 roster shrink have subsequent targeted passing receipts. Exact root/test matrices and final current-source preservation remain separate from whole-goal completion.
- [ ] R20 producer explicitly held for a user-owned visible-behavior decision. Its historical tests execute RED on both profiles and remain only on preserved `classic-startup-b` (`8b510fee9`), excluded from `classic-startup-b-merge` and held off master pending the user's decision. No missing query is published and the candidate false return is not an approved contract.
- [ ] Full B completion/startup remains blocked: current both-profile captures report24 unique/56 occurrences (exit1), including R20 and downstream uninitialized feedback, plus skill/timer dependency pairs. Store cursor pair disappeared after separately integrated master9c0251fca, not a B producer.
- [ ] R10 shared skills and R14 shared zero-result timers await wrath-fixes landing; no duplicate model/producer introduced.
- [ ] Replacing temporary domains with real reward/roll/tracking/timer state is required before populated claims. Retire each endpoint when its backing system exists.
- [ ] R17 quest-material records were separately attributed and authorized; GREEN pending. R18 reputation-fixture scoping is implemented, GREEN/preservation pending. Historical unmasking disclosure remains; R16 Store cursor attribution stays unstaged.

## Out of scope

Blizzard Lua changes, native parity, populated product/loot/tracking/timer domains, complete guild/skill XML lifecycle, speculative Store notification policy, and manual unsupported Transmog loading.
