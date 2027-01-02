# Retail Patch 5.3.0 API audit

Pinned pageid 423274 revision 4065122 and separately pinned transcluded diff pageid 330804 revision 3188422. Parent pageid 38992 revision 6611399 states `|toc = 50300`, `|Release = May 21, 2013` and build 16977. Diff captions compare 5.2.0.16650 → 5.3.0.16965. This is the 2013 retail Mists line, not Classic 5.5.x; neither redirect nor stub.

## Source and parser coverage

The main page describes loot specialization, stable expansion, embedded support browsing, trade-link encoding and an InterfaceOptions ordering bug. Its diff is a separate source, not silently expanded HTML. Original responses and both raw pages are retained in the [session evidence](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/5.3.0-session-2026-10-08).

The register contains 44 occurrences: 15 global APIs, 3 FrameXML functions, 9 events, 14 widget methods and 3 widget handlers. Every table header count matches the parsed count. After rebasing onto master `a82b8eb1c`, `parse_mists_automated_diff` and `--mists-diff` are inherited unchanged from master; their formerly byte-identical branch copies were dropped. Only `parse_mists_widget_handlers`/`--mists-widget-handlers` is additive and opt-in. Handler symbols retain Browser ownership and `widget-script` kind.

Real merged retail registers start `later_registers` in order: 5.4.0, 5.4.1, 5.4.2, followed by 5.4.7, 5.4.8, 6.0.1 and subsequent retail registers. Classic registers are excluded. The refreshed 5.3.0 sweep retains exactly the historical 44 observations and 15 publication gaps; these later audits introduce no attributable replacements.

## Capability coverage

| Contract | Proof level | Limit |
|---|---|---|
| Every inventory identity | Register/header reproduction; all publication cases pass | Publication is not historical output/security parity |
| GetPVPRoles / SetPVPRoles | New bare/cached tests assert stored tank/dps, healer-only and all-false transitions | Existing shared lfg_roles backing; not historical role-update event production |
| PrepVoidStorageForTransmogrify / UNIT_DYNAMIC_FLAGS | Whole-word consumer/caller scans; bare/cached absence assertions pass | Already absent; no runtime retirement added |
| Browser engine, support ticket/survey and history | Problematic native-service domain | Generic frame methods/inert navigation cannot establish a browser engine |
| Loot award policy, legacy upgrades/tracking/battleground metadata | Exact publication gaps reviewed; prose contracts pending | No fabricated default values or aliases introduced |
| Stable pages, trade-link field migration, historical InterfaceOptions bug | Pending source contracts | No historical fixtures; current client Settings is not the 2013 panel list |

No runtime source changed. No Blizzard/vendor/Wowless/WowlessData modifications or monkey-patches. Existing temporary defaults are labeled publication-only, never credited as modeled domain behavior.

## Row accounting

All 60 IDs are accounted for: 44 inventory occurrences, 11 main-page extract rows and 5 diff captions. Current discovery has 29 bounded publication/absence rows, 21 pending rows (15 publication gaps plus 6 prose contracts), and 10 metadata-only rows. [Ledger](../../../data/project/patch-api/sources/5.3.0-page-coverage.json) separates publication from modeled behavior.

| Publication gaps | Precise missing backing |
|---|---|
| AcknowledgeSurvey; HideKnowledgeBase; ShowKnowledgeBase | Historical support/survey/knowledge-base service and embedded-browser integration |
| GetBattlegroundPoints; GetLFGRoleUpdateBattlegroundInfo | Historical team-score/objective producer and role-update invitation metadata |
| SetLootSpecialization | Loot-selection state/award policy; constant-zero getter is not that system |
| Browser CopyExternalLink, DeleteCookies, NavigateBack/Forward/Reload/Stop, OpenTicket | Native browser history, cookies, clipboard/external-link and ticket integration |
| Browser OnEditFocusGained / OnEditFocusLost | Browser focus lifecycle is unsupported; shared callable focus methods do not provide these scripts |

The six prose limits are loot award policy, historical five-page/fifty-slot stable layout, support website integration, Browser domain, trade-link/Cooking field encoding and the old InterfaceOptions list-ordering bug. The transclusion pointer is metadata because the actual diff is separately inventoried. No missing historical contract is claimed resolved by a plausible default.

## Retirement evidence

GNU `/usr/bin/grep -RInwF` scans retain untruncated qualified and bare-name results. Cached retail AddOns scans exclude `*Documentation*` files/directories. Both removed identities had zero cached consumers and zero prior src/tests references. Final caller scans include only this audit's explicit absence assertions. The bare-name scan includes direct calls, `pcall(Name, ...)` and conditional references.

`git ls-tree`/`git show` scans at base 896086537 and pinned p542/p541/p540 revisions find no re-addition in the retail chain. No new retirement action was necessary; existing absence remains the target.

## Historical verification

Source reproduction: 59 registers byte-identical; 56 extracts match, with the exact inherited 12.0.5/12.0.7/12.1.0 failures preserved. All six `tools/test_*.py` scripts pass (89 fixtures). Targeted acceptance passes: 58 publication cases, one cached and one bare behavior case, one existing PvP startup unit test, warning-clean non-vendor Mists check and format. Negative control changes only GetPVPRoles to a missing name and raises the non-ok set from 15 to 16; every other observation is identical. Own portability gate passes at 8fdf8c185: 44/44 validators in a clean checkout and 45/45 after synthetic later audit, with zero failures. Own immutable log tampering is rejected and exact restoration passes. All audit gates are complete; 15 publication gaps and six prose contracts remain explicitly pending, not falsely modeled. Master baseline gate passed 43/43 clean and 44/44 later (including its synthetic audit).

The initial cold-target launch lacked an output path and preceded the first commit, so it is diagnostic only. Committed-input discovery retains every result. Long commands stream to logs and run asynchronously; no full integration suite is run.

## Sources

- [Source provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/5.3.0-api-changes.provenance.json).
- [Pinned register](../../../data/project/patch-api/sources/5.3.0-wikitext-register.json).
- [Publication spec](../../specs/patch-5-3-0-publication-sweep.md).
- [Parser origin](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.3.0-session-2026-10-08/parser-provenance.json).
- [Validator portability](patch-audit-validator-portability.md).

## See Also

- [[patch-5-4-7-api-audit]] — next merged retail register.
- [[patch-6-0-2-api-audit]] — later scenario bonus API supersession.
- [[patch-audit-validator-portability]] — historical proof gate.

Runtime code is unchanged, so the conditional master-relative library and addons-enabled startup comparison was not triggered. Targeted integration/prefork/lib coverage still passed. Index/log grew from their recorded baselines; no bytecode cache or ignored scratch input is used. No push, merge or agents were run.

## Rebased integration (2026-10-08)

[Integrated receipts](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/5.3.0-session-2026-10-08/integrated) pin master `a82b8eb1c` and preserve every historical session artifact. The compact mapping records original/rebased patch IDs, rebased commit trees and directory tree IDs, not per-file inventories. Parser-copy removal and wiki insertion conflicts retain their original patches. No `src/` or vendor changes.

All 65 registers and 62 main-page extracts reproduce with recorded flags; the three inherited extraction failures remain unchanged. The supplemental 5.4.0 diff extract also reproduces. Branch retail publication/factory cases pass 61/61 versus master 60/60. All 64 other retail and Classic Mists sweep observations are byte-equivalent JSON values versus the pinned master; Mists cases pass 6/6 on both revisions, including the retail-exclusion control. Own prefork/integration cases pass 2/2 each, Python fixtures 96/96, format and Mists check pass with zero non-vendor warnings. The negative control introduces exactly one missing GetPVPRoles observation: 15 → 16 gaps, all other observations unchanged.

No supersession or known-gap edits were needed. Historical publication and prose limits remain pending. One pre-commit driver launch is explicitly diagnostic; committed-input acceptance replaces it. Shared compaction work is excluded; every file written for this integration is below 5 MB. Largest evidence file: 482,854 bytes.

`python3 -B tools/check_patch_validators.py` passes at `e345059e1`: 54/54 clean and 55/55 after synthetic later audit, zero failures; all 52 pinned prior validators pass in both phases. The historical validator is unchanged and the additional integrated validator seals refreshed receipts against committed directory trees. [Gate summary](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.3.0-session-2026-10-08/integrated/gate-summary.json). Index/log retain 2,767/536 lines. No bytecode cache, runtime changes, push, merge or agents.
