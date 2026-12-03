# Premade group applicant viewer

The Retail group finder reads the applicants for the active listing, their members, and their ratings, and can assign roles and act on invitations. Forever publishes the documented applicant metadata and rating queries, without the undeclared Mainline controls.

## What it must do

- [x] VERIFIED (R88h158): Return no applicant array without a listing manager. With a manager, return applicant IDs in supplied order, excluding rows with zero display order unless the optional argument is truthy. `GetNumApplicants` uses the same filter and reports total and primary-applied records.
- [x] VERIFIED (R88h158 and pinned declaration): Publish `LfgApplicantData` by identity with status, pending status, new flag, member count, display order and comment. Missing IDs yield no result.
- [x] VERIFIED (R88h158): Member indices are one-based. Publish the 17 positional member values with absent identity, `NONE` unassigned role, numeric dungeon score/race/spec and supplied statistics. A missing member returns zero results; a present member without statistics returns an empty table. Ratings follow documented activity/member identity.
- [x] VERIFIED (R88h158): Count the members of rows with primary or pending status `invited` exactly once. INFERRED: the separate pending count reports waiting applied members, excluding outstanding invitations and pending actions (the auto-accept UI adds the two counts); native pending-count semantics remain unknown.
- [x] VERIFIED (R88h158): Remove only non-applied, non-invited rows. Refresh retains applied and invited rows, clears `isNew`, and removes all other rows. INFERRED: list notifications use the documented list-update event.
- [x] INFERRED (R88h158): Invite and decline submit pending transitions; the host snapshot supplies the acknowledged primary status. Available role changes update the selected member. Transition and event timing remain unknown.
- [ ] INFERRED: `A_Admin.SetLfgApplicants(json)` replaces the server snapshot. The existing aggregate count setter supersedes the snapshot when explicitly used; removing an active listing clears its applicant snapshot.

## Evidence

VERIFIED declarations in pinned Retail and Forever `Blizzard_APIDocumentationGenerated/LFGListInfoDocumentation.lua:211,228,246,263,705,716,895,1020`; the Mainline controls omitted from generated documentation have the original runtime-selected call sites in `Blizzard_GroupFinder/Mainline/LFGList.lua:295,1635,1660,1842,1863,1913,1923,2036,2087,2174,2189,2213-2216,2315` and `LFGList.xml:225,243,345-364`. Retail `Blizzard_GroupFinder_Mainline.toc:6-7,18-19` selects those files. R88h158 (Retail 12.1.5.70688 native; pinned UI 70783) verifies the read semantics, count filter, status strings, removal restrictions, and refresh; pending-count semantics, invite/decline acknowledgement, event bindings/timing and role mutation timing remain INFERRED.

## How it works

- [Group finder state](../specs/lfg-search-results.md)

## Implementation inventory

- `src/c_api/c_lfg_list_applicants.rs`: applicant snapshot, projections, transitions, counts and notification.
- `src/c_api/c_lfg_list_search.rs`: shared rating projections.

## Tests asserting this spec

- `tests/lfg_listing_requirements.rs`: original applicant row actions and distinct metadata, and Forever’s documented reads.

## Known gaps (current cycle)

- [ ] Verify native event timing, pending semantics, exact legacy returns and permissions (R88h158).

## Out of scope

Remote matchmaking services, actual joining of remote players, and native privilege policy not evidenced by the shipped consumer.
