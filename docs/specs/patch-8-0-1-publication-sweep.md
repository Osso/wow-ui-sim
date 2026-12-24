# Patch 8.0.1 publication audit

## Source and scope

Audit Warcraft Wiki page 149302, revision 1463362 (2023-07-20T21:26:53Z), refetched 2026-10-08. The register retains nested namespace additions, named prose removals and every added/removed event occurrence. Extract retains migration prose, replacement guidance and references; linked resources are not expanded. Parser changes are opt-in `--bfa-prepatch`, distinct from the parallel 8.1.5 bullet parser.

## Required behavior

- [x] Prefork full-UI sweep probes every register occurrence using the shared raw/ordinary lookup, event-registration and later-register supersession classifier. Publication is not signature, payload, security or native behavior parity.
- [x] Every failure has its exact literal, observation, expected publication and bounded reason in the coverage ledger/review.
- [x] Every candidate removal has untruncated whole-word qualified/bare cached and src/tests scans plus newer-register inspection. Current consumers must remain reachable.
- [x] Historical saved extracts/registers checked: all registers reproduce; three inherited extraction failures remain explicitly recorded without rewriting inputs.
- [x] Portable validator derives counts from retained artifacts and scopes original and integrated historical registers/sweeps to recorded Git revisions. Merged 8.1.0 bounty and 8.1.5 reporting removals carry explicit supersession receipts; later sweeps retain exact gap equality.

## Explicit world-position model

`C_Map.GetMapPosFromWorldPos(continentID, worldPosition, overrideUiMapID?)` converts through the `UiMapAssignment` rows of the client. The [map world-position contract](map-world-position.md) has the rules, the evidence and the gaps.

- [x] Publish a real raw function, parse required numeric coordinates and optional numeric map ID.
- [x] Return a map ID plus a vector exposing x/y/GetXY, or no values.
- [ ] Secret-argument parity remains unproven.

## Proof

- `tests/patch_8_0_1_publication_sweep.rs` — cached publication only.
- `tests/patch_8_0_1_map_coordinates.rs` — conversion on the maps of each client, in both directions.
- [Audit evidence](https://github.com/Osso/wow-ui-sim/tree/183edc381/data/patch-api/evidence/8.0.1-session-2026-10-08) — discovery, scans, receipts, reproduction and validator.
- [Wiki audit](../wiki/investigations/patch-8-0-1-api-audit.md) — final coverage matrix and unresolved contracts.

No shims, vendor patches, agents, full integration suite, push or merge are authorized.
