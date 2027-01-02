# Patch 5.0.1 API audit

Historical retail pageid **554410**, revision **5344081**, timestamp **2012-08-06T00:56:48Z**, supplied October 8, 2026. Entire source: `#REDIRECT [[Patch 5.0.4/API changes]]`. Destination is covered by the separately integrated [[patch-5-0-4-api-audit]]; this audit never follows or reconstructs it.

## Coverage matrix

| Scope | Accounting | Proof boundary |
|---|---|---|
| API inventory | Zero entries/header counts | Existing default generator; no fabricated identities |
| Redirect | One `source-context-001`, metadata-only, no capabilities | Exact retained extract, no destination credit |
| Modeled behavior | Zero statements | No runtime changes or positive API parity claim |
| Publication gaps/problematic contracts | Zero source rows | Empty observations prove only harness execution |
| Retirements | Zero candidates/scans | No runtime retirement edits or absence-by-scan claim |

## Discovery boundary

[Source receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/source-response.json), [pin](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/source-pin.json), [provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/5.0.1-api-changes.provenance.json) preserve the literal redirect. [Register](../../../data/project/patch-api/sources/5.0.1-wikitext-register.json), [extract](../../../data/third-party/warcraft-wiki/patch-api/sources/5.0.1-api-changes.txt) and [ledger](../../../data/project/patch-api/sources/5.0.1-page-coverage.json) use existing default flags. No parser changes.

The integrated retail sweep starts with the actual 5.0.4 register, followed by 5.1.0 and all later retail registers. Classic 5.5.x registers are not successors in this historical line. The literal redirect still contributes no destination API rows or behavior proof.

## Historical verification

The counts below belong to the retained pre-integration proof, not a new gate on the rebased head.

Own zero-row prefork **1/1** and all retail publication/factory cases **64/64** pass. Both own observations are exactly `{}`: harness execution only, not positive API proof. Dedicated fabricated entry fails at the exact **1 → 0** row-count boundary before API observation; no runtime or inventory edits. Eleven root Python programs pass **112/112** fixtures; supplemental 12.0.0 generator tests pass **7/7** with PyYAML supplied by `uv` after a retained missing-dependency failure. Total **119/119**. All **68 registers/65 extracts** and the supplemental 5.4.0 diff extract reproduce; exactly three inherited extraction failures (12.0.5/12.0.7 byte mismatches, 12.1.0 unsupported template) remain. Formatting and Mists `cargo check --no-default-features --features sound,gui,casc,client-mists --tests` pass with **zero non-vendor warnings**; six inherited iced manifest warnings and summary remain unsuppressed.

[Command ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/p501-command-ledger.md) and compact tree-ID receipts pin exact command revisions and scopes. Historical validator passes with **112 sealed own records**, compact historical Git tree/blob IDs and **58 pinned prior validators**. Source-response and own-log tampering reject at exact seals and restore byte-identically. `tools/check_patch_validators.py 4de10030584362eb4c1fe37a6e512b4e6e5d555a` passes **59/59 clean** and **60/60 synthetic-later** validators, zero failures and no oversized evidence. [Final gate ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/p501-final-gate-ledger.md) and [gate summary](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/p501-validator-gate-summary.json) retain commands, exact revisions, commit sequence and report seals. Integration preserves these historical results and proof identities; they do not establish current-head acceptance. No full-suite, startup, native-client or modeled behavior claim.

## Integration and portability — 2026-10-09

Rebased onto canonical `60c203907`; `4cfd86bb2` replaced the queued 5.0.4 sweep placeholder with the actual integrated register. Destination accounting remains exclusively in [[patch-5-0-4-api-audit]]. Zero API rows and the single metadata-only redirect context remain unchanged; native behavior is unproven.

[Portability mechanism](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/portability.md) and [replay receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/portability-proof.json), committed through `cfabf6b3b` and `a0ca448c4`, record compact tree/blob pins: mapping **12,837 bytes**, gzip archives **546,822 bytes**, total added portability artifacts including receipt **590,119 bytes**. **119 existing evidence files** remain byte-identical; the adapted validator preserves the original separately under its historical seal. Own historical validation passes at `cfabf6b3b` locally and in a fresh clone with all five checked historical commit objects absent before and after replay. Its printed register/extract/sweep counts validate recorded evidence, not newly executed commands.

Retained [integrated own-sweep log](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/own-sweep.log) and [receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/own-sweep.proof.json) record the focused sweep at `4cfd86bb2`: **1 passed, 0 failed**. Command exit is explicitly `null` because the tool result was not retained; no exit-0 claim follows.

The [integrated validator log](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/validator-gate.log) and [SHA-sealed receipt](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/5.0.1-session-2026-10-08/integrated/validator-gate.proof.json) establish the shared gate at `a0ca448c4`: **exit 0, 64/64 clean and 65/65 synthetic-later**, zero failures. These results cover that recorded revision, not a new gate on subsequent docs commits. Independent verifier 159 checked applicability at `189283bce`: 119 retained files, eight archive IDs and seals match; no integration blocker. No source/runtime/tool changes beyond redirect-sweep registration of the actual 5.0.4 successor. Historical counts, gaps and extraction limitations remain unchanged. No CI-green, new broad-check, source-reproduction, native-client or modeled-behavior credit.

## Sources

- [Publication spec](../../specs/patch-5-0-1-publication-sweep.md).
- [Pinned wikitext](../../../data/third-party/warcraft-wiki/patch-api/sources/5.0.1-api-changes.wikitext).
- [Binding handoff](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/handoff-laptop-to-agent-server/HANDOFF.md).

## See Also

- [[patch-6-0-1-api-audit]] — redirect-only template.
- [[patch-5-1-0-api-audit]] — later historical retail page.
- [[patch-audit-validator-portability]] — sealed historical inputs.
