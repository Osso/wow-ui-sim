# Patch 2.5.5 SOURCE accounting

Bounded frozen SOURCE/contract audit, separate Classic/TBC history within the full registry through 1.0.0. [Literal source](../../data/third-party/warcraft-wiki/patch-api/sources/2.5.5-api-changes.wikitext); [audit](../wiki/investigations/patch-2-5-5-api-audit.md) documents interpretation and proof limits.

## What it must do

- [x] Validate frozen page 686953/revision 6838475/time 2026-08-20T15:48:09Z, response/raw hashes, returned content, complete manifest and registry identity before granting accounting credit.
- [x] Preserve all five nonblank rows, one summary, literal linked targets, source TOC 20505, and absence of explicit API/signature/header/removal/transclusion inventories.
- [x] Keep four linked/state/native contracts UNPROVEN with unspecified members, arguments, returns, event triggers/payloads, transitions, security and native equivalence.
- [x] Derive seven configured profiles from copied code/features/manifests; Anniversary 11507 must not become TBC 20505 by name. Missing matching interface is not an unsupported-client diagnosis.
- [x] Keep 2.5.6 same-line frozen reference pending main integration, with no supersession credit. Reject retail 3.x/Cata 4.x/Wrath Classic 3.4/Era 1.x successors and positive empty-inventory parity.
- [x] Replay sealed original source/tools/configuration/ledger/proof in a fresh copied process without Git, target, current tools or current runtime; reject serialized ledger/log tampering and restore original bytes/hashes.

## How it works

- [Audit and historical proof](../wiki/investigations/patch-2-5-5-api-audit.md)

## Implementation inventory

- `data/third-party/warcraft-wiki/patch-api/sources/2.5.5-api-changes.{wikitext,txt}` — exact raw/plaintext source.
- `data/project/patch-api/sources/2.5.5-page-coverage.json` — literal rows and explicit proof limits.
- `data/patch-api/evidence/2.5.5-session-2026-10-09/validate.py` — bounded frozen-source/configuration replay.
- Same evidence directory: historical tools, copied configured inputs, full frozen registry/manifest and successor pair, seals and proof receipts.
- `replay_controls.py` — serialized tamper/restoration and fresh archive replay.

## Tests asserting this spec

- `data/patch-api/evidence/2.5.5-session-2026-10-09/test_source_accounting.py` — exact counts, all-row omission/credit/literal mutation, source identity, precise contracts, configured interface/measurement limits, pending successor and text reproduction.
- `replay_controls.py` — ledger/log seal rejection, restoration, relocated archive member hashes and fresh process.

## Known gaps (current cycle)

- [ ] Main owns integration of 2.5.6 and any matching native/profile/final gate; this source slice cannot close those contracts.

## Out of scope

Runtime/profile/shared classifier changes, linked expansion, native probes, vendor/cache/Wowless edits, broad/check/lint/startup/full-suite/final gates, delegation/model CLIs, push/merge/deploy. No meaningful literal state model is specified by this page.
