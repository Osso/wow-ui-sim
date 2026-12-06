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

Submitting a report, selecting a minor category, and server report permissions.

## Supplied minor category policy

VERIFIED declarations: Retail and Forever `ReportSystemDocumentation.lua:71,87,110`; Retail `Blizzard_ReportFrameShared/Blizzard_ReportFrameShared.toc` loads `ReportFrameShared.lua`, whose `MajorTypeSelected` (155) and `SetupButton` (283) read the policy. INFERRED: `A_Admin.SetReportMinorCategories(reportType, majorCategory, requiresScreenshot, ...)` supplies an ordered list of minor enum flags and a screenshot requirement for that pair. Missing policy has an empty list and no screenshot requirement; native defaults are UNKNOWN. Localization keys are inferred from declared flags and shipped GlobalStrings.

Test: `tests/report_system.rs::original_report_minor_categories_and_screenshot`.
