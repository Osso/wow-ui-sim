# Recruit-A-Friend activity and link requests

Retail and WoW Forever use supplied Recruit-A-Friend activity records and link-generation eligibility. The simulator does not issue a live recruitment URL or grant a reward.

## What it must do

- [ ] INFERRED: `GetRecruitActivityRequirementsText(activityID, acceptanceID)` returns the supplied, ordered display lines for that pair. It returns an empty array for an unknown pair.
- [ ] VERIFIED (Retail 70688, R88h197): `ClaimActivityReward(activityID, acceptanceID)` locally accepts the eligible complete activity even if no submission service exists. Unknown or ineligible activities return false. INFERRED simulator behavior: record the accepted pair without changing the host activity snapshot. The original button updates itself after 0.3 seconds; that is not settlement.
- [ ] INFERRED: `GenerateRecruitmentLink()` accepts a request only when the host permits it and no accepted request is pending. A new host eligibility snapshot clears the pending request; this does not simulate receipt of a link.
- [ ] VERIFIED selection: both `Blizzard_RecruitAFriend.toc:6–8` select `RecruitAFriendFrame.xml:3`, which loads `RecruitAFriendFrame.lua:530,576` and the generation button at Retail line 1586 and Forever line 1587. Both pinned `RecruitAFriendDocumentation.lua:28,61,89` declare the functions.

### Forever reward claim and recruitment refresh

- [ ] **VERIFIED:** Forever `RecruitAFriendDocumentation.lua:45,184` declares the two boolean-returning requests. The original legacy button uses the claim result (`RecruitAFriendFrame.lua:972`). The recruitment button requests a refresh when it opens the dialog (`:1489`).
- [ ] **INFERRED:** `ClaimNextReward(version)` accepts a claim when the supplied version has affordable rewards and no claim is pending. An omitted version selects the last supplied version, as the original frame does for its latest version. `GetRAFInfo().claimInProgress` reflects the accepted request; the request does not grant or consume a reward.
- [ ] **INFERRED:** `RequestUpdatedRecruitmentInfo()` queues one refresh when the host has enabled the RAF system. Clearing the version observations also clears outstanding reward and refresh requests. Native replies and settlement are UNKNOWN.

## How it works

- [Runtime selection](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_recruit_a_friend.rs`: activity state, request eligibility and API projection. Host inputs are `A_Admin.SetRafActivity(acceptanceID, activityID, requirementsJSON, claimable)` and `A_Admin.SetRafLinkGenerationAllowed(allowed)`.

## Tests asserting this spec

- `tests/blizzard_recruit_a_friend_loads.rs`: original activity tooltip, reward click and recruitment button.
- `tests/forever_startup_services.rs`: original legacy claim and recruitment popup.

## Known gaps (current cycle)

- [ ] UNKNOWN: native claim settlement, acceptance-ID validation, and request completion events.

## Out of scope

- Live referral URLs, account changes or entitlement settlement.
