# Historical retail Patch 3.3.5 API audit

Frozen page 25049, revision 247986, timestamp 2010-07-10T15:47:20Z; supplied October 9, 2026. Manifest identity and literal response/wikitext SHA-256 matched before copying. Historical retail 2010 is separate from Wrath Classic 3.4.x (2022+).

## Source format

Existing section/bullet flags do not parse `New API functions`, `New FrameXML API`, `New Events`, `API Changes` and `Removed FrameXML API` colon inventories. New `--legacy-section-lists` is opt-in and preserves original line numbers, explicit parentheses and return prefixes. Full-page extraction uses unchanged default flags. No numeric header counts occur; five named section headers are retained separately in extraction.

124 inventory occurrences: 68 global additions, six FrameXML additions, 47 events, one changed `NotifyInspect`, two FrameXML removals. 130 nonempty full-extract rows and 70 explicit signature/return fragments (69 parenthetical, one return-only) remain independent accounting targets. Identity-only lines do not acquire signatures from linked pages.

## Sources

- [Frozen source](../../../data/third-party/warcraft-wiki/patch-api/sources/3.3.5-api-changes.wikitext).
- [Literal source receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/source-response.json).
- [Spec](../../specs/patch-3-3-5-publication-sweep.md).

## See Also

- [[patch-4-1-0-api-audit]] — actual later retail successor.
- [[patch-4-0-1-api-audit]] — actual integrated retail successor; no section/symbol overlap with the 124 own occurrences.

## Proof boundary

Parser RED fails on the missing opt-in flag; GREEN fixture passes at 1658d0e36. Own retail publication discovery at f9b98435d observes 80 matches / 44 gaps across 124 rows. Exact known gaps are retained before GREEN; no missing-name shims added.

## Capability matrix

| Source scope | Accounted | Still unsupported | Proof |
|---|---|---|---|
| Publication inventory | 124 occurrences; 80 matches, 44 mismatches | 19 event, four FrameXML and 21 global gaps | Own RED, GREEN 1/1; negative 44 → 45 rejects fabricated global |
| Historical signatures | 70 literal fragments; missing parentheses remain missing | Historical input/coercion, output arity/value and native payload semantics | Source only; no linked-page expansion |
| Full-page prose/headers | 130 rows: 129 metadata/cross-references, one semantic gap; five named headers, no numeric counts | Server may throttle NotifyInspect and withhold availability events | Retained full extract; source-backed precise gap |
| Removals | UIFrameFlashSwitch / ToggleCombatLog already absent | No new runtime removal or non-retail parity claim | Full cached-retail/src/tests whole-word scans, no consumers |
| Cheap modeled closures | Zero | Legacy presence/toon identities, friend-of-friend/block/invite/selection/service lifecycles, authentication and saved account chat settings | Existing source/state examined; plausible constants or account IDs are not 2010 contracts |

[Ledger](../../../data/project/patch-api/sources/3.3.5-page-coverage.json): 324 IDs = 124 inventory + 130 full-extract + 70 signature/return. Dispositions: 32 publication-only, two absence-only, 46 superseded-publication, 44 publication-gap, 129 metadata-only, one semantic-gap, 70 signature-gap. Later-removal credit explains current absence, not historical behavior. Existing BNGetFriendInfo inert binding remains a later-removal mismatch; it is not a removal on this page, and no existing wrapper/default is deleted. Existing chat geometry remains temporary session-local Lua state, not account persistence.

[Consumer scans](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/consumer-scans.json) retain Lua/Rust source/test/cache hits for every inventory identity. Separate [whole-tree removal scans](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/whole-tree-retirement-scans.json) read all UTF-8 files without extension filters: 1,653 src, 2,159 tests, 4,040 cache files; binary filenames are explicitly recorded. Both removed names have zero consumers. All identities are unqualified, so qualified/bare searches coincide. No vendor/cache or runtime writes. Current sweep uses actual retail 4.0.1+ successors only. Main added 4.0.1 after rebase onto `9b932d3f8`; its inventory has no section/symbol overlap with this page. Original 4.1.0+ capture and all historical seals remain unchanged. Native 2010-client parity and current coordinator acceptance remain unproven.

## Targeted development evidence and frozen replay

[Command ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/command-ledger.json) seals exact revisions, scopes, argv, exits and original logs. At 89f37f0f6, own retail GREEN passes 1/1, negative exits 1 with exactly 45 gaps (44 → 45), existing temporary chat test passes 1/1 with concrete 430×120 and BOTTOMLEFT/11/22 values. This is a narrow existing session-state proof, not a new model, restart persistence, historical/native or account-settings parity. Parser GREEN 1/1 remains valid; no parser change since its proof. Rust sweep formatted before commit. Only targeted development tests/formatter ran; no check/lint/readability/profile/startup/all-publication/build/final suite, deploy, push, merge or delegation. Six inherited iced manifest deprecation warnings remain in receipts, unsuppressed; no warning-clean gate claim.

[Historical validator](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/validate.py) reproduces own source/register/extract and derives ID/status/known-gap/negative/command totals from SHA-sealed inputs. Separate historical ledger/gap sidecars are mandatory from first capture; live/future current closures never enter replay. Compact deterministic gzip bundle (296,988 bytes) archives 77 files, including exact parser/extractor, 68 actual later retail registers, selected proof source and full registry/cache manifest. 25 sealed files; all evidence under 5 MB. Validator uses only its relocated root and archived parser bodies, with no Git, target, installed project files or mutable later audit dependency. Registry end 1.0.0 is checked; no early cutoff. This is selected-source replay, not a full native runtime snapshot.

[Unchanged output proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/unchanged-output-proof.json) retains base-relative literal identity for 149 prior register/extract files; none edited. Validator fixture RED fails specifically because replay implementation was missing. [Replay GREEN receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/validator-development-proof.json) at 6c5c8fcf9: one unittest passes clean relocation outside the checkout with no `.git`/`target`, unchanged results after synthetic current coverage/gap/4.0.1 closures, and exact source/log/historical-ledger/historical-gap/bundle tamper rejection with byte-identical restoration. Original manifest, ledger/gap seals, archive, command ledger and logs remain untouched; replay proof is a separate later receipt. No main-owned final gate is claimed.

## Integrated proof status — 2026-10-09

Canonical snapshot `2b0a8caef`. Independent verifier 221 [report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/integrated/p335-independent-report.md) and [receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/integrated/p335-independent-receipt.json) at `81ee0471d` record fresh historical validator and default/opt-in real-source CLI byte-identity PASS. All 25 original seals remain unchanged; original receipts are immutable. Retained relocation/tamper fixtures were not rerun. Actual 4.0.1 was added at `81ee0471d`; added inputs have zero `(section,symbol)` and bare-symbol overlap with all 124 own occurrences. No changed expectation or model closure.

[Current publication results](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/integrated/current-publication-results.json) and [scope receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/3.3.5-session-2026-10-09/integrated/current-publication-scope.json) record 124 rows, 80 matches/44 gaps, unchanged from original discovery. At `f1adc06a5`, current retail prefork publication passes 72/72; this is simulator publication proof only. [Aggregate profile follow-up](patch-3-4-2-api-audit.md#integrated-proof-status--2026-10-09) records Mists `--tests` check exit 0, six inherited iced manifest warnings only and no non-vendor warnings; verifier 224 review pending. Headers, signatures and semantic/native proof limits remain untouched.

Main portable gate at `399263988` remains RUNNING at this snapshot; latest CI pending, old full-suite Garrison/prefork and inherited integration/library failures unresolved. No parent acceptance, native parity or full handoff acceptance. Historical captured claims above retain their original scope and revisions.
