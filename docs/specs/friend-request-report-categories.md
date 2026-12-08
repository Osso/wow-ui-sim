# Friend request report categories

VERIFIED: Retail and Forever `ReportSystemDocumentation.lua:41–69` declare the major category list and localization key queries. The selected Forever `Blizzard_FriendsFrame/Camelot/FriendsFrame.lua:729–735` and Retail `Mainline/FriendsFrame.lua:761–766` use `Enum.ReportType.Friend` for the original pending-invite menu.

## What it must do

- [ ] INFERRED: Report Player opens the original report panel for the selected pending requester without removing the request. The major dropdown shows the supplied category order and localizes each category.

## How it works

- [Social contracts](social-contract-glue.md)

## Implementation inventory

- `src/c_api/c_report_system.rs` projects the ordered major categories and global-string keys. The host can replace the categories by report type.

## Tests asserting this spec

- `tests/visible_ui_report.rs::original_friend_report_opens_with_the_selected_sender_and_category`

## Known gaps (current cycle)

- VERIFIED (R88h174, both builds): The default Friend major choices are Inappropriate Name (`3`), then Inappropriate Communication (`0`). The native minor category lists are known for Friend but are outside this rank. Other report-type mappings are UNKNOWN.

## Out of scope

Real report transmission, server permissions and server outcomes are not modeled. Selecting a minor category remains outside the original Friend dropdown fixture.

## Retail report submission

- INFERRED: the original `Blizzard_ReportFrameShared/ReportFrameShared.lua:219-233` supplies report type, major category, minor flags, comment and optional player location. The simulator retains a local submission for the Friend and CraftingOrder routes and emits a synchronous `REPORT_PLAYER_RESULT` with local success. No report leaves the simulator. Native authorization, report validation, response timing and other report-type fields are UNKNOWN.
- VERIFIED: `ReportSystemDocumentation.lua:126-136,159-169` declares `SendReport(ReportInfo, PlayerLocation?)` and the synchronous result event; `ReportSystemConstantsDocumentation.lua:143` declares Success = 0. The shared TOC selects the Lua consumer. Test: `retail_visible_ui_audit6::report_frame_submits_distinct_report_types`.

## Supplied minor category policy

VERIFIED declarations: Retail and Forever `ReportSystemDocumentation.lua:71,87,110`; Retail `Blizzard_ReportFrameShared/Blizzard_ReportFrameShared.toc` loads `ReportFrameShared.lua`, whose `MajorTypeSelected` (155) and `SetupButton` (283) read the policy. INFERRED: `A_Admin.SetReportMinorCategories(reportType, majorCategory, requiresScreenshot, ...)` supplies an ordered list of minor enum flags and a screenshot requirement for that pair. Missing policy has an empty list and no screenshot requirement; native defaults are UNKNOWN. Localization keys are inferred from declared flags and shipped GlobalStrings.

Test: `tests/report_system.rs::original_report_minor_categories_and_screenshot`.
