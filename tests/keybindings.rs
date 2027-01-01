//! `SetBinding` / `GetBindingKey` / `GetBindingAction` / override
//! bindings round-trip through `SimState.keybindings`.
//!
//! Retail WoW populates its binding registry from `Bindings.xml` at
//! load; the sim only backs the *user-set* half (what `SetBinding`
//! writes). `GetBinding(index)` / `GetNumBindings()` iterate over
//! user-set bindings, not a fixed command registry.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn default_store_reports_empty_lookups() {
    let env = env();
    let (k1, k2, action, num): (Option<String>, Option<String>, String, i64) = env
        .eval(
            r#"
            local k1, k2 = GetBindingKey("JUMP")
            local action = GetBindingAction("SPACE")
            return k1, k2, action, GetNumBindings()
            "#,
        )
        .unwrap();
    assert_eq!(k1, None);
    assert_eq!(k2, None);
    assert_eq!(action, "");
    if cfg!(feature = "client-wrath") {
        // `FrameXML/Bindings.xml` supplies the Wrath actions; this environment has no UI.
        assert_eq!(num, 0);
    } else {
        assert!(num > 0, "binding registry should expose default actions");
    }
}

#[test]
fn set_binding_round_trips_key_and_action() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    let (k1, action): (Option<String>, String) = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            local k, _ = GetBindingKey("JUMP")
            return k, GetBindingAction("SPACE")
            "#,
        )
        .unwrap();
    assert_eq!(k1.as_deref(), Some("SPACE"));
    assert_eq!(action, "JUMP");
}

#[test]
fn two_keys_per_action_both_returned() {
    let env = env();
    let (k1, k2): (Option<String>, Option<String>) = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetBinding("X", "JUMP")
            return GetBindingKey("JUMP")
            "#,
        )
        .unwrap();
    assert_eq!(k1.as_deref(), Some("SPACE"));
    assert_eq!(k2.as_deref(), Some("X"));
}

#[test]
fn third_key_for_same_action_evicts_oldest() {
    let env = env();
    let (k1, k2): (Option<String>, Option<String>) = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetBinding("X", "JUMP")
            SetBinding("Y", "JUMP")
            return GetBindingKey("JUMP")
            "#,
        )
        .unwrap();
    assert_eq!(k1.as_deref(), Some("X"));
    assert_eq!(k2.as_deref(), Some("Y"));
}

#[test]
fn set_binding_with_empty_action_unbinds_key() {
    let env = env();
    let action: String = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetBinding("SPACE", "")
            return GetBindingAction("SPACE")
            "#,
        )
        .unwrap();
    assert_eq!(action, "");
}

#[test]
fn set_binding_same_key_replaces_action() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="JUMP">return</Binding><Binding name="TOGGLEAUTORUN">return</Binding>"#,
    );
    let action: String = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetBinding("SPACE", "TOGGLEAUTORUN")
            return GetBindingAction("SPACE")
            "#,
        )
        .unwrap();
    assert_eq!(action, "TOGGLEAUTORUN");
}

#[test]
fn get_binding_key_for_action_returns_first_match() {
    let env = env();
    let k: Option<String> = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetBinding("X", "JUMP")
            return GetBindingKeyForAction("JUMP")
            "#,
        )
        .unwrap();
    assert_eq!(k.as_deref(), Some("SPACE"));
}

// Wrath lists the rows of its Bindings.xml: tests/wrath_key_bindings.rs.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_bindings_of_undeclared_actions_add_no_row() {
    let env = env();
    let (base_count, after_count): (i64, i64) = env
        .eval(
            r#"
            local baseCount = GetNumBindings()
            SetBinding("A", "ACTIONA")
            SetBinding("B", "ACTIONB")
            SetBinding("A", "") -- unbind
            return baseCount, GetNumBindings()
            "#,
        )
        .unwrap();
    // Only declared entries are rows.
    assert_eq!(after_count, base_count);
}

// Wrath lists the rows of its Bindings.xml: tests/wrath_key_bindings.rs.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_binding_returns_1_indexed_pair() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="ACTIONA">return</Binding><Binding name="ACTIONB">return</Binding>"#,
    );
    let (a1, k1, a2, k2): (String, String, String, String) = env
        .eval(
            r#"
            SetBinding("A", "ACTIONA")
            SetBinding("B", "ACTIONB")
            local act1, cat1, key1 = GetBinding(C_KeyBindings.GetBindingIndex("ACTIONA"))
            local act2, cat2, key2 = GetBinding(C_KeyBindings.GetBindingIndex("ACTIONB"))
            assert(cat1 == "BINDING_HEADER_OTHER" and cat2 == "BINDING_HEADER_OTHER")
            return act1, key1, act2, key2
            "#,
        )
        .unwrap();
    assert_eq!((a1.as_str(), k1.as_str()), ("ACTIONA", "A"));
    assert_eq!((a2.as_str(), k2.as_str()), ("ACTIONB", "B"));
}

#[test]
fn override_shadows_base_for_get_binding_action() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="JUMP">return</Binding><Binding name="TOGGLEAUTORUN">return</Binding>"#,
    );
    let (base_then, override_then): (String, String) = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            local before = GetBindingAction("SPACE")
            SetOverrideBinding(nil, false, "SPACE", "TOGGLEAUTORUN")
            local after = GetBindingAction("SPACE", true)
            return before, after
            "#,
        )
        .unwrap();
    assert_eq!(base_then, "JUMP");
    assert_eq!(override_then, "TOGGLEAUTORUN");

    // Only the boolean `true` includes overrides.
    for second in ["", ", false", ", 1", ", 'x'"] {
        let normal: String = env
            .eval(&format!("return GetBindingAction('SPACE'{second})"))
            .unwrap();
        assert_eq!(normal, "JUMP", "GetBindingAction(key{second})");
    }
}

#[test]
fn clear_overrides_restores_base_bindings() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    let action: String = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetOverrideBinding(nil, false, "SPACE", "TOGGLEAUTORUN")
            ClearOverrideBindings()
            return GetBindingAction("SPACE")
            "#,
        )
        .unwrap();
    assert_eq!(action, "JUMP");
}

/// VERIFIED (request 185): `GetBindingKey` reads the normal bindings only. This test expected the
/// override key first.
#[test]
fn an_override_key_is_not_reported_by_get_binding_key() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    let (k1, k2): (Option<String>, Option<String>) = env
        .eval(
            r#"
            SetBinding("SPACE", "JUMP")
            SetOverrideBinding(nil, false, "X", "JUMP")
            return GetBindingKey("JUMP")
            "#,
        )
        .unwrap();
    assert_eq!(k1.as_deref(), Some("SPACE"));
    assert_eq!(k2, None);
}

#[test]
fn set_binding_click_encodes_click_action() {
    let env = env();
    let action: String = env
        .eval(
            r#"
            SetBindingClick("F1", "MyButton")
            return GetBindingAction("F1")
            "#,
        )
        .unwrap();
    assert_eq!(action, "CLICK MyButton:LeftButton");
}

#[test]
fn set_binding_spell_encodes_spell_action() {
    let env = env();
    let action: String = env
        .eval(
            r#"
            SetBindingSpell("F2", "Fireball")
            return GetBindingAction("F2")
            "#,
        )
        .unwrap();
    assert_eq!(action, "SPELL Fireball");
}

#[test]
fn set_binding_returns_false_on_empty_key() {
    let env = env();
    let ok: bool = env.eval(r#"return SetBinding("", "JUMP")"#).unwrap();
    assert!(!ok);
}

#[test]
fn save_load_bindings_are_noops_but_do_not_error() {
    let env = env();
    let ok: bool = env
        .eval(
            r#"
            SaveBindings(1)
            LoadBindings(1)
            return true
            "#,
        )
        .unwrap();
    assert!(ok);
}

#[cfg(not(feature = "client-wrath"))]
const UNDECLARED_PRELUDE: &str = r#"
    updates = 0
    local listener = CreateFrame("Frame")
    listener:RegisterEvent("UPDATE_BINDINGS")
    listener:SetScript("OnEvent", function() updates = updates + 1 end)
    -- `SetBinding` with the result and the number of UPDATE_BINDINGS it must give.
    function bind(expected, ...)
        local before = updates
        local result = SetBinding(...)
        local key, command = ...
        local label = key .. " " .. tostring(command)
        assert(result == expected, "result for " .. label)
        assert(updates - before == (expected and 1 or 0), "events for " .. label)
    end
    function stored(key, command)
        assert(GetBindingAction(key) == "" and GetBindingAction(key, true) == "", key)
        local first, second = GetBindingKey(command)
        assert(first == key or second == key, "GetBindingKey of " .. key)
    end
"#;

/// VERIFIED on Retail and Mists (request 182 part A); Wrath refuses no command.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_binding_of_an_undeclared_command_needs_a_free_or_untouched_key() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="JUMP">return</Binding><Binding name="SHIPPED" default="F7">return</Binding>"#,
    );
    env.exec(UNDECLARED_PRELUDE).unwrap();
    env.exec(
        r#"
        bind(true, "SPACE", "ABSENT")
        stored("SPACE", "ABSENT")
        bind(true, "SPACE", "ABSENT")
        stored("SPACE", "ABSENT")

        -- Untouched defaults: of the simulator table and of a binding file.
        bind(true, "F1", "ABSENT_F1")
        stored("F1", "ABSENT_F1")
        bind(true, "F7", "ABSENT_F7")
        stored("F7", "ABSENT_F7")

        -- Customized: a set binding, and a default key that the user rebound.
        for _, key in ipairs({ "X", "F2" }) do
            bind(true, key, "JUMP")
            bind(false, key, "OTHER")
            assert(GetBindingAction(key) == "JUMP" and GetBindingKey("OTHER") == nil, key)
        end

        -- An unbound default key holds `NONE`: it is not free (request 185). This test
        -- expected `true`.
        bind(true, "F3")
        bind(false, "F3", "ABSENT_F3")

        -- A key without a record is free.
        bind(true, "ALT-F3", "ABSENT_ALT_F3")
        stored("ALT-F3", "ABSENT_ALT_F3")
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail and Mists (request 182 part A); Wrath refuses no command.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn set_binding_refuses_an_undeclared_command_in_modes_1_to_9() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    env.exec(UNDECLARED_PRELUDE).unwrap();
    env.exec(
        r#"
        for mode = 1, 9 do
            bind(false, "Y", "ABSENT", mode)
        end
        assert(GetBindingKey("ABSENT") == nil)
        bind(true, "Y", "ABSENT", 0)
        bind(true, "Z", "JUMP", 1)
        "#,
    )
    .unwrap();
}

/// The default flag of a key, VERIFIED on Retail and Mists (request 185 part 4). Wrath
/// refuses no command.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_default_flag_follows_each_write_of_the_key() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="JUMP">return</Binding><Binding name="TARGETSELF">return</Binding>
           <Binding name="TARGETPARTYMEMBER1">return</Binding>
           <Binding name="TARGETPARTYMEMBER2">return</Binding>"#,
    );
    env.exec(UNDECLARED_PRELUDE).unwrap();
    env.exec(
        r#"
        -- F1 has the default TARGETSELF. The same command again clears the flag.
        bind(true, "F1", "TARGETSELF")
        bind(false, "F1", "ABSENT")

        -- F2: away from the default, then back to it: the flag is set again.
        bind(true, "F2", "JUMP")
        bind(false, "F2", "ABSENT")
        bind(true, "F2", "TARGETPARTYMEMBER1")
        bind(true, "F2", "ABSENT")

        -- LoadBindings(0) gives each key its default record with the flag set.
        LoadBindings(0)
        bind(true, "F1", "ABSENT")

        -- The flag is saved and loaded with the key.
        LoadBindings(0)
        bind(true, "F3", "TARGETPARTYMEMBER2")
        SaveBindings(1)
        LoadBindings(0)
        LoadBindings(1)
        bind(false, "F3", "ABSENT")
        "#,
    )
    .unwrap();
}

/// The unbind forms of the vendor key-binding panels work on a customized binding.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn unbinding_a_customized_key_succeeds() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    env.exec(UNDECLARED_PRELUDE).unwrap();
    env.exec(
        r#"
        for _, unbind in ipairs({ { "X" }, { "X", nil, 1 }, { "X", "" }, { "X", "NONE" } }) do
            bind(true, "X", "JUMP")
            bind(true, unpack(unbind, 1, 3))
            assert(GetBindingAction("X") == "" and GetBindingKey("JUMP") == nil)
        end
        "#,
    )
    .unwrap();
}

/// VERIFIED on Retail and Mists (request 185); Wrath follows the same rule by choice.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn none_is_the_value_of_an_unbound_key_and_not_a_command() {
    let env = env();
    crate::common::declare_bindings(&env, r#"<Binding name="JUMP">return</Binding>"#);
    env.exec(UNDECLARED_PRELUDE).unwrap();
    env.exec(
        r#"
        bind(true, "X", "JUMP")
        SetOverrideBinding(nil, false, "X", "JUMP")
        -- More than two keys: `NONE` does not count against a command.
        for _, key in ipairs({ "X", "F1", "F2", "F3" }) do
            bind(true, key, "nOnE")
            assert(GetBindingAction(key) == "", key)
        end
        assert(GetBindingKey("NONE") == nil and GetBindingKey("nOnE") == nil)
        assert(GetBindingKey("JUMP") == nil)
        assert(GetBindingAction("X", true) == "JUMP", "the override stays")
        "#,
    )
    .unwrap();
}

#[test]
fn explicit_unbind_blocks_default_key_dispatch() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TARGETSELF">TargetUnit('player')</Binding>"#,
    );
    env.exec(r#"SetBinding("F1", "")"#).unwrap();

    env.send_key_press("F1", None).unwrap();
    let has_target: bool = env.eval("return UnitExists('target')").unwrap();

    assert!(!has_target, "explicit unbind should shadow the F1 default");
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn profession_book_binding_is_not_listed() {
    let env = env();
    env.exec(
        r#"
        for index = 1, GetNumBindings() do
            assert(GetBinding(index) ~= "TOGGLEPROFESSIONBOOK")
        end
        "#,
    )
    .unwrap();
}

// Mists calls another function: `classic_named_bindings.rs`.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn profession_book_binding_dispatches_registered_toggle() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TOGGLEPROFESSIONBOOK">ToggleProfessionsBook()</Binding>"#,
    );
    env.exec(
        r#"
        __profession_toggle_count = 0
        function ToggleProfessionsBook()
            __profession_toggle_count = __profession_toggle_count + 1
        end
        SetBinding("ALT-P", "TOGGLEPROFESSIONBOOK")
        "#,
    )
    .unwrap();

    env.send_key_press("ALT-P", None).unwrap();
    let count: i32 = env.eval("return __profession_toggle_count").unwrap();

    assert_eq!(
        count, 1,
        "TOGGLEPROFESSIONBOOK keybind should dispatch ToggleProfessionsBook()"
    );
}

#[test]
fn social_binding_dispatches_friends_panel_toggle() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TOGGLESOCIAL">ToggleFriendsFrame()</Binding>"#,
    );
    env.exec(
        r#"
        CreateFrame("Frame", "FriendsFrame")
        FriendsFrame:Hide()
        SetBinding("S", "TOGGLESOCIAL")
        "#,
    )
    .unwrap();

    env.send_key_press("S", None).unwrap();
    let shown: bool = env.eval("return FriendsFrame:IsShown()").unwrap();

    assert!(shown, "TOGGLESOCIAL keybind should show FriendsFrame");
}

// Wrath lists the rows of its Bindings.xml: tests/wrath_key_bindings.rs.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn c_keybindings_index_resolves_registry_rows() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="INTERACTTARGET" category="BINDING_HEADER_TARGETING">InteractUnit('target')</Binding>"#,
    );
    let (has_index, action, category, key, custom_type_is_nil, tags_empty): (
        bool,
        String,
        String,
        Option<String>,
        bool,
        bool,
    ) = env
        .eval(
            r#"
            local index = C_KeyBindings.GetBindingIndex("INTERACTTARGET")
            local action, category, key = GetBinding(index)
            local tags = C_KeyBindings.GetSearchTagsForAction(action)
            return type(index) == "number",
                   action,
                   category,
                   key,
                   C_KeyBindings.GetCustomBindingType(index) == nil,
                   tags == nil
            "#,
        )
        .unwrap();

    assert!(
        has_index,
        "C_KeyBindings should return concrete registry indexes"
    );
    assert_eq!(action, "INTERACTTARGET");
    assert_eq!(category, "BINDING_HEADER_TARGETING");
    assert_eq!(key, None);
    assert!(custom_type_is_nil);
    assert!(tags_empty);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn binding_files_supply_context_tags_and_custom_type() {
    let env = env();
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TAGGED" bindingContext="HousingEditorLayoutMode" searchTags="first, second">local a</Binding>
        <Binding name="ODD" bindingContext="NoSuchMode" customBindingID="NoSuchID">local a</Binding>
        <Binding name="TALK" customBindingID="VoicePushToTalk">local a</Binding>"#,
    );
    env.exec(
        r#"
        local keys = C_KeyBindings
        assert(keys.GetBindingContextForAction("TAGGED") == 6)
        local tags = keys.GetSearchTagsForAction("TAGGED")
        assert(#tags == 2 and tags[1] == "first" and tags[2] == "second")
        assert(keys.GetBindingContextForAction("ODD") == 0)
        assert(keys.GetBindingContextForAction("NO_SUCH_ACTION") == 0)
        assert(keys.GetCustomBindingType(keys.GetBindingIndex("ODD")) == nil)
        assert(keys.GetCustomBindingType(keys.GetBindingIndex("TALK")) == 0)
        assert(keys.GetCustomBindingType(9999) == nil)
        "#,
    )
    .unwrap();
}

/// The settings search reads the tags of the stock binding file.
#[cfg(modern_retail_api)]
#[test]
fn stock_housing_bindings_have_their_tags_and_context() {
    let env = crate::common::panel_fixtures::started_panel_env();
    env.exec(
        r#"
        local found
        for index = 1, GetNumBindings() do
            local action = GetBinding(index)
            local tags = C_KeyBindings.GetSearchTagsForAction(action)
            if tags and C_KeyBindings.GetBindingContextForAction(action) == Enum.BindingContext.HousingEditor then
                for _, tag in ipairs(tags) do
                    found = found or tag == BINDING_TAG_HOUSE
                end
            end
        end
        assert(found, "a housing action with the tag House")
        "#,
    )
    .unwrap();
}

const MODIFIED_CLICKS_LUA: &str = r#"
    local before = GetModifiedClick("SELFCAST")
    local focus = GetModifiedClick("FOCUSCAST")
    local autoLoot = GetModifiedClick("AUTOLOOTTOGGLE")
    SetModifiedClick("SELFCAST", "CTRL")
    return before, focus, autoLoot, GetModifiedClick("SELFCAST"),
           GetModifiedClick("UNKNOWN_ACTION")
"#;

/// VERIFIED (Retail 12.1.5.70688, pr46-49 decomp answers): `GetModifiedClick`
/// returns one nil for an unknown action; b0718ad9c2 models that on Retail.
const UNKNOWN_MODIFIED_CLICK: Option<&str> = if cfg!(feature = "retail-12-1-5") {
    None
} else {
    Some("NONE")
};

// loader/addon.rs:537 loads selected Bindings XML defaults; Forever
// Bindings_Camelot.xml:1533, Bindings_Mists.xml:1603 and Bindings_Vanilla.xml:1465
// supply SELFCAST=ALT, not the bare environment. Wrath has no such XML file.
#[cfg(not(feature = "client-wrath"))]
fn modified_click_env() -> WowLuaEnv {
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &crate::common::blizzard_addon_harness::blizzard_ui_dir(),
        &["Blizzard_FrameXML"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_FrameXML"));
    env
}

#[cfg(feature = "client-wrath")]
fn modified_click_env() -> WowLuaEnv {
    env()
}

#[test]
fn modified_clicks_round_trip_through_runtime_surface() {
    type Clicks = (String, String, String, String, Option<String>);
    let (self_cast, focus_cast, auto_loot, updated_self_cast, unknown): Clicks =
        modified_click_env().eval(MODIFIED_CLICKS_LUA).unwrap();

    assert_eq!(self_cast, "ALT");
    assert_eq!(focus_cast, "NONE");
    assert_eq!(auto_loot, "SHIFT");
    assert_eq!(updated_self_cast, "CTRL");
    assert_eq!(unknown.as_deref(), UNKNOWN_MODIFIED_CLICK);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const SETTINGS_BINDING_ROWS: &str = r#"
    local category = Settings.GetCategory(Settings.KEYBINDINGS_CATEGORY_ID)
    SettingsPanel:Open()
    SettingsPanel:SelectCategory(category, true)
    local layout = SettingsPanel:GetLayout(category)
    local function check(action, expectedCategory, key1, key2)
        local idx = C_KeyBindings.GetBindingIndex(action)
        for _, initializer in ipairs(layout:GetInitializers()) do
            local data = initializer.data
            for _, entry in ipairs(data and data.bindingsCategories or {}) do
                if entry[1] == idx then
                    assert(data.name == expectedCategory, tostring(data.name))
                    local row = CreateFrame('Frame', nil, SettingsPanel, 'KeyBindingFrameBindingTemplate')
                    row:Init({data={bindingIndex=idx}})
                    assert(row.Label:GetText() == GetBindingName(action))
                    assert(row.Button1:GetText() == key1, row.Button1:GetText())
                    assert(row.Button2:GetText() == key2, row.Button2:GetText())
                    row:Hide()
                    return
                end
            end
        end
        error('No Settings section for ' .. action)
    end
    assert(SetBinding('CTRL-F1', 'OPENCHAT'))
    assert(SetBinding('CTRL-F2', 'OPENCHAT'))
    assert(SetBinding('ALT-F1', 'TOGGLEBACKPACK'))
    assert(SetBinding('ALT-F2', 'TOGGLEBACKPACK'))
    check('OPENCHAT', BINDING_HEADER_CHAT, 'CTRL-F1', 'CTRL-F2')
    check('TOGGLEBACKPACK', BINDING_HEADER_INTERFACE, 'ALT-F1', 'ALT-F2')
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn settings_binding_sections_show_categories_and_two_keys() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(SETTINGS_BINDING_ROWS).unwrap();
}

#[test]
fn character_bindings_are_a_second_set() {
    env()
        .exec(
            r#"
            assert(GetCurrentBindingSet() == 1, "GetCurrentBindingSet() == 1")
            SetBinding("F7", "MOVEFORWARD")
            SaveBindings(2)
            assert(GetCurrentBindingSet() == 2, "GetCurrentBindingSet() == 2")
            LoadBindings(1)
            assert(GetBindingAction("F7") ~= "MOVEFORWARD" and GetCurrentBindingSet() == 2, "GetBindingAction('F7') ~= 'MOVEFORWARD' and GetCurrentBindin")
            LoadBindings(2)
            assert(GetBindingAction("F7") == "MOVEFORWARD", "GetBindingAction('F7') == 'MOVEFORWARD'")
            SaveBindings(1)
            assert(GetCurrentBindingSet() == 1 and GetBindingAction("F7") == "MOVEFORWARD", "GetCurrentBindingSet() == 1 and GetBindingAction('F7') == 'M")
            "#,
        )
        .expect("binding sets");
}
