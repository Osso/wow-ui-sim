# Performance metrics

Retail and WoW Forever expose simulator inputs for the legacy performance globals used by Blizzard UI. These are supplied scenario values, not live measurements.

## SetFramerate(fps)

Supplies the already-smoothed number returned by `GetFramerate()`. **INFERRED (R88fg, native evidence pending):** when no value is supplied, the simulator returns the retired shim default of `60` FPS on both Retail and WoW Forever. R88fg verifies the averaging sample counts, not the omitted-value default.

```lua
A_Admin.SetFramerate(47.5)
```

## SetAddOnUsage(name, memoryKB, cpuMilliseconds)

Supplies per-addon memory and CPU values. **INFERRED (R88fg, native evidence pending):** memory is in KB, CPU is in milliseconds, and each Update function publishes a snapshot of the supplied values. **R88fg VERIFIED:** `GetAddOnMemoryUsage` reads stored per-addon values rather than measuring live; `GetAddOnCPUUsage` returns `0` when an addon has no record; both Update functions return no values. `ResetCPUUsage()` clears the supplied and published per-addon CPU values.

```lua
A_Admin.SetAddOnUsage("MyAddon", 240, 7.5) -- errors if MyAddon is not registered
UpdateAddOnMemoryUsage()
UpdateAddOnCPUUsage()
print(GetAddOnMemoryUsage("MyAddon"), GetAddOnCPUUsage("MyAddon"))
```

## SetProfilingSnapshot(eventTime, eventCount, functionTime, functionCount, scriptUsage)

Forever only. Replaces the five nonnegative finite values returned by `GetEventCPUUsage()`, `GetFunctionCPUUsage()` and `GetScriptCPUUsage()`. The default snapshot is zero. This does not measure CPU time or attribute it to a caller. The supplied snapshot is the same model as Retail; native units and attribution remain unverified.

The sample units and snapshot publication behavior are **INFERRED (R88fg, native evidence pending)**.

## Frame and download observations

- `A_Admin.SetFrameCPUUsage(frame, includeChildren, callTime, callCount)` stores an explicit per-frame/scope observation. **R88fg VERIFIED:** `GetFrameCPUUsage` returns time then count; the native attribution process is unknown.
- `A_Admin.SetDownloadedPercentage(fraction)` sets a fraction from 0 to 1, default 1 for the fully cached simulator scenario.
- `A_Admin.SetMovieDownloadProgress(movieID, inProgress, downloaded, total)` stores a transfer observation for `GetMovieDownloadProgress()` and the performance bar's movie sequence totals. Without an observation, `GetMovieDownloadProgress()` returns `false, 0, 0`. A complete transfer does not create a movie-to-file record, mark a file as local, or set playback readiness. `IsMovieLocal()` checks the file ID in a separate movie record. `IsMoviePlayable()` checks readiness by movie ID, independently of file presence.
- `A_Admin.SetPerformanceProtocolTypes(home, world)` stores endpoint codes 0, 1 or 2. No input gives 0, 0.

See [performance and download observations](../specs/performance-download-observations.md) for validation and native-evidence limits.
