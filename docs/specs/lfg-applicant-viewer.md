# Premade group applicant viewer

The Retail group finder reads the applicants for the active listing, their members, and their ratings, and can assign roles and act on invitations. Forever publishes the documented applicant metadata and rating queries, without the undeclared Mainline controls.

## What it must do

- [ ] Return the supplied applicant IDs and `LfgApplicantData` by identity; missing IDs return no result. Preserve comment, new flag, display order, status, pending status and member count.
- [ ] Publish the original Mainline member tuple in the order consumed by the applicant row and display the correct name, role, item level and rating. Return the supplied statistic map and best dungeon/PvP ratings by member and activity, not a fabricated score.
- [ ] INFERRED (R88h158): count invited members and members with a pending invitation separately; a waiting application alone does not reserve a seat.
- [ ] INFERRED (R88h158): clicking invite or decline changes the selected applied row, emits the applicant-update event after the change, and preserves unrelated applicants. Acknowledging a row removes it and emits the list-update event. Refresh publishes the current list; changing an available role updates the chosen member only.
- [ ] INFERRED: `A_Admin.SetLfgApplicants(json)` replaces the server snapshot. The existing aggregate count setter supersedes the snapshot when explicitly used; removing an active listing clears its applicant snapshot.

## Evidence

VERIFIED declarations in pinned Retail and Forever `Blizzard_APIDocumentationGenerated/LFGListInfoDocumentation.lua:211,228,246,263,705,716,895,1020`; the Mainline controls omitted from generated documentation have the original runtime-selected call sites in `Blizzard_GroupFinder/Mainline/LFGList.lua:295,1635,1660,1842,1863,1913,1923,2036,2087,2174,2189,2213-2216,2315` and `LFGList.xml:225,243,345-364`. Retail `Blizzard_GroupFinder_Mainline.toc:6-7,18-19` selects those files. Exact timing, transition restrictions, statistic absence, and legacy tuple semantics are INFERRED pending R88h158.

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
