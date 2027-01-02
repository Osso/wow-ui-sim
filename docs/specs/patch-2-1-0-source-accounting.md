# Historical retail Patch 2.1.0 SOURCE accounting

Frozen page 279373/revision 6767102, timestamp 2026-07-09T22:15:03Z; describes original 2007 retail, not Classic 2.5.x, Wrath 3.4.x, Era or current native. [Audit](../wiki/investigations/patch-2-1-0-api-audit.md).

## Requirements

- [x] Retain exact response/raw identities and manifest pin; preserve complete 101-page registry through 1.0.0.
- [x] Account all literal APIs, events, CVars, widget/template references, commands, prose, headings and signature spans, including duplicate identities, malformed spelling and source comments.
- [x] Keep linked summaries, template/header documentation and transclusions unexpanded; no inferred member list, argument coercion, alias, default or native credit.
- [x] Add only opt-in inventory parsing; preserve both default bytes and recorded flags for historical templates.
- [x] Seal compact original ledger, gaps, tools, registry, successor inputs and command logs; replay in copied isolated processes without Git, target or current source files.
- [x] Reject ledger/log tampering and restore exact bytes; retain later GREEN receipts separately from original seals.

## Proof boundary

Every behavioral contract remains UNPROVEN. Static source inventory is neither supported publication nor native behavior. No runtime/model change or bounded-state closure claimed. Main owns actual queued retail 2.2.0/2.3.0/2.4.0/2.4.2/3.0.x successor integration and final gates. Classic inputs never supersede this retail page.

## Implementation and tests

- `tools/gen_patch_wikitext_register.py`: `--legacy-retail-profiling-summary` only; shared extractor unchanged.
- `tools/build_patch_2_1_0_accounting.py`: pure literal row/span accounting; no runtime model.
- `tools/test_patch_2_1_0_source.py`: source/default-byte/recorded-template fixtures and individual omission controls.
- `data/{project,third-party/warcraft-wiki}/patch-api/sources/2.1.0-*`: mutable current source accounting.
- `data/patch-api/evidence/2.1.0-session-2026-10-09/`: immutable original evidence and separate current receipts.

## Targeted development proof

[Proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/2.1.0-session-2026-10-09/development-proof-ledger.json): four distinct own source fixtures GREEN (parser/default/recorded-template 3/3 at `3f32a7629`, accounting/omission 1/1 at `ab51d7373`); own copied-process fixture GREEN 1/1 at `ab51d7373`. 971 individual omission controls, one fabricated capability control, 19 serialized seal/manifest reject-and-restore controls and missing-gap restoration. Synthetic mutable current drift leaves replay stdout identical. Original 18 seals/101 snapshots unchanged; GREEN logs/receipts separately sealed. No runtime or final acceptance.

## Missing

- [ ] Real profiling attribution/caching/reset and scriptProfile persistence/reload semantics.
- [ ] Native signature acceptance/returns, event ordering, secure/template, macro/raid, loader, UI layout and bug-fix behavior.
- [ ] Main supported-publication/native/integration acceptance; no broad gates authorized here.
