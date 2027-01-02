# LFG search results

## Contract

- Search snapshots result membership from the current premade listing catalog and schedules the existing deferred results event.
- Result queries and application submission use that membership. Fields for existing results reflect current listing data; changing a result fires `LFG_LIST_SEARCH_RESULT_UPDATED(resultID)`.
- [ ] A changed member count changes the role counts too. INFERRED: a group of five gets its missing tank and healer first, then damage dealers; damage dealers leave first.
- [ ] The members of a listing are the one source of `numMembers`, the role counts, the class counts and `GetSearchResultPlayerInfo`. The first example member is the leader and has the leader name; the other example members have no name. The classes, specializations and levels of example members are invented.
- [ ] `GetSearchResultMemberCounts` has a number for each class of the client, 0 included, in the result and in `classesByRole` for `TANK`, `HEALER` and `DAMAGER`. VERIFIED consumer: the stock row reads these values without a nil check (Retail `Mainline/LFGList.lua:3815–3985`).
- [ ] The Retail example activities have the `DisplayType` of their category: dungeons RoleEnumerate, arenas ClassEnumerate, others RoleCount. VERIFIED: `GroupFinderActivity` 12.1.5.70783 has one value for each category that these examples use. The example activity IDs are not all in that table.
- [ ] The simulated server delists a listing with `numMembers >= maxMembers`. INFERRED from the client texts `LFG_LIST_APP_DECLINED_FULL_MESSAGE` and `LFG_LIST_ENTRY_EXPIRED_TOO_MANY_PLAYERS`. The client does not compare the counts (VERIFIED on Retail, clean room answer 580).
- [ ] `ApplyToGroup` needs a cached result without an application status. VERIFIED on Retail (580): it does not test the member count or the delisted state; it writes the pending status `applied` and fires `LFG_LIST_SEARCH_RESULT_UPDATED(resultID)`.
- [ ] The simulated server answers in the same call: `applied`, or for a full or delisted listing `declined_full` or `declined_delisted` (INFERRED). A listing that becomes full or delisted declines an open application in the same way.
- [ ] An answer stores the status and clears the pending status, then fires `LFG_LIST_SEARCH_RESULT_UPDATED(resultID)` and `LFG_LIST_APPLICATION_STATUS_UPDATED(resultID, newStatus, oldStatus, groupName)`. Without a change of the status there is no status event. A declined application stays in `GetApplications`. VERIFIED on Retail (580).
- A delisted result remains in the set with `isDelisted=true` and emits the update event. New listings do not enter the set until Search.
- Supplied defeated encounter names are read live for members of the result set. No encounters returns nil.
- [ ] On PTR and Forever, `CreateListing` and `UpdateListing` take `voiceMode` (`Enum.LFGEntryVoiceMode`, None when absent) and reject a value outside 0 to 3. `GetActiveEntryInfo` and `GetSearchResultInfo` always return it (VERIFIED declaration: `LFGListInfoDocumentation.lua`, not nilable). INFERRED: a search result with a voice text is Custom, else None. Other clients have no such field.
- Clearing results empties the set and cancels pending search deliveries without deleting the catalog.
- **INFERRED (R88h147):** On Retail and Forever, `ClearApplicationTextFields` clears the registered application note without changing the group listing draft or submitted applications. The original Retail dialog calls it when the activity changes, not when it reopens for the same activity. Both pinned profiles declare it at `LFGListInfoDocumentation.lua:50`; Retail `LFGList.lua:3585–3594` and `LFGList.xml:1988` establish the consumer and note reference.
- **VERIFIED (declaration):** `InstanceLeaverInfoDocumentation.lua:11–17` defines `IsPlayerLeaver` as the player's repeated Mythic+ abandonment flag on Retail and Forever. **INFERRED:** The simulator uses supplied status and does not infer the flag from current group or queue state. Retail `LFGList.lua:2963–2989` uses it to display the badge on a Mythic+ result.
- SetSearchToActivity and SetSearchToQuestID replace the pending search-text filter. Search applies it to listing activity IDs or supplied quest IDs. INFERRED (Retail): `SetSearchToScenarioID` similarly selects supplied scenario IDs. VERIFIED (R88h188, Retail 70688): a resolved scenario name is written into the registered search box, and a failed lookup skips the write. `GetSearchResultFriends` returns nothing on result lookup miss, otherwise three ordered arrays of supplied visible names, skipping empty names. INFERRED: corresponding counts derive from emitted arrays. ClearSearchTextFields clears the pending filter; it does not itself clear results.

- The stock browse and search windows can sort two or more group results on all clients. The role counts include numeric `TANK_REMAINING`, `HEALER_REMAINING`, and `DAMAGER_REMAINING` values bounded by the activity's unfilled capacity. Five-player dungeon groups use the original UI's 1 tank, 1 healer and 3 damager expectations. Other activities use open capacity for each role; this is simulator policy, not a server rule.

- **INFERRED:** On Retail, `GetSearchResultPlayerInfo` reads the one-based roster member of a current search result, or returns nothing when absent. Pinned `LFGListInfoDocumentation.lua:428–443` declares the return; `Mainline/LFGList.lua:4493–4527` renders individual roles and specializations for class- or role-enumerated activities.

- **INFERRED:** Retail saves selections for available Group Finder languages in the current session. Rebuilding the menu shows those selections and still lets the player turn optional choices off. The base locale remains selected. `Mainline/LFGList.lua:2704–2724` consumes this API; the pinned generated documentation has no declaration. Persistence beyond the current session is UNKNOWN.

## Best-guess basis

**Best-guess, native UNKNOWN.** The pinned GroupFinder consumer calls ClearSearchResults and Search at Retail `Mainline/LFGList.lua:2778,2817`, PTR and Forever `Mainline/LFGList.lua:2765,2804`, and Mists, Era and Anniversary `Classic/LFGList.lua:2090,2125`. Retail `LFGList.lua:215,2395–2410` registers and handles individual result updates; `:2845–2862` deselects a delisted listing. Retail `LFGListInfoDocumentation.lua:965–983` declares `isDelisted` on `LfgSearchResultData`. Era and Anniversary's Vanilla TOCs do not select the Classic LFGList file; publication on those profiles is explicitly requested despite that limitation. No generated declaration for ClearSearchResults was identified. Retail/PTR/Forever `LFGListInfoDocumentation.lua:58,603–622` and Mists/Era/Anniversary `:42,462–480` declare ClearSearchTextFields, SetSearchToActivity and SetSearchToQuestID. Retail `LFGList.lua:2778–2779,3032,3087` uses these controls. Result membership, update delivery, delisting retention, search-filter matching and cancellation timing are inferred; native behavior is unverified.

Forever 70707 `Blizzard_GroupFinder_VanillaStyle/Blizzard_LFGVanilla_Browse.lua:27–29,1326–1334,1420–1450` gives the five-player expectations and compares numeric remaining counts when it sorts groups. The remaining-count formula is **INFERRED**, not a measured native return. `tests/forever_audit5_consumers.rs` supplies two groups in the original browse, drives its deferred search, and checks the visible rows and presentation.

Retail GroupFinder `Mainline/LFGList.lua:4536–4541` consumes a nil or array of defeated encounter names. Without a cached listing or a defeated boss, `GetSearchResultEncounterInfo` returns no value (**VERIFIED**, Retail 12.1.5.70688, clean room answer 656; **INFERRED** on the other clients).

## Quest group activity and advertisement requests

- VERIFIED: original Retail `Blizzard_GroupFinder/Mainline/LFGList.lua:526–550,4565–4601` reads quest activity before opening its search. `:4241–4243` submits the advertisement report. Retail and Forever `LFGListInfoDocumentation.lua:537` declare the report operation.
- INFERRED: host-supplied quest activities associate an ID with an existing catalog activity independently from the group creation capability. Missing association returns nil.
- INFERRED: reporting a currently supplied search result records its identity, without removing the listing or implying that moderation accepted the request.
- UNKNOWN: native quest mappings, report acknowledgement, restrictions and deduplication.

- VERIFIED consumer calls: Retail `Blizzard_GroupFinder/Mainline/LFGList.lua:576,3535,3796,3802` and `LFGListInfoDocumentation.lua:623` (scenario search declaration). VERIFIED (R88h188, Retail 70688): accepting or declining an invited application with no pending choice writes `inviteaccepted` or `invitedeclined` before `LFG_LIST_SEARCH_RESULT_UPDATED`, without changing main status. `LFG_LIST_APPLICATION_STATUS_UPDATED` is conditional in the native client, not an unconditional click event. Server settlement and validation are UNKNOWN.

## Retail Group Finder language selection (R88h216)

- VERIFIED: `Blizzard_GroupFinder/Mainline/LFGList.lua:2704–2725` enumerates available languages in result order; mandatory languages are independent of saved selections.
- VERIFIED: ordinary Locale lookup filters by the supplied flavor and preserves provider order and duplicates. Without a provider it returns an empty array. `data/blizzard/lfg_locale_retail_70688.rs` records the 13 verified base-file rows. UNKNOWN: selected flavor and actual hotfixed provider rows.
- VERIFIED: with a setting present, save replaces the selected mask and returns true. False and omitted values clear selection; the lane contract also treats non-boolean values as clear. UNKNOWN: restart persistence and complete candidate-bit enumeration.
- INFERRED: the simulator uses known base-file and supplied provider locale codes for the selection mask; default-language policy remains separate and unchanged.
- Tests: `tests/api_gaps_78_consumers.rs`.
