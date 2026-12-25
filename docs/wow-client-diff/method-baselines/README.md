# Configuration-specific method baselines

Byte-for-byte copies of reviewed `complete-diff_methods_{extra,missing}.txt` files from comparison evidence (removed evidence tree; recover with `git show c011c1d95:data/patch-api/evidence/narrow-repairs-2026-10-09/integrated/method-profile-comparisons/`), under the corresponding source `<profile>/` directory. Counts are diff rows relative to the frozen native inventory whose epoch, build, and product are unknown; these are not normative native oracles or historical Retail fixtures.

| Profile | Actual epoch | Forbidden | OnUpdate | Extra rows | Missing rows |
|---|---|---:|---:|---:|---:|
| retail | retail-12-1-5 | 1 | 1 | 12413 | 33 |
| ptr | retail-12-1-5 | 1 | 1 | 12412 | 33 |
| wrath | no-retail-epoch | 0 | 0 | 11908 | 43 |
| mists | no-retail-epoch | 0 | 0 | 11501 | 38 |
| era | no-retail-epoch | 0 | 0 | 11495 | 38 |
| anniversary | no-retail-epoch | 0 | 0 | 11495 | 38 |
| wowforever | no-retail-epoch | 1 | 1 | 11825 | 38 |

Layout: `<profile>/<actual-epoch>/forbidden-<0or1>-on-update-<0or1>/diff_methods_{extra,missing}.txt`.

PROVENANCE: Retail 12.1.5 baseline generated twice on 2026-11-03 from build `fef520c5b` with `integration method_diff_coverage::refresh_method_diff_files --exact --ignored --nocapture`. Both runs were byte-identical. Against the root Retail 12.1.0 baseline, the extra set adds 32 rounding rows and `MessageFrame:RemoveMessagesByAccessID`; the missing set is unchanged. Rounding is declared by pinned `Blizzard_APIDocumentationGenerated/SimpleScriptRegionAPIDocumentation.lua:202,653`. The message method remains on MessageFrame by the tested simulator contract; the frozen discovery is not a native oracle.

Classic clients, 2026-12-25: a new row was added only where wowless `uiobjects.yaml` of the client's product names the method for that type (Mists 26, Era 20, Anniversary 20). The other new rows of Mists, Era and Anniversary stay out, so their extra-methods test fails. Named cause: one base method table for all types gives a method to types that do not have it natively. Another cause, 3 rows per client: `MessageFrame:RemoveMessagesByAccessID`, `Texture:GetFileWidth` and `Texture:GetFileHeight` are not in the wowless lists. They are not native on Mists 5.5.4.70631 and Retail 12.1.5.70688 (VERIFIED, clean-room answer 246); Era and Anniversary are UNKNOWN. Wrath has no native list: its 449 new extra rows and 5 new missing `MessageFrame` rows are simulator results.

Configuration-specific selection follows the user-approved policy; these files retain reviewed simulator comparison results, not native catalogs. Selection is for the current explicit configuration, not automatic execution of the full matrix. The root [extra](../diff_methods_extra.txt) and [missing](../diff_methods_missing.txt) files retain the Retail 12.1.0 baseline. Frozen WowDiscovery remains unchanged.
