use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn test_set_shown_boolean_transitions_update_frame_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", nil, UIParent)
        frame:Hide()
        assert(not frame:IsShown(), "frame must start hidden")
        frame:SetShown(true)
        assert(frame:IsShown(), "SetShown(true) must show the frame")
        frame:SetShown(false)
        assert(not frame:IsShown(), "SetShown(false) must hide the frame")
        "#,
    )
    .expect("SetShown boolean transitions update frame state");
}

#[test]
fn test_cross_frame_show_recursion_does_not_overflow() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local a = CreateFrame("Frame", "RecurseA", UIParent)
        local b = CreateFrame("Frame", "RecurseB", UIParent)
        a:Hide()
        b:Hide()
        a:SetScript("OnShow", function() b:Show() end)
        b:SetScript("OnShow", function() a:Show() end)
        a:Show()
        "#,
    )
    .unwrap();
}

#[test]
fn test_onshow_hide_preserves_handler_selected_hidden_state() {
    let env = WowLuaEnv::new().unwrap();
    let (log, is_shown, is_visible): (String, bool, bool) = env
        .eval(
            r#"
            local log = {}
            local f = CreateFrame("Frame", "OneWayVisibilityFrame", UIParent)
            f:Hide()
            f:SetScript("OnShow", function(self)
                table.insert(log, self:IsVisible() and "show-visible" or "show-hidden")
                self:Hide()
                table.insert(log, self:IsVisible() and "after-visible" or "after-hidden")
            end)
            f:SetScript("OnHide", function(self)
                table.insert(log, self:IsVisible() and "hide-visible" or "hide-hidden")
            end)

            f:Show()
            return table.concat(log, ","), f:IsShown(), f:IsVisible()
        "#,
        )
        .unwrap();

    assert_eq!(log, "show-visible,after-hidden,hide-hidden");
    assert!(!is_shown, "OnShow-selected hidden state must persist");
    assert!(!is_visible, "hidden frame must not remain visible");
}

/// Clean-room answer 476, Q2: the state still changes after the last batch.
#[test]
fn test_cross_frame_show_chain_stops_after_twelve_batches() {
    let env = WowLuaEnv::new().unwrap();
    let (fired, last_shown, next_shown): (i32, bool, bool) = env
        .eval(
            r#"
            local frames = {}
            local fired = 0
            for i = 1, 14 do
                frames[i] = CreateFrame("Frame", "ChainFrame" .. i, UIParent)
                frames[i]:Hide()
                frames[i]:SetScript("OnShow", function()
                    fired = fired + 1
                    if frames[i + 1] then
                        frames[i + 1]:Show()
                    end
                end)
            end

            frames[1]:Show()
            return fired, frames[13]:IsShown(), frames[14]:IsShown()
        "#,
        )
        .unwrap();

    assert_eq!(fired, 12);
    assert!(last_shown, "the frame without a batch keeps its new state");
    assert!(!next_shown);
}

#[test]
fn test_onshow_onhide_mutual_recursion_terminates_with_reference_order() {
    let env = WowLuaEnv::new().unwrap();
    let log: String = env
        .eval(
            r#"
            local log = {}
            local f = CreateFrame("Frame", "MutualVisibilityFrame", UIParent)
            f:SetScript("OnShow", function(self)
                table.insert(log, self:IsVisible() and "A" or "a")
                self:Hide()
                table.insert(log, self:IsVisible() and "B" or "b")
            end)
            f:SetScript("OnHide", function(self)
                table.insert(log, self:IsVisible() and "C" or "c")
                self:Show()
                table.insert(log, self:IsVisible() and "D" or "d")
            end)

            f:Hide()
            return table.concat(log)
        "#,
        )
        .unwrap();

    assert_eq!(
        log,
        "cDAb".repeat(6),
        "OnShow/OnHide mutual recursion should unwind iteratively with wowless/master ordering"
    );
}

#[test]
fn test_child_onshow_fires_when_parent_becomes_visible() {
    let env = WowLuaEnv::new().unwrap();
    let fired: i32 = env
        .eval(
            r#"
            local parent = CreateFrame("Frame", "ChildOnShowParent", UIParent)
            local child = CreateFrame("Frame", "ChildOnShowChild", parent)
            parent:Hide()
            child:Hide()

            local fired = 0
            child:SetScript("OnShow", function()
                fired = fired + 1
            end)

            child:Show()
            parent:Show()
            return fired
        "#,
        )
        .unwrap();
    assert_eq!(
        fired, 1,
        "child OnShow should fire when a hidden parent becomes visible"
    );
}

#[test]
fn test_child_onhide_fires_when_parent_becomes_hidden() {
    let env = WowLuaEnv::new().unwrap();
    let fired: i32 = env
        .eval(
            r#"
            local parent = CreateFrame("Frame", "ChildOnHideParent", UIParent)
            local child = CreateFrame("Frame", "ChildOnHideChild", parent)

            local fired = 0
            child:SetScript("OnHide", function()
                fired = fired + 1
            end)

            parent:Hide()
            return fired
        "#,
        )
        .unwrap();
    assert_eq!(
        fired, 1,
        "child OnHide should fire when a visible parent becomes hidden"
    );
}

const VISIBILITY_BINDINGS_XML: &str = r#"
    <Ui>
        <Frame name="VisibilityPrecall" intrinsic="true">
            <Scripts>
                <OnShow intrinsicOrder="precall">VisibilityBindingProbe(self, 'show', 'pre')</OnShow>
                <OnHide intrinsicOrder="precall">VisibilityBindingProbe(self, 'hide', 'pre')</OnHide>
            </Scripts>
        </Frame>
        <Frame name="VisibilityPostcall" virtual="true">
            <Scripts>
                <OnShow intrinsicOrder="postcall">VisibilityBindingProbe(self, 'show', 'post')</OnShow>
                <OnHide intrinsicOrder="postcall">VisibilityBindingProbe(self, 'hide', 'post')</OnHide>
            </Scripts>
        </Frame>
    </Ui>
"#;

fn visibility_binding_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec("VisibilityBindingProbe = function() end").unwrap();
    let root = tempfile::tempdir().unwrap();
    let toc = root.path().join("VisibilityBindings.toc");
    std::fs::write(&toc, "## Title: Visibility bindings\nBindings.xml\n").unwrap();
    std::fs::write(root.path().join("Bindings.xml"), VISIBILITY_BINDINGS_XML).unwrap();
    let loaded = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env.exec(r#"
        VisibilityParent = CreateFrame('Frame', 'VisibilityParent', UIParent, 'VisibilityPrecall,VisibilityPostcall')
        VisibilityParent:Hide()
        VisibilityChild = CreateFrame('Frame', 'VisibilityChild', VisibilityParent, 'VisibilityPrecall,VisibilityPostcall')
        VisibilityHiddenChild = CreateFrame('Frame', 'VisibilityHiddenChild', VisibilityParent, 'VisibilityPrecall,VisibilityPostcall')
        VisibilityHiddenChild:Hide()
        for _, frame in ipairs({VisibilityParent, VisibilityChild, VisibilityHiddenChild}) do
            for _, event in ipairs({'OnShow', 'OnHide'}) do
                assert(type(frame:GetScript(event, 0)) == 'function', 'precall binding missing')
                assert(frame:GetScript(event, 1) == nil, 'unexpected normal binding')
                assert(type(frame:GetScript(event, 2)) == 'function', 'postcall binding missing')
            end
            frame:SetScript('OnShow', function(self) VisibilityBindingProbe(self, 'show', 'normal') end)
            frame:SetScript('OnHide', function(self) VisibilityBindingProbe(self, 'hide', 'normal') end)
        end
        VisibilityCalls = {}
        function VisibilityBindingProbe(self, event, binding)
            VisibilityCalls[#VisibilityCalls + 1] = self:GetName() .. ':' .. event .. ':' .. binding
        end
        function AssertVisibilityCalls(event)
            local expected = {}
            for _, name in ipairs({'VisibilityChild', 'VisibilityParent'}) do
                for _, binding in ipairs({'pre', 'normal', 'post'}) do
                    expected[#expected + 1] = name .. ':' .. event .. ':' .. binding
                end
            end
            assert(table.concat(VisibilityCalls, ',') == table.concat(expected, ','),
                table.concat(VisibilityCalls, ','))
            VisibilityCalls = {}
        end
    "#).expect("real XML supplies intrinsic bindings independently of normal scripts");
    env
}

#[test]
fn test_visibility_intrinsic_bindings_keep_children_first_order() {
    let env = visibility_binding_env();
    env.exec(
        r#"
        VisibilityParent:Show()
        AssertVisibilityCalls('show')
        assert(VisibilityChild:IsShown() and VisibilityChild:IsVisible())
        assert(not VisibilityHiddenChild:IsShown())
        VisibilityParent:Hide()
        AssertVisibilityCalls('hide')
        assert(VisibilityChild:IsShown() and not VisibilityChild:IsVisible())
        VisibilityParent:Hide()
        assert(#VisibilityCalls == 0, 'unchanged visibility must not dispatch')
        VisibilityParent:Show()
        AssertVisibilityCalls('show')
    "#,
    )
    .expect(
        "ancestor transitions deliver every binding, children first, excluding hidden children",
    );
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
fn test_visibility_intrinsic_bindings_preserve_reentrant_hide() {
    let env = visibility_binding_env();
    env.exec(
        r#"
        VisibilityParent:SetScript('OnShow', function(self)
            VisibilityBindingProbe(self, 'show', 'normal')
            self:Hide()
        end)
        VisibilityParent:Show()
        local expected = {}
        for _, event in ipairs({'show', 'hide'}) do
            for _, name in ipairs({'VisibilityChild', 'VisibilityParent'}) do
                for _, binding in ipairs({'pre', 'normal', 'post'}) do
                    expected[#expected + 1] = name .. ':' .. event .. ':' .. binding
                end
            end
        end
        assert(table.concat(VisibilityCalls, ',') == table.concat(expected, ','),
            table.concat(VisibilityCalls, ','))
        assert(not VisibilityParent:IsShown() and not VisibilityParent:IsVisible())
        assert(VisibilityChild:IsShown() and not VisibilityChild:IsVisible())
    "#,
    )
    .expect("postcall completes before the deferred opposite visibility transition");
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
fn test_visibility_intrinsic_error_does_not_skip_later_bindings() {
    let env = visibility_binding_env();
    env.exec(
        r#"
        local record = VisibilityBindingProbe
        VisibilityBindingProbe = function(self, event, binding)
            record(self, event, binding)
            if self == VisibilityChild and event == 'show' and binding == 'pre' then
                error('visibility precall failure')
            end
        end
        VisibilityParent:Show()
        AssertVisibilityCalls('show')
        assert(VisibilityParent:IsVisible() and VisibilityChild:IsVisible())
    "#,
    )
    .expect("a failing intrinsic handler must not abort sibling bindings or parent delivery");
    assert!(
        env.state()
            .borrow()
            .lua_errors
            .iter()
            .any(|error| error.contains("visibility precall failure"))
    );
}

/// A hidden parent `QueueP` with the shown children `QueueA` and `QueueB`. Each handler adds
/// its name to `Log`, then calls `After[name]`.
fn queue_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Log, After = {}, {}
        function Watch(name, parent)
            local frame = CreateFrame("Frame", "Queue" .. name, parent)
            for _, event in ipairs({"OnShow", "OnHide"}) do
                local entry = event .. " " .. name
                frame:SetScript(event, function(self)
                    table.insert(Log, entry)
                    if After[entry] then After[entry](self) end
                end)
            end
            return frame
        end
        local parent = CreateFrame("Frame", nil, UIParent)
        parent:Hide()
        QueueRoot = parent
        Watch("P", parent)
        Watch("A", QueueP)
        Watch("B", QueueP)
        "#,
    )
    .unwrap();
    env
}

fn queue_log(env: &WowLuaEnv, code: &str) -> String {
    env.exec(code).unwrap();
    env.eval("return table.concat(Log, ', ')").unwrap()
}

/// Clean-room answer 475, Q7 (a).
#[test]
fn hide_of_a_sibling_in_on_show_runs_after_the_batch() {
    let env = queue_env();
    let log = queue_log(
        &env,
        r#"After["OnShow A"] = function() QueueB:Hide() end QueueRoot:Show()"#,
    );
    assert_eq!(log, "OnShow A, OnShow B, OnShow P, OnHide B");
}

/// Clean-room answer 475, Q7 (b) and (c).
#[test]
fn hide_of_a_sibling_in_on_hide_sends_one_on_hide() {
    let env = queue_env();
    let log = queue_log(
        &env,
        r#"QueueRoot:Show() table.wipe(Log)
        After["OnHide A"] = function() QueueB:Hide() end
        QueueRoot:Hide() QueueRoot:Show()"#,
    );
    assert_eq!(
        log, "OnHide A, OnHide B, OnHide P, OnShow A, OnShow P",
        "B stays hidden at the next show"
    );
}

#[test]
fn grandchild_hidden_by_an_earlier_handler_still_gets_its_on_show() {
    let env = queue_env();
    let log = queue_log(
        &env,
        r#"Watch("C", QueueB)
        After["OnShow A"] = function() QueueC:Hide() end
        QueueRoot:Show()"#,
    );
    assert_eq!(log, "OnShow A, OnShow C, OnShow B, OnShow P, OnHide C");
}

#[test]
fn children_see_the_raised_parent_in_their_on_show() {
    let env = queue_env();
    let (by_show, by_parent): (bool, bool) = env
        .eval(
            r#"
            local other = CreateFrame("Frame", nil, UIParent)
            other:SetToplevel(true)
            QueueP:SetToplevel(true)
            local above
            After["OnShow A"] = function()
                above = QueueP:GetRaisedFrameLevel() > other:GetRaisedFrameLevel()
            end
            other:Raise()
            QueueRoot:Show()
            local byShow = above
            QueueRoot:Hide()
            other:Raise()
            QueueP:SetParent(UIParent)
            return byShow, above
            "#,
        )
        .unwrap();
    assert!(by_show, "Show raises before the OnShow of the children");
    assert!(
        by_parent,
        "SetParent raises before the OnShow of the children"
    );
}

#[test]
fn one_on_show_can_show_fifty_frames() {
    let env = queue_env();
    let fired: i32 = env
        .eval(
            r#"
            local fired, frames = 0, {}
            for i = 1, 50 do
                frames[i] = CreateFrame("Frame", nil, UIParent)
                frames[i]:Hide()
                frames[i]:SetScript("OnShow", function() fired = fired + 1 end)
            end
            After["OnShow A"] = function()
                for _, frame in ipairs(frames) do frame:Show() end
            end
            QueueRoot:Show()
            return fired
            "#,
        )
        .unwrap();
    assert_eq!(fired, 50);
}

/// Clean-room answer 476, Q2: one run has 12 batches. Each entry here adds two to the next
/// batch, so 1 + 2 + 4 + ... + 2048 entries run.
#[test]
fn frames_that_toggle_each_other_twice_end_after_twelve_batches() {
    let env = WowLuaEnv::new().unwrap();
    let (first, second): (i32, i32) = env
        .eval(
            r#"
            local fired = 0
            local a = CreateFrame("Frame", nil, UIParent)
            local b = CreateFrame("Frame", nil, UIParent)
            local function toggle(other)
                return function()
                    fired = fired + 1
                    other:SetShown(not other:IsShown())
                    other:SetShown(not other:IsShown())
                end
            end
            for frame, other in pairs({[a] = b, [b] = a}) do
                frame:SetScript("OnShow", toggle(other))
                frame:SetScript("OnHide", toggle(other))
            end
            a:Hide()
            local first = fired
            a:Show()
            return first, fired - first
            "#,
        )
        .unwrap();
    assert_eq!(first, 4095);
    assert_eq!(second, 4095, "the next run counts from the start");
}

/// Clean-room answer 476, Q2.
#[test]
fn frame_that_toggles_itself_ends_shown_after_twelve_batches() {
    let env = WowLuaEnv::new().unwrap();
    let (shows, hides, shown): (i32, i32, bool) = env
        .eval(
            r#"
            local shows, hides = 0, 0
            local f = CreateFrame("Frame", nil, UIParent)
            f:Hide()
            f:SetScript("OnShow", function() shows = shows + 1 f:Hide() end)
            f:SetScript("OnHide", function() hides = hides + 1 f:Show() end)
            f:Show()
            return shows, hides, f:IsShown()
            "#,
        )
        .unwrap();
    assert_eq!((shows, hides, shown), (6, 6, true));
}

/// Clean-room answer 476, Q1c: the entry needs a function when it is added, and the function
/// is read when the entry runs.
#[test]
fn queued_entry_runs_the_function_of_its_run_time() {
    let env = queue_env();
    let log = queue_log(
        &env,
        r#"QueueA:SetScript("OnShow", function()
            QueueB:SetScript("OnShow", function() table.insert(Log, "new B") end)
            QueueP:SetScript("OnShow", nil)
            QueueLate:SetScript("OnShow", function() table.insert(Log, "late") end)
        end)
        CreateFrame("Frame", "QueueLate", QueueP)
        QueueRoot:Show()"#,
    );
    assert_eq!(log, "new B");
}

#[test]
fn error_in_a_handler_keeps_the_queue() {
    let env = queue_env();
    let log = queue_log(
        &env,
        r#"After["OnShow A"] = function() QueueB:Hide() error("queue failure") end
        QueueRoot:Show()
        QueueB:Show()"#,
    );
    assert_eq!(
        log, "OnShow A, OnShow B, OnShow P, OnHide B, OnShow B",
        "the queue ends, and the next Show runs at once"
    );
    assert_eq!(env.state().borrow().lua_errors.len(), 1);
}

#[test]
fn frame_replaced_while_its_entry_waits_gets_no_call() {
    let env = queue_env();
    {
        let mut state = env.state().borrow_mut();
        let id = state.widgets.get_id_by_name("QueueB").unwrap();
        state.widgets.get_mut(id).unwrap().is_simulator_placeholder = true;
    }
    let log = queue_log(
        &env,
        r#"After["OnShow A"] = function() CreateFrame("Frame", "QueueB", UIParent) end
        QueueRoot:Show()"#,
    );
    assert_eq!(log, "OnShow A, OnShow P");
    assert!(env.state().borrow().lua_errors.is_empty());
}
