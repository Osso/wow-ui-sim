# Community tickets and settings

## Contract

- VERIFIED: Retail and Forever `Blizzard_APIDocumentationGenerated/ClubDocumentation.lua` declares `CreateTicket` (157), `DestroyTicket` (227), `DoesCommunityHaveMembersOfTheOppositeFaction` (251), `EditClub` (267), `GetCommunityNameResultText` (484), `GetLastTicketResponse` (591), `GetTickets` (790), `RedeemTicket` (906), `RequestTicket` (951), and `RequestTickets` (962). PTR has the same declarations; this change publishes only on Retail and Forever.
- VERIFIED: `ClubTicketInfo` (1971) and events `CLUB_TICKET_CREATED`, `CLUB_TICKET_RECEIVED`, `CLUB_TICKETS_RECEIVED` (1493–1523) declare the result fields and notification payloads. The original `CommunitiesTicketManagerDialog.lua` (133–162, 252–298, 372–380, 424–439) uses zero for unlimited uses and no expiration, and the creation and list events to refresh the dialog.
- INFERRED: creating a local ticket stores a distinct opaque ID, creator, optional stream, redemption limit and creation/expiration times in microseconds. Requests project active tickets for the specified club. Destruction removes that club's specified ticket. Creation and destruction respect the supplied privileges and existing club restrictions.
- INFERRED: the original hyperlink handler (`CommunitiesHyperlink.lua:7–35`) requests a ticket and reads the last reply keyed by that ticket; a remote offer is a supplied service observation, not an implicit membership. The original invitation frame (`CommunitiesInvitationFrame.lua:166–173`) redeems a selected ticket by ID. Redemption records the outbound request; known active local tickets increment their use count. Remote acceptance and membership remain server observations.
- VERIFIED: `EditClub` declares that nil arguments leave existing values untouched. INFERRED: the local owner can edit name, short name, description, avatar, broadcast and cross-faction setting, with existing name validation and a supplied opposite-faction presence check. The original settings dialog displays the values and enables or disables the cross-faction control (`CommunitiesSettings.lua:94–111,375–385`).
- INFERRED: the settings tooltip consumes the supplied result-to-text mapping. Success has no error text; an unknown mapping has no fabricated text (`CommunitiesSettings.lua:350–369`).

## Scenario controls

INFERRED: the following `A_Admin` controls supply observations rather than native defaults:

- `SetClubTicketPrivileges(clubID, canGet, canCreate, canDestroy)` sets the three independent ticket privileges. Default: no ticket privileges.
- `SetClubTicketOffer(ticketID, errorEnum, showError, [clubID, name, description, clubType, avatarID, broadcast])` supplies a service response for the next request. A successful response requires club information. Unknown remote tickets have no reply until supplied. `GetClubTicketRequests(isRedemption)` returns the observed outbound request IDs in order.
- `SetClubOppositeFactionMembers(clubID, hasOppositeFactionMembers)` supplies the cross-faction membership observation. Default: no observed opposing faction members.
- `SetClubNameResultText(resultEnum, textOrNil)` supplies or removes the localized error string; success is always nil.

UNKNOWN: native ID encoding, clock source and expiration/redeem boundary, ticket eligibility/privilege rules, remote service timing and errors, name-validation localization, faction membership classification, and secrecy/coercion rules.
