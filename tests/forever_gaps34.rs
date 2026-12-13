#![cfg(feature = "client-wowforever")]

#[test]
fn forever_addon_profiler_measure_call_forwards_returns_and_benchmark() {
    crate::common::forever_game_env()
        .exec(PROFILER_MEASURE)
        .unwrap();
}

const PROFILER_MEASURE: &str = r##"
    assert(type(C_AddOnProfiler.MeasureCall) == "function")
    assert(type(C_AddOnProfiler.AddMeasuredCallEvent) == "function")
    -- No ongoing measured call: recording is a silent no-op.
    assert(C_AddOnProfiler.AddMeasuredCallEvent("outside") == nil)

    local seen
    local function probe(a, b, c)
        seen = {a, b, c}
        C_AddOnProfiler.AddMeasuredCallEvent("alpha")
        C_AddOnProfiler.AddMeasuredCallEvent("beta")
        return a + b, "kept", nil
    end
    local results, first, second, third = C_AddOnProfiler.MeasureCall(probe, 7, 5, "extra")
    assert(seen[1] == 7 and seen[2] == 5 and seen[3] == "extra")
    assert(first == 12 and second == "kept")
    assert(select("#", C_AddOnProfiler.MeasureCall(probe, 1, 2, 3)) == 4)
    assert(type(results) == "table")
    assert(type(results.elapsedMilliseconds) == "number" and results.elapsedMilliseconds >= 0)
    assert(type(results.elapsedTicks) == "number" and results.elapsedTicks >= 0)
    assert(type(results.allocatedBytes) == "number" and results.allocatedBytes >= 0)
    assert(type(results.deallocatedBytes) == "number" and results.deallocatedBytes >= 0)
    assert(type(results.events) == "table" and #results.events == 2)
    assert(results.events[1].name == "alpha" and results.events[2].name == "beta")
    assert(type(results.events[1].allocatedBytes) == "number")
    assert(type(results.events[1].deallocatedBytes) == "number")
    assert(type(results.events[1].elapsedMilliseconds) == "number")
    assert(type(results.events[1].elapsedTicks) == "number")
    assert(results.elapsedMilliseconds >= results.events[2].elapsedMilliseconds)
    assert(results.elapsedMilliseconds >= results.events[1].elapsedMilliseconds)
    assert(results.events[1].allocatedBytes <= results.allocatedBytes)

    -- A constant-results no-op producer fails the allocation-sensitive case:
    -- allocating inside the measured call moves allocatedBytes past zero.
    local noisy = C_AddOnProfiler.MeasureCall(function()
        local keep
        for i = 1, 64 do keep = {i, tostring(i)} end
        return keep
    end)
    assert(noisy.allocatedBytes > 0)

    -- Event allocation snapshots are live too: a constant-zero per-event
    -- producer fails once allocation precedes the recorded event.
    local noisy_event = C_AddOnProfiler.MeasureCall(function()
        local keep
        for i = 1, 64 do keep = {i, tostring(i)} end
        C_AddOnProfiler.AddMeasuredCallEvent("noisy")
        return keep
    end)
    assert(noisy_event.events[1].allocatedBytes > 0)
    assert(noisy_event.events[1].allocatedBytes <= noisy_event.allocatedBytes)
    assert(noisy_event.elapsedMilliseconds >= noisy_event.events[1].elapsedMilliseconds)

    -- Non-function targets and bad event names error; errors inside the
    -- measured function propagate.
    assert(not pcall(C_AddOnProfiler.MeasureCall, 42))
    assert(not pcall(C_AddOnProfiler.MeasureCall, function()
        C_AddOnProfiler.AddMeasuredCallEvent(42)
    end))
    local ok, err = pcall(C_AddOnProfiler.MeasureCall, function() error("probe failure") end)
    assert(not ok and tostring(err):find("probe failure") ~= nil)

    -- Original consumer: Blizzard_SharedXML/BenchmarkUtil.lua RunBenchmark.
    assert(BenchmarkUtil ~= nil)
    local benchmark = {
        runs = 0,
        OnStart = function() end,
        OnIterationStart = function() end,
        OnIterationFinish = function() end,
        OnFinish = function() end,
        RunIteration = function(self, mark)
            self.runs = self.runs + 1
            if mark then C_AddOnProfiler.AddMeasuredCallEvent("iteration") end
            return self.runs
        end,
    }
    local outcomes = BenchmarkUtil.RunBenchmark(benchmark, 2, true)
    assert(benchmark.runs == 2 and #outcomes == 2)
    assert(outcomes[1].events[1].name == "iteration")
    local summary = BenchmarkUtil.SummarizeResults(outcomes)
    assert(summary.iterationCount == 2)
    assert(type(summary.elapsedMilliseconds) == "table")
    -- BenchmarkUtil.SummarizeResults transposes only the numeric columns
    -- (BenchmarkUtil.lua:52-81); events stay on the per-iteration results.
    assert(summary.events == nil and #outcomes[1].events == 1)
"##;

#[test]
fn forever_inspect_azerite_choices_read_supplied_map() {
    crate::common::forever_game_env()
        .exec(INSPECT_AZERITE)
        .unwrap();
}

const INSPECT_AZERITE: &str = r##"
    assert(type(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices) == "function")
    assert(select("#", C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 16)) == 0)
    A_Admin.SetInspectedAzeritePowers("player", 16, {11, 22})
    A_Admin.SetInspectedAzeritePowers("player", 5, {33})
    assert(select("#", C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("target", 16)) == 0)
    assert(select("#", C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 99)) == 0)
    local main = C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 16)
    assert(type(main) == "table" and #main == 2 and main[1] == 11 and main[2] == 22)
    local chest = C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices("player", 5)
    assert(type(chest) == "table" and #chest == 1 and chest[1] == 33)
    -- Original consumer (InspectPaperDollFrame.lua:213-225) reads the choices
    -- only for an empowered item and passes them to the empowered-item UI.
    -- Load-on-demand InspectUI is not loaded in this bare game env, so the
    -- handler global is absent; the supplied-map contract above is the
    -- producer surface the consumer calls.
    assert(not pcall(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices, "player"))
    assert(not pcall(C_PaperDollInfo.GetInspectAzeriteItemEmpoweredChoices, 16, 16))
"##;

#[test]
fn forever_inspect_transmog_list_reads_selected_guid() {
    crate::common::forever_game_env()
        .exec(INSPECT_TRANSMOG)
        .unwrap();
}

const INSPECT_TRANSMOG: &str = r##"
    assert(type(C_TransmogCollection.GetInspectItemTransmogInfoList) == "function")
    A_Admin.SetManualClock(100)
    local empty = C_TransmogCollection.GetInspectItemTransmogInfoList()
    assert(empty == nil)
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1, "Audit One", 2, 80)
    A_Admin.SetPartyMember(2, "Audit Two", 8, 80)
    for i, unit in ipairs({"party1", "party2"}) do
        local guid = UnitGUID(unit)
        assert(guid ~= nil)
        A_Admin.SetInspectTransmog(guid, {
            {appearanceID = i * 100, secondaryAppearanceID = 0, illusionID = 0},
            {appearanceID = i * 100 + 1, secondaryAppearanceID = 3, illusionID = 7},
        })
        InspectUnit(unit)
        A_Admin.FireEvent("INSPECT_READY", guid)
        A_Admin.AdvanceTime(0.3)
        assert(InspectFrame ~= nil and InspectFrame:IsVisible())
        local list = C_TransmogCollection.GetInspectItemTransmogInfoList()
        assert(type(list) == "table" and #list == 2)
        assert(list[1].appearanceID == i * 100 and list[1].secondaryAppearanceID == 0)
        assert(list[2].appearanceID == i * 100 + 1 and list[2].illusionID == 7)
        ClearInspectPlayer()
        A_Admin.AdvanceTime(0.3)
        assert(select("#", C_TransmogCollection.GetInspectItemTransmogInfoList()) == 0)
        HideUIPanel(InspectFrame)
    end
"##;

#[test]
fn forever_secret_restrictions_read_build_policy() {
    crate::common::forever_game_env()
        .exec(SECRET_RESTRICTIONS)
        .unwrap();
}

const SECRET_RESTRICTIONS: &str = r##"
    assert(type(C_Secrets.HasSecretRestrictions) == "function")
    assert(C_Secrets.HasSecretRestrictions() == true)
    assert(not issecretvalue(C_Secrets.HasSecretRestrictions()))
    assert(select("#", C_Secrets.HasSecretRestrictions()) == 1)
    -- Original consumer: Shared/UnitFrameUtil secret-wraps arena spec info
    -- only while the build reports secret restrictions.
    assert(UnitFrameUtil ~= nil)
"##;
