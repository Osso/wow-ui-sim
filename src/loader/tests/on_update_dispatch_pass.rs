//! OnUpdate dispatch within one pass: the order of the frames, the changes that wait for the next
//! pass, hooks after the script, and bindings that an earlier handler adds (clean-room answer 513).

use super::*;

/// `names` are in the order of entry; Mists and the older clients call the newest first.
fn walk(names: &[&str]) -> String {
    let mut names = names.to_vec();
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        names.reverse();
    }
    names.join(",")
}

/// Frames `F.a` to `F.d` that log their names; `First` runs once, in the first handler.
const FRAMES: &str = r#"
    LOG, F = {}, {}
    function Log(name)
        return function()
            table.insert(LOG, name)
            local first = First
            First = nil
            if first then first(name) end
        end
    end
    function Add(name)
        F[name] = CreateFrame("Frame", nil, UIParent)
        F[name]:SetScript("OnUpdate", Log(name))
    end
    for _, name in ipairs({"a", "b", "c", "d"}) do Add(name) end
    function Others(own, change)
        for name, frame in pairs(F) do if name ~= own then change(frame, name) end end
    end
"#;

/// Run `code`, then one update, and give the names of the frames that ran.
fn update_after(t: &TestCtx, code: &str) -> String {
    t.env.exec(code).unwrap();
    t.env.exec("LOG = {}").unwrap();
    t.env.fire_on_update(0.25).unwrap();
    t.env.eval("return table.concat(LOG, ',')").unwrap()
}

#[test]
fn one_list_in_the_order_of_entry_ignores_strata_level_and_parent() {
    let (t, _) = load_test_lua("on-update-list", FRAMES);
    let all = walk(&["a", "b", "c", "d"]);
    assert_eq!(update_after(&t, ""), all);
    let moved = r#"
        F.c:SetFrameStrata("TOOLTIP")
        F.b:SetFrameLevel(90)
        F.a:SetParent(F.d)
    "#;
    assert_eq!(update_after(&t, moved), all);
}

#[test]
fn a_change_without_a_pass_between_keeps_the_place() {
    let (t, _) = load_test_lua("on-update-keep", FRAMES);
    let all = walk(&["a", "b", "c", "d"]);
    assert_eq!(update_after(&t, ""), all);
    let replaced = r#"
        F.b:SetScript("OnUpdate", nil)
        F.b:SetScript("OnUpdate", Log("b"))
        F.c:Hide()
        F.c:Show()
    "#;
    assert_eq!(update_after(&t, replaced), all);
}

#[test]
fn a_pass_without_the_frame_gives_it_a_new_place() {
    let (t, _) = load_test_lua("on-update-new-place", FRAMES);
    update_after(&t, "");
    let gone = r#"F.a:Hide() F.b:SetScript("OnUpdate", nil)"#;
    assert_eq!(update_after(&t, gone), walk(&["c", "d"]));
    let back = r#"F.b:SetScript("OnUpdate", Log("b")) F.a:Show()"#;
    assert_eq!(update_after(&t, back), walk(&["c", "d", "b", "a"]));
}

#[test]
fn a_hidden_parent_takes_its_children_out_and_a_new_parent_can_bring_them_in() {
    let (t, _) = load_test_lua("on-update-parent", FRAMES);
    update_after(&t, "");
    let hidden = r#"
        Holder = CreateFrame("Frame", nil, UIParent)
        Holder:Hide()
        F.a:SetParent(Holder)
        F.b:SetParent(Holder)
    "#;
    assert_eq!(update_after(&t, hidden), walk(&["c", "d"]));
    assert_eq!(
        update_after(&t, "F.b:SetParent(UIParent)"),
        walk(&["c", "d", "b"])
    );
    assert_eq!(
        update_after(&t, "Holder:Show()"),
        walk(&["c", "d", "b", "a"])
    );
}

#[test]
fn a_frame_that_enters_during_the_walk_waits_for_the_next_one() {
    let (t, _) = load_test_lua("on-update-enter", FRAMES);
    update_after(&t, "F.a:Hide()");
    let entering = r#"First = function() F.a:Show() Add("e") end"#;
    assert_eq!(update_after(&t, entering), walk(&["b", "c", "d"]));
    assert_eq!(update_after(&t, ""), walk(&["b", "c", "d", "a", "e"]));
}

#[test]
fn hiding_a_later_frame_does_not_skip_it_and_clearing_its_handler_does() {
    let (t, _) = load_test_lua("on-update-leave", FRAMES);
    let hide = "First = function(own) Others(own, function(frame) frame:Hide() end) end";
    assert_eq!(update_after(&t, hide), walk(&["a", "b", "c", "d"]));
    let one_left: String = t.env.eval("return LOG[1]").unwrap();
    assert_eq!(update_after(&t, ""), one_left);

    let show = "for _, frame in pairs(F) do frame:Show() end";
    assert_eq!(update_after(&t, show).len(), "a,b,c,d".len());
    let clear = r#"First = function(own)
        Others(own, function(frame) frame:SetScript("OnUpdate", nil) end)
    end"#;
    assert_eq!(update_after(&t, clear).len(), 1);
}

#[test]
fn a_replaced_handler_of_a_later_frame_runs_at_its_turn() {
    let (t, _) = load_test_lua("on-update-replace", FRAMES);
    let replace = r#"First = function(own)
        Others(own, function(frame, name) frame:SetScript("OnUpdate", Log(name .. "2")) end)
    end"#;
    let log = update_after(&t, replace);
    let expected = walk(&["a", "b", "c", "d"])
        .split(',')
        .enumerate()
        .map(|(turn, name)| format!("{name}{}", if turn == 0 { "" } else { "2" }))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(log, expected);
}

#[cfg(feature = "on-update-modes")]
#[test]
fn a_mode_decides_only_whether_the_frame_is_in_the_list() {
    let (t, _) = load_test_lua("on-update-mode-list", FRAMES);
    let all = walk(&["a", "b", "c", "d"]);
    assert_eq!(update_after(&t, ""), all);
    let kept = "F.b:SetOnUpdateMode(Enum.OnUpdateMode.RunAlways) F.b:Hide()";
    assert_eq!(update_after(&t, kept), all);
    let once = "F.a:SetOnUpdateMode(Enum.OnUpdateMode.RunWhenVisibleOnce)";
    assert_eq!(update_after(&t, once), all);
    assert_eq!(update_after(&t, ""), walk(&["b", "c", "d"]));
    let again = "F.a:SetOnUpdateMode(Enum.OnUpdateMode.RunWhenVisible)";
    assert_eq!(update_after(&t, again), walk(&["b", "c", "d", "a"]));
}

const HOOK_SETUP: &str = r#"
    PassLog = {}
    local function add(name)
        local frame = CreateFrame("Frame", name, UIParent)
        frame:SetScript("OnUpdate", function(self, elapsed)
            table.insert(PassLog, self:GetName() .. ":" .. string.format("%.3f", elapsed))
            if PassHooked then return end
            PassHooked = true
            local other = self == PassOne and PassTwo or PassOne
            other:HookScript("OnUpdate", function(hooked)
                table.insert(PassLog, hooked:GetName() .. ":hook")
            end)
        end)
    end
    add("PassOne")
    add("PassTwo")
"#;

#[test]
fn hook_added_by_an_earlier_handler_runs_in_the_same_pass() {
    let (t, _) = load_test_lua("on-update-pass", HOOK_SETUP);
    t.env.exec("PassLog = {} PassHooked = nil").unwrap();

    t.env.fire_on_update(0.25).unwrap();

    let log: String = t.env.eval("return table.concat(PassLog, ',')").unwrap();
    let order = walk(&["PassOne", "PassTwo"]);
    let (first, second) = order.split_once(',').unwrap();
    assert_eq!(log, format!("{first}:0.250,{second}:0.250,{second}:hook"));
}

#[test]
fn on_update_error_names_frame_and_handler_source() {
    let (t, _) = load_test_lua(
        "on-update-error",
        r#"
        PassBroken = CreateFrame("Frame", "PassBroken", UIParent)
        PassBroken:SetScript("OnUpdate", function() error("pass boom") end)
    "#,
    );

    t.env.fire_on_update(0.016).unwrap();

    let errors = t.env.state().borrow().lua_errors.clone();
    let message = errors
        .iter()
        .find(|e| e.contains("pass boom"))
        .unwrap_or_else(|| panic!("no pass boom error in {errors:?}"));
    assert!(message.contains("[OnUpdate] frame=PassBroken"), "{message}");
}

/// OnPostUpdate is not settable from Lua on common widgets, so install it
/// through the same registry binding path that SetScript uses.
fn install_on_post_update(t: &TestCtx, frame_name: &str, handler_global: &str) {
    let frame_id = t
        .env
        .state()
        .borrow()
        .widgets
        .get_id_by_name(frame_name)
        .unwrap();
    let mut lua = t.env.rilua_mut();
    let state = lua.state_mut();
    let chunk = state.load(&format!("return {handler_global}")).unwrap();
    let results = crate::lua_api::script_helpers::protected_call_state(
        state,
        rilua::Val::Function(chunk.gc_ref()),
        &[],
    )
    .unwrap();
    let handler = results[0];
    crate::lua_api::script_helpers::set_script(state, frame_id, "OnPostUpdate", handler);
}

#[test]
fn on_post_update_runs_after_on_update_for_frames_that_have_it() {
    let (t, _) = load_test_lua(
        "on-post-update",
        r#"
        PostLog = {}
        PostBoth = CreateFrame("Frame", "PostBoth", UIParent)
        PostBoth:SetScript("OnUpdate", function() table.insert(PostLog, "both:update") end)
        PostBothPost = function(self, elapsed)
            table.insert(PostLog, "both:post:" .. string.format("%.2f", elapsed))
        end
        PostOnly = CreateFrame("Frame", "PostOnly", UIParent)
        PostOnlyPost = function() table.insert(PostLog, "only:post") end
        PostNone = CreateFrame("Frame", "PostNone", UIParent)
        PostNone:SetScript("OnUpdate", function() table.insert(PostLog, "none:update") end)
    "#,
    );
    install_on_post_update(&t, "PostBoth", "PostBothPost");
    install_on_post_update(&t, "PostOnly", "PostOnlyPost");
    t.env.exec("PostLog = {}").unwrap();

    t.env.fire_on_update(0.5).unwrap();

    let log: String = t.env.eval("return table.concat(PostLog, ',')").unwrap();
    let expected = [
        walk(&["both:update", "none:update"]),
        walk(&["both:post:0.50", "only:post"]),
    ];
    assert_eq!(log, expected.join(","));
}
