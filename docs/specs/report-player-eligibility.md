# Report player eligibility

Retail `Blizzard_APIDocumentationGenerated/ReportSystemDocumentation.lua:11-22` declares `C_ReportSystem.CanReportPlayer(playerLocation)` returning a Boolean. `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1250-1253` calls it after validating the player location.

## Best-guess basis (best-guess, native UNKNOWN)

Report eligibility is an explicit scenario input, `SimState.report_player_eligible`, initially false. The API returns that value for a table argument and rejects non-tables. It does not infer eligibility from a player, account, or report type. A host can supply true or false for the scenario.

Forever 70707 `ReportSystemDocumentation.lua:11–22` has the same declaration. On Forever, `A_Admin.SetReportPlayerEligibility(bool)` replaces the same simulator scenario input. Native per-player eligibility is unknown.

Mists, Era and Anniversary (`ReportSystemDocumentation.lua:11,39,53,67,82,104,119`) declare the query, the categories and `SendReport` with the same shape; the unit menu and `ReportFrame` use them. `TakeReportScreenshot` and `SetScreenshotPreviewTexture` are not modeled on any client.

## Test

`report_system::report_button_respects_supplied_eligibility` calls the original unit-popup consumer with a valid player location and checks both supplied values and invalid input.

`forever_supplied_queries::report_player_query_reads_supplied_eligibility` reads the two supplied states through a valid PlayerLocation obtained after selected game UI load.

`classic_friends_who::the_unit_menu_reports_a_player` sends a report from the original menu entry and window on the three Classic clients (not run yet).

## Known gaps

Native defaults and argument validation details are unknown. Per-player, account, report-type, evidence and restriction policy are not modeled; the supplied Boolean applies to the whole scenario.
