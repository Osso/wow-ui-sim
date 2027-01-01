# Performance and download observations

Both pinned clients declare `GetFrameCPUUsage` (`PerformanceDocumentation.lua:50`), `GetDownloadedPercentage` (`StreamingDocumentation.lua:28`), `GetMovieDownloadProgress` (`MovieDocumentation.lua:20`) and `GetProtocolTypes` (`ConnectionDocumentation.lua:51`). The selected `Blizzard_PerformanceBar/PerformanceBar.lua:27–41` aggregates movie records by its original movie sequences.

## What it must do

- [ ] `A_Admin.SetMovieDownloadProgress(movieID, inProgress, downloaded, total)` supplies a per-movie observation. IDs are positive integral; sizes are exact nonnegative integers; downloaded cannot exceed total, and an active transfer requires nonzero total. Missing records give false, 0, 0. The original sequence consumer aggregates the distinct records.
- [x] VERIFIED (R88h309, Retail 70688 and Forever 70707): `IsMovieLocal` (also on Mists, Era and Anniversary, which have the same functions) returns false without a movie record and otherwise queries the record's file ID. The simulator uses `PerformanceInputs.movie_file_ids` and `local_movie_files`, not downloaded bytes. Two movie records can share one file.
- [x] VERIFIED (R88h309): `IsMoviePlayable` queries the movie ID directly on both builds. The simulator uses `playable_movies` independently of file presence. Native readiness criteria are UNKNOWN. The original Glue menu distinguishes a playable partial download from one that still waits for more data. `PreloadMovie` starts a known incomplete transfer and `CancelPreloadingMovie` pauses the selected transfer without changing downloaded bytes. Both update the observation that `GetMovieDownloadProgress` reads; neither performs network I/O. `MovieDocumentation.lua:10,52,82` verifies the API shapes. Native thresholds, timing, and byte retention are UNKNOWN.
- [ ] `A_Admin.SetDownloadedPercentage(fraction)` accepts a finite value from 0 through 1. The unsupplied simulator remains fully cached (1, the existing stock scenario); native initial percentage is not inferred.
- [ ] Forever's `GetAvailableBandwidth()` returns numeric zero independently of `GetNetStats()`. **VERIFIED (R88h211, Forever 70707):** the native value producer returns `0.0` without sampling inputs. `StreamingDocumentation.lua:10–16` declares the numeric result; `Blizzard_PerformanceBar/PerformanceBar.lua:94–98` formats it as Mbps. The simulator does not supply an artificial streamer rate. Native Lua-visible results on other paths are UNKNOWN.
- [ ] Retail and Forever expose host-supplied file-streaming and background-loading status from `PerformanceInputs`, defaulting to zero for the existing fully cached scenario. INFERRED: the statuses are independent observations, not a host download service. Both pins declare the numeric queries in `StreamingDocumentation.lua:19,37`. The selected `Blizzard_MicroMenu/Mainline/MainMenuBarMicroButtons.lua` (Retail:1795–1825; Forever:1985–2015) uses file status first, then nonzero background status when file status is zero. Test the original button with idle, file download, background download, and overlapping input.
- [ ] `A_Admin.SetFrameCPUUsage(frame, includeChildren, callTime, callCount)` supplies explicit observations for an actual frame and scope. Time is finite/nonnegative; count is an exact nonnegative integer. Unobserved keys remain 0, 0, and omission of includeChildren in the query means false.
- [ ] `A_Admin.SetPerformanceProtocolTypes(home, world)` supplies two codes (0 unknown, 1 TCP, 2 UDP). Unsupplied values are both 0, a simulator absence policy supported by the original consumer; native Forever initial values are unknown.
- [ ] `GetNetIpTypes` uses an independent endpoint snapshot (`A_Admin.SetPerformanceIpTypes(home, world)`). Both pins declare stride results in `ConnectionDocumentation.lua:31`; the selected `Blizzard_PerformanceBar/PerformanceBar.lua:69–77` displays home then world, 1 for IPv4 and 2 for IPv6. **INFERRED (R88h146):** A supplied pair retains both positions (0 displays unknown); no supplied snapshot emits zero values. Native missing-endpoint arity is unknown. The simulator does not inspect or negotiate a host network connection.
- [ ] **INFERRED (Retail, visible UI audit 8 rank 10):** `C_AddOnProfiler` compares addon and application work over the same wall-time samples. Idle samples count as zero addon time. When a measured callback runs within another measured callback, its time counts only once. The overall peak is the largest aggregate within one sample, not the sum of unrelated per-addon peaks. The stock `Blizzard_PerformanceBar/PerformanceBar.lua:126–136` uses `AddonList.lua:725–735` to display the ratios without a cap. Native clock and attribution policy remain unknown.
- [ ] Forever publishes the declared profiling cardinalities already used by Retail (event/function two numbers, script one number). Native timing and attribution are not inferred.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/performance_observations.rs` — host download/frame observations and legacy global queries.
- `crates/sim-base/src/lua_api/performance_inputs.rs` — corresponding state.
- `src/c_api/c_cinematic_list.rs` — host-supplied Glue menu entries.
- `src/c_api/performance_bar.rs` — protocol observations shared by Retail and Forever.

## Tests asserting this spec

- `tests/api_gaps_47_consumers.rs` — original Game Menu tooltip distinguishes endpoint families and shows no CPU share before sampling, then positive shares bounded by measured application work.
- `tests/net_stats.rs` — original selected movie sequence utility and distinct live inputs.
- `tests/api_gaps_76.rs` — original Glue cinematic buttons.
- `tests/workaround_consumer_models.rs` — original Forever bandwidth tooltip row with two download observations and the same game traffic.

## Known gaps (current cycle)

- [ ] Native asset streaming, exact frame contribution rules, and network protocol negotiation.

## Out of scope

- Host network downloads, native profiler timing, or system changes.
