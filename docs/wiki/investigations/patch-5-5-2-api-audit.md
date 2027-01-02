# Patch 5.5.2 API audit

Verified source: 2026-10-08. Warcraft Wiki pageid `686956`, revision `6778080` (2026-07-22T05:39:42Z), refetched through MediaWiki and pinned in `39bb21f41`. This is a Mists of Pandaria Classic resources-only stub. [Wikitext](../../../data/third-party/warcraft-wiki/patch-api/sources/5.5.2-api-changes.wikitext), [provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/5.5.2-api-changes.provenance.json).

## Profile and register-chain decision

The page states `TOC: 50502`, an ancestor build in the `505xx` Mists Classic line. Audit against current `client-mists` interface 50504 and the `mists/AddOns` cache, following [[patch-5-5-4-api-audit]] and [[patch-5-5-3-api-audit]]. The register uses `--client-line mists-classic`; extraction uses `--canonical-patch-navigation`. No tool behavior changes.

Only later Classic registers 5.5.3 and 5.5.4 belong in this page's `later_registers`. Neither Classic register is added to a retail chain. Retail MoP-era 5.0–5.4 history is distinct from 2025–2026 Mists Classic.

## Harness and exact accounting

[Discovery test](../../../tests/patch_5_5_2_publication_sweep.rs) asserts the Mists profile/interface/cache, loads real cached SharedXMLBase and SharedXML without Lua errors, then runs the shared classifier. It does not use retail-only `prefork_full_ui`. No real API identities require additional publishers in this revision.

| Scope | Accounting | Proof boundary |
|---|---|---|
| Inventory / header counts | 0 / 0 | Empty-inventory proof only; no positive API coverage |
| Extract metadata | Four IDs: navigation, Resources heading, TOC, diff pointers | All metadata-only; no behavior credit |
| Gaps / retirements | 0 / 0 | No source-listed contracts or removals |
| Linked comparisons | Unexpanded | External boundaries, not silently covered |
| Publisher loading | Mists SharedXMLBase and SharedXML | Not full-Game startup or native parity |

[Coverage ledger](../../../data/project/patch-api/sources/5.5.2-page-coverage.json) accounts for every extract row. No runtime, shim, vendor, Wowless or generated WowlessData changes. Both later Classic inventories are also empty; no listed re-additions. Whole-word Mists cache scans exclude Documentation; complete src/tests scans use `/usr/bin/grep` and retain untruncated output. These are page-context scans, not positive consumer-free retirement proofs for invented identities.

## Verification

Retail sweep/factory cases pass 57/57. Mists 5.5.2/5.5.3/5.5.4 cases pass 4/4; all three page outputs are `{}`. Mists `cargo check --tests` passes with zero non-vendor warnings; seven vendor-manifest warning lines remain untouched. The injected-row negative control exits 101 at the expected `register row count changed` boundary, left 1 / right 0. Complete command vectors, revisions, log hashes and receipts live in the own [evidence directory](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08). The fresh pinned-master sweep also passes 57/57; every one of 9,749 observations on 56 retail pages is identical. Retail client-line controls pass 3/3.

Own validator passes with 151 sealed session inputs. At `0a030682a`, the branch's `tools/check_patch_validators.py` passes 44/44 clean validators and 45/45 after the synthetic unrelated later audit, with zero failures. [Gate summary](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/gate-summary.json) and [full report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/gate-report.json) record the tested branch revision. Own sealed-log tampering is rejected before byte-identical restoration; [tamper proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/tamper-proof.json) retains the exact failure.

All 87 Python fixtures and formatting pass. Reproduction regenerates all 59 registers byte-identically; 56/59 extracts reproduce. The inherited 12.0.5, 12.0.7 and 12.1.0 extract failures remain unchanged. Shared sources are copied from pinned Git revisions into reproduction scratch, including transclusions. Passing an empty inventory gives no positive API or full-Game startup credit.

The separate pinned-master portability control at `896086537` passes 43/43 clean validators and 44/44 with the synthetic later audit. [Master gate report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/master-gate-report.json) covers the prior set, not the new validator; the branch gate above covers both. [Prior-validator receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/prior-validator-set.json) derives that exact set with `git ls-tree`, and both branch phases contain precisely the expected additions. Own-source response tampering is rejected against Git-pinned provenance before exact restoration.

All acceptance inputs are committed, with no ignored or uncommitted dependencies. Shared files are read at recorded Git revisions; mutable comparisons stay within this audit's own session directory. Later wiki/spec/report-only commits do not alter any sealed input or runtime proof scope. Wiki index/log byte and line counts are checked against the preceding commit; the continuation preserves at least its initial 2,743/496 lines. [Proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08/proof-ledger.md) retains exact scope and invalidation rules.

## Sources

- [Evidence and validator](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/5.5.2-session-2026-10-08).
- [Spec](../../specs/patch-5-5-2-publication-sweep.md).
- [Per-page procedure](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/handoff-laptop-to-agent-server/HANDOFF.md).

## See Also

- [[patch-5-5-3-api-audit]] — same-line successor.
- [[patch-5-5-4-api-audit]] — harness and ancestor-TOC decisions.
- [[patch-audit-validator-portability]] — Git-pinned shared inputs and own-session seals.
- [[client-profiles]] — separate client histories and source caches.
