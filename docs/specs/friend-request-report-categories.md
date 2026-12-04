# Friend request report categories

VERIFIED: Retail and Forever `ReportSystemDocumentation.lua:41–69` declare the major category list and localization key queries. The selected Forever `Blizzard_FriendsFrame/Camelot/FriendsFrame.lua:729–735` and Retail `Mainline/FriendRequestsListTemplates.lua:527–533` use `Enum.ReportType.Friend`.

## What it must do

- [ ] INFERRED: Report Player opens the original report panel for the selected pending requester without removing the request. The major dropdown shows the supplied category order and localizes each category.

## How it works

- [Social contracts](social-contract-glue.md)

## Implementation inventory

- `src/c_api/c_report_system.rs` projects the ordered major categories and global-string keys. The host can replace the categories by report type.

## Tests asserting this spec

- `tests/visible_ui_report.rs::original_friend_report_opens_with_the_selected_sender_and_category`

## Known gaps (current cycle)

- [ ] UNKNOWN: Exact native type-to-category and minor-category masks. The default Friend choices are an INFERRED simulator catalog.

## Out of scope

Submitting a report, selecting a minor category, and server report permissions.
