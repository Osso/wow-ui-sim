//! Integration tests for the `C_BarberShop` surface registered in
//! `src/c_api/c_barber_shop.rs`. Exercises every method
//! `Blizzard_BarbershopUI` calls and verifies the event dispatch
//! contract for each side-effect.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{
    BarberShopAlternateFormRace, BarberShopCategory, BarberShopCharacterData, BarberShopOption,
};

const FEATURE_FLAG_MOUNTS: i32 = 16;
const UNIT_SEX_MALE: i32 = 0;
const UNIT_SEX_FEMALE: i32 = 1;

fn seeded_character() -> BarberShopCharacterData {
    BarberShopCharacterData {
        name: "Snorlax".to_string(),
        file_name: "snorlax".to_string(),
        alternate_form_race: Some(BarberShopAlternateFormRace {
            race_id: 22,
            name: "Worgen".to_string(),
            file_name: "worgen".to_string(),
            create_screen_icon_atlas: "raceicon-worgen-male".to_string(),
        }),
        create_screen_icon_atlas: "raceicon-human-male".to_string(),
        sex: UNIT_SEX_MALE,
    }
}

fn seeded_categories() -> Vec<BarberShopCategory> {
    vec![BarberShopCategory {
        name: "Hair".to_string(),
        options: vec![
            BarberShopOption {
                option_id: 31,
                name: "Hair Style".to_string(),
                current_choice_id: Some(102),
            },
            BarberShopOption {
                option_id: 32,
                name: "Hair Color".to_string(),
                current_choice_id: None,
            },
        ],
    }]
}

#[test]
fn namespace_is_present() {
    let env = WowLuaEnv::new().expect("env");
    let ns_type: String = env.eval("return type(C_BarberShop)").unwrap();
    assert_eq!(ns_type, "table");
    let cancel_type: String = env.eval("return type(C_BarberShop.Cancel)").unwrap();
    assert_eq!(cancel_type, "function");
}

#[test]
fn has_customization_feature_defaults_false() {
    let env = WowLuaEnv::new().expect("env");
    let has_feature: bool = env
        .eval("return C_BarberShop.HasCustomizationFeature(16)")
        .unwrap();
    assert!(!has_feature);
}

#[test]
fn has_customization_feature_matches_bitflag() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().barber_shop.feature_flags = FEATURE_FLAG_MOUNTS | 1;
    let has_mounts: bool = env
        .eval("return C_BarberShop.HasCustomizationFeature(16)")
        .unwrap();
    let has_unset: bool = env
        .eval("return C_BarberShop.HasCustomizationFeature(2)")
        .unwrap();
    assert!(has_mounts);
    assert!(!has_unset);
}

#[test]
fn get_current_character_data_defaults_nil() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_BarberShop.GetCurrentCharacterData() == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn get_current_character_data_returns_canonical_shape() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().barber_shop.current_character = Some(seeded_character());
    let (name, sex, alt_race_id, icon_atlas): (String, i32, i32, String) = env
        .eval(
            r#"
            local d = C_BarberShop.GetCurrentCharacterData()
            return d.name, d.sex, d.alternateFormRaceData.raceID, d.createScreenIconAtlas
            "#,
        )
        .unwrap();
    assert_eq!(name, "Snorlax");
    assert_eq!(sex, UNIT_SEX_MALE);
    assert_eq!(alt_race_id, 22);
    assert_eq!(icon_atlas, "raceicon-human-male");
}

#[test]
fn is_viewing_altered_form_reads_state() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().barber_shop.viewing_altered_form = true;
    let viewing: bool = env
        .eval("return C_BarberShop.IsViewingAlteredForm()")
        .unwrap();
    assert!(viewing);
}

#[test]
fn get_viewing_chr_model_returns_nil_when_unset() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_BarberShop.GetViewingChrModel() == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn get_viewing_chr_model_returns_id_when_set() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().barber_shop.viewing_chr_model = Some(2107);
    let model_id: i32 = env
        .eval("return C_BarberShop.GetViewingChrModel()")
        .unwrap();
    assert_eq!(model_id, 2107);
}

#[test]
fn cancel_fires_barber_shop_result_with_false() {
    let env = WowLuaEnv::new().expect("env");
    let success: bool = env
        .eval(
            r#"
            local got
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_RESULT")
            f:SetScript("OnEvent", function(_, _, ok) got = ok end)
            C_BarberShop.Cancel()
            return got
            "#,
        )
        .unwrap();
    assert!(!success);
}

#[test]
fn reset_customization_choices_clears_state_and_fires_event() {
    let env = WowLuaEnv::new().expect("env");
    {
        let mut sim = env.state().borrow_mut();
        sim.barber_shop.choices.insert(31, 100);
        sim.barber_shop.preview = Some(((32, 200), Default::default()));
        sim.barber_shop.has_changes = true;
    }
    let event_count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE")
            f:SetScript("OnEvent", function() count = count + 1 end)
            local force = false
            C_BarberShop.ResetCustomizationChoices(force)
            return count
            "#,
        )
        .unwrap();
    assert_eq!(event_count, 1);
    let sim = env.state().borrow();
    assert!(sim.barber_shop.choices.is_empty());
    assert!(sim.barber_shop.preview.is_none());
    assert!(!sim.barber_shop.has_changes);
}

#[test]
fn apply_customization_choices_keeps_the_preview_and_fires_events() {
    let env = WowLuaEnv::new().expect("env");
    env.exec("C_BarberShop.PreviewCustomizationChoice(31, 555)")
        .unwrap();
    env.state().borrow_mut().barber_shop.has_changes = true;
    let (success, result_log, applied_count): (bool, bool, i32) = env
        .eval(
            r#"
            local result, applied = nil, 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_RESULT")
            f:RegisterEvent("BARBER_SHOP_APPEARANCE_APPLIED")
            f:SetScript("OnEvent", function(_, event, ok)
                if event == "BARBER_SHOP_RESULT" then result = ok
                else applied = applied + 1 end
            end)
            local ret = C_BarberShop.ApplyCustomizationChoices()
            return ret, result, applied
            "#,
        )
        .unwrap();
    assert!(success);
    assert!(result_log);
    assert_eq!(applied_count, 1);
    let sim = env.state().borrow();
    assert_eq!(sim.barber_shop.choices.get(&31).copied(), Some(555));
    assert!(sim.barber_shop.preview.is_none());
    assert!(!sim.barber_shop.has_changes);
}

#[test]
fn cancel_and_reset_go_back_to_the_applied_choices() {
    let env = WowLuaEnv::new().expect("env");
    env.exec("C_BarberShop.SetCustomizationChoice(31, 1) C_BarberShop.ApplyCustomizationChoices()")
        .unwrap();
    for leave in ["Cancel()", "ResetCustomizationChoices()"] {
        env.exec(&format!(
            r#"
            C_BarberShop.SetCustomizationChoice(31, 2)
            C_BarberShop.SetCustomizationChoice(32, 3)
            C_BarberShop.PreviewCustomizationChoice(33, 4)
            assert(C_BarberShop.HasAnyChanges())
            C_BarberShop.{leave}
            assert(not C_BarberShop.HasAnyChanges())
            "#
        ))
        .unwrap();
        let sim = env.state().borrow();
        let kept: Vec<_> = sim.barber_shop.choices.iter().collect();
        assert_eq!(kept, [(&31, &1)], "{leave}");
        assert!(sim.barber_shop.preview.is_none(), "{leave}");
    }
}

#[test]
fn has_any_changes_reads_state() {
    let env = WowLuaEnv::new().expect("env");
    let initial: bool = env.eval("return C_BarberShop.HasAnyChanges()").unwrap();
    assert!(!initial);
    env.state().borrow_mut().barber_shop.has_changes = true;
    let dirty: bool = env.eval("return C_BarberShop.HasAnyChanges()").unwrap();
    assert!(dirty);
}

#[test]
fn get_available_customizations_returns_zero_values_on_fill_miss() {
    // VERIFIED (retail-ui85 answer:5): fill failure returns ZERO Lua
    // values (not nil). Arity test.
    let env = WowLuaEnv::new().expect("env");
    let arity: i32 = env
        .eval("return select('#', C_BarberShop.GetAvailableCustomizations())")
        .unwrap();
    assert_eq!(arity, 0);
}

#[test]
fn get_available_customizations_returns_seeded_categories() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .barber_shop
        .available_customizations = Some(seeded_categories());
    let (count, name, option_id, second_choice_nil): (i32, String, i32, bool) = env
        .eval(
            r#"
            local cats = C_BarberShop.GetAvailableCustomizations()
            return #cats, cats[1].name, cats[1].options[1].optionID, cats[1].options[2].currentChoice == nil
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(name, "Hair");
    assert_eq!(option_id, 31);
    assert!(second_choice_nil);
}

#[test]
fn set_customization_choice_writes_state_and_fires_cost_update() {
    let env = WowLuaEnv::new().expect("env");
    let event_count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_COST_UPDATE")
            f:SetScript("OnEvent", function() count = count + 1 end)
            C_BarberShop.SetCustomizationChoice(31, 700)
            return count
            "#,
        )
        .unwrap();
    assert_eq!(event_count, 1);
    let sim = env.state().borrow();
    assert_eq!(sim.barber_shop.choices.get(&31).copied(), Some(700));
    assert!(sim.barber_shop.has_changes);
}

#[test]
fn clear_preview_choices_restores_the_choices_before_the_preview() {
    for clear_saved in [false, true] {
        let env = WowLuaEnv::new().expect("env");
        env.exec(&format!(
            "C_BarberShop.SetCustomizationChoice(1, 10)
            C_BarberShop.PreviewCustomizationChoice(1, 11)
            C_BarberShop.PreviewCustomizationChoice(2, 20)
            C_BarberShop.ClearPreviewChoices({clear_saved})"
        ))
        .unwrap();
        let sim = env.state().borrow();
        assert!(sim.barber_shop.preview.is_none());
        assert_eq!(sim.barber_shop.choices, [(1, 10)].into());
        assert!(sim.barber_shop.has_changes);
    }
}

#[test]
fn a_set_choice_keeps_only_the_preview_of_the_same_choice() {
    let env = WowLuaEnv::new().expect("env");
    env.exec(
        "C_BarberShop.PreviewCustomizationChoice(1, 11)
        C_BarberShop.SetCustomizationChoice(1, 11)
        C_BarberShop.PreviewCustomizationChoice(2, 20)
        C_BarberShop.SetCustomizationChoice(3, 30)",
    )
    .unwrap();
    let sim = env.state().borrow();
    assert!(sim.barber_shop.preview.is_none());
    assert_eq!(sim.barber_shop.choices, [(1, 11), (3, 30)].into());
}

#[test]
fn preview_customization_choice_changes_the_look_but_not_has_changes() {
    let env = WowLuaEnv::new().expect("env");
    env.eval::<()>("C_BarberShop.PreviewCustomizationChoice(40, 99)")
        .unwrap();
    let sim = env.state().borrow();
    assert_eq!(sim.barber_shop.choices.get(&40).copied(), Some(99));
    assert!(!sim.barber_shop.has_changes);
}

/// Retail, PTR and Forever mark only choices that are new in the client catalog.
#[test]
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
fn marked_choices_are_seen_after_save() {
    let env = WowLuaEnv::new().expect("env");
    env.exec(
        "C_BarberShop.MarkCustomizationChoiceAsSeen(101)
        C_BarberShop.MarkCustomizationChoiceAsSeen(102)
        C_BarberShop.MarkCustomizationOptionAsSeen(31)",
    )
    .unwrap();
    assert!(env.state().borrow().barber_shop.seen_choices.is_empty());
    env.exec("C_BarberShop.SaveSeenChoices()").unwrap();
    let sim = env.state().borrow();
    assert_eq!(sim.barber_shop.seen_choices, [101, 102].into());
}

#[test]
fn camera_zoom_round_trips_through_state() {
    let env = WowLuaEnv::new().expect("env");
    env.eval::<()>("C_BarberShop.SetCameraZoomLevel(3, false)")
        .unwrap();
    let zoom: f64 = env
        .eval("return C_BarberShop.GetCurrentCameraZoom()")
        .unwrap();
    assert!((zoom - 3.0).abs() < 1e-6);
    env.eval::<()>("C_BarberShop.ZoomCamera(0.5)").unwrap();
    let zoom_after: f64 = env
        .eval("return C_BarberShop.GetCurrentCameraZoom()")
        .unwrap();
    assert!((zoom_after - 3.5).abs() < 1e-6);
}

#[test]
fn rotate_and_reset_camera_fire_camera_event() {
    let env = WowLuaEnv::new().expect("env");
    let count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_CAMERA_VALUES_UPDATED")
            f:SetScript("OnEvent", function() count = count + 1 end)
            C_BarberShop.RotateCamera(45)
            C_BarberShop.ResetCameraRotation()
            return count
            "#,
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn set_viewing_altered_form_writes_state_and_fires_force_update() {
    let env = WowLuaEnv::new().expect("env");
    let count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE")
            f:SetScript("OnEvent", function() count = count + 1 end)
            C_BarberShop.SetViewingAlteredForm(true)
            return count
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert!(env.state().borrow().barber_shop.viewing_altered_form);
}

/// 189 is a model of each client.
#[test]
fn a_new_viewed_model_fires_the_camera_event() {
    let env = WowLuaEnv::new().expect("env");
    let view = "C_BarberShop.SetViewingChrModel(189); return C_BarberShop.GetViewingChrModel()";
    assert_eq!(env.eval::<Option<i32>>(view).unwrap(), None);
    env.state().borrow_mut().barber_shop.current_character = Some(seeded_character());
    env.exec(
        r#"
        local count = 0
        local f = CreateFrame("Frame")
        f:RegisterEvent("BARBER_SHOP_CAMERA_VALUES_UPDATED")
        f:SetScript("OnEvent", function() count = count + 1 end)
        local function View(model, expected, events)
            C_BarberShop.SetViewingChrModel(model)
            assert(C_BarberShop.GetViewingChrModel() == expected)
            assert(count == events, count)
        end
        View(189, 189, 1)
        View(189, 189, 1)
        View(nil, nil, 2)
        View(nil, nil, 2)
        "#,
    )
    .unwrap();
}

#[test]
fn set_model_dress_state_writes_field() {
    let env = WowLuaEnv::new().expect("env");
    env.eval::<()>("C_BarberShop.SetModelDressState(true)")
        .unwrap();
    assert!(env.state().borrow().barber_shop.model_dressed);
    env.eval::<()>("C_BarberShop.SetModelDressState(false)")
        .unwrap();
    assert!(!env.state().borrow().barber_shop.model_dressed);
}

#[test]
fn set_camera_distance_offset_writes_field() {
    let env = WowLuaEnv::new().expect("env");
    env.eval::<()>("C_BarberShop.SetCameraDistanceOffset(1.25)")
        .unwrap();
    let offset = env.state().borrow().barber_shop.camera_distance_offset;
    assert!((offset - 1.25).abs() < 1e-6);
}

#[test]
fn randomize_customization_choices_fires_force_update() {
    let env = WowLuaEnv::new().expect("env");
    let count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE")
            f:SetScript("OnEvent", function() count = count + 1 end)
            C_BarberShop.RandomizeCustomizationChoices()
            return count
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn set_selected_sex_updates_character_and_fires_camera_event() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().barber_shop.current_character = Some(seeded_character());
    let count: i32 = env
        .eval(
            r#"
            local count = 0
            local f = CreateFrame("Frame")
            f:RegisterEvent("BARBER_SHOP_CAMERA_VALUES_UPDATED")
            f:SetScript("OnEvent", function() count = count + 1 end)
            C_BarberShop.SetSelectedSex(1)
            return count
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    let sim = env.state().borrow();
    let sex = sim.barber_shop.current_character.as_ref().unwrap().sex;
    assert_eq!(sex, UNIT_SEX_FEMALE);
}

#[test]
fn set_selected_sex_when_no_character_does_not_panic() {
    let env = WowLuaEnv::new().expect("env");
    env.eval::<()>("C_BarberShop.SetSelectedSex(1)").unwrap();
    assert!(env.state().borrow().barber_shop.current_character.is_none());
}

/// The chair of a Human male on the client catalog (answer 356).
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod client_catalog {
    use super::*;
    use std::collections::BTreeMap;

    const WARRIOR: i32 = 1;
    const DEATH_KNIGHT: i32 = 6;
    /// Face 20 permits the Death Knight skin 13, face 21 does not.
    const WORN: [(u32, u32); 3] = [(10, 21), (463, 4134), (525, 5056)];

    const HELPERS: &str = r#"
        api = C_BarberShop
        function Look(optionID)
            for _, category in ipairs(api.GetAvailableCustomizations()) do
                for _, option in ipairs(category.options) do
                    if option.id == optionID then
                        return option.choices[option.currentChoiceIndex].id
                    end
                end
            end
        end
    "#;

    fn seated(class: i32) -> WowLuaEnv {
        let env = WowLuaEnv::new().expect("env");
        {
            let mut sim = env.state().borrow_mut();
            sim.player.race_index = 0;
            sim.player.class_index = class;
            sim.barber_shop.current_character = Some(seeded_character());
            sim.customization_selections
                .insert((1, 0), BTreeMap::from(WORN));
        }
        env.exec(HELPERS).unwrap();
        env
    }

    /// The host only sends the event; nobody supplies a character.
    #[test]
    fn the_open_event_seats_the_player() {
        let env = WowLuaEnv::new().expect("env");
        {
            let mut sim = env.state().borrow_mut();
            sim.player.race_index = 1;
            sim.player.sex = 3;
        }
        env.exec(
            r#"
            local seen
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("BARBER_SHOP_OPEN")
            frame:SetScript("OnEvent", function()
                seen = C_BarberShop.GetCurrentCharacterData()
            end)
            A_Admin.FireEvent("BARBER_SHOP_OPEN")
            assert(seen.name == "Orc" and seen.fileName == "Orc" and seen.sex == 1)
            assert(seen.createScreenIconAtlas == "raceicon128-orc-female")
            assert(#C_BarberShop.GetAvailableCustomizations() > 0)
            A_Admin.FireEvent("BARBER_SHOP_CLOSE")
            assert(C_BarberShop.GetCurrentCharacterData() == nil)
            "#,
        )
        .unwrap();
    }

    #[test]
    #[cfg(not(feature = "client-wowforever"))]
    fn an_earthen_player_has_a_chair() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            A_Admin.SetPlayerRace(14)
            A_Admin.FireEvent("BARBER_SHOP_OPEN")
            assert(C_BarberShop.GetCurrentCharacterData().fileName == "EarthenDwarf")
            assert(#C_BarberShop.GetAvailableCustomizations() > 0)
            "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-wowforever"))]
    const WARLOCK: i32 = 9;
    const DRUID: i32 = 11;
    const BEAR_FORM_SPELL: u32 = 5487;
    const CAT_FORM_SPELL: u32 = 768;
    /// The race must have bear and cat looks on each client; Forever has them only for night elves
    /// and tauren.
    const NIGHT_ELF: usize = 3;
    const BEAR_FORM: &str = r#"
        function Forms()
            local forms = {}
            for index, category in ipairs(api.GetAvailableCustomizations()) do
                if category.chrModelID then forms[category.chrModelID] = index end
            end
            return forms
        end
        function Bear() return api.GetAvailableCustomizations()[Forms()[189]] end
    "#;

    fn queued(env: &WowLuaEnv, name: &str) -> usize {
        let sim = env.state().borrow();
        let events = sim.events.pending().iter();
        events.filter(|event| event.name == name).count()
    }

    #[test]
    fn a_druid_has_a_category_for_each_known_form() {
        let env = seated(DRUID);
        env.exec(BEAR_FORM).unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.player.level = 1;
            sim.known_spells.clear();
        }
        env.exec("assert(Forms()[189] == nil)").unwrap();
        env.state()
            .borrow_mut()
            .known_spells
            .insert(BEAR_FORM_SPELL);
        env.exec(
            r#"
            assert(Forms()[189] > 1)
            local bear = Bear()
            assert(bear.id == 6 and bear.spellShapeshiftFormID == 5)
            assert(bear.needsNativeFormCategory and not bear.subcategory)
            assert(#bear.options == 0, #bear.options)
            assert(Look(10) == 21)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn the_features_of_the_chair_select_the_forms() {
        let env = seated(DRUID);
        env.exec(BEAR_FORM).unwrap();
        let features = |flags: i32| {
            let mut sim = env.state().borrow_mut();
            sim.known_spells.insert(BEAR_FORM_SPELL);
            sim.barber_shop.feature_flags = flags;
        };
        features(2);
        env.exec("assert(Bear().needsNativeFormCategory == false)")
            .unwrap();
        features(64);
        env.exec("assert(Forms()[189] == nil)").unwrap();
    }

    /// The tables put the options of the cat into the category of its form, and those of the bear
    /// into the category "Face".
    #[test]
    fn a_viewed_form_comes_first_and_the_list_has_its_options() {
        let env = seated(DRUID);
        env.exec(BEAR_FORM).unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.player.race_index = NIGHT_ELF;
            sim.known_spells.extend([BEAR_FORM_SPELL, CAT_FORM_SPELL]);
        }
        env.exec(
            r#"
            api.SetViewingShapeshiftForm(5)
            assert(api.GetViewingChrModel() == 189)
            local bear, face = unpack(api.GetAvailableCustomizations())
            assert(bear.chrModelID == 189 and #bear.options == 0)
            assert(face.id == 2 and face.chrModelID == nil)
            assert(face.options[1].id == 901, "the body of the race is still listed")
            "#,
        )
        .unwrap();
        let update = "BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE";
        assert_eq!(queued(&env, update), 1);
        env.exec("api.SetViewingShapeshiftForm(5)").unwrap();
        assert_eq!(queued(&env, update), 1);
        env.exec(
            r#"
            api.SetViewingShapeshiftForm(1)
            local cat = api.GetAvailableCustomizations()[1]
            assert(cat.id == 7 and cat.chrModelID == 190 and #cat.options == 0)
            local count = 0
            for _, category in ipairs(api.GetAvailableCustomizations()) do
                if category.id == 7 and category.chrModelID == nil then
                    count = count + 1
                    assert(#category.options > 0)
                end
            end
            assert(count == 1, count)
            api.SetViewingShapeshiftForm(nil)
            assert(api.GetAvailableCustomizations()[1].chrModelID == nil)
            assert(Look(901) == nil)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn an_unknown_model_keeps_the_viewed_one_and_an_unknown_form_clears_it() {
        let env = seated(WARRIOR);
        env.exec(
            r#"
            api.SetViewingShapeshiftForm(5)
            assert(api.GetViewingChrModel() == 189)
            api.SetViewingChrModel(900)
            assert(api.GetViewingChrModel() == 189)
            api.SetViewingShapeshiftForm(999)
            assert(api.GetViewingChrModel() == nil)
            "#,
        )
        .unwrap();
    }

    #[test]
    fn a_warrior_has_no_forms() {
        let env = seated(WARRIOR);
        env.exec(BEAR_FORM).unwrap();
        env.exec("assert(next(Forms()) == nil)").unwrap();
    }

    #[test]
    #[cfg(not(feature = "client-wowforever"))]
    fn a_warlock_has_the_categories_of_the_demons() {
        let env = seated(WARLOCK);
        env.exec(BEAR_FORM).unwrap();
        env.exec(
            r#"
            local count = 0
            for _ in pairs(Forms()) do count = count + 1 end
            assert(count == 9, count)
            "#,
        )
        .unwrap();
    }

    fn has_changes(env: &WowLuaEnv) -> bool {
        env.state().borrow().barber_shop.has_changes
    }

    #[test]
    fn a_choice_that_is_not_valid_changes_nothing() {
        let env = seated(WARRIOR);
        env.exec(
            r#"
            local events = 0
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("BARBER_SHOP_COST_UPDATE")
            frame:SetScript("OnEvent", function() events = events + 1 end)
            api.SetCustomizationChoice(463, 4534)
            api.SetCustomizationChoice(463, 99999999)
            assert(Look(463) == 4134 and events == 2, "Death Knight eyes")
            "#,
        )
        .unwrap();
        assert!(!has_changes(&env));
        env.exec("api.SetCustomizationChoice(463, 4129); assert(Look(463) == 4129)")
            .unwrap();
        assert!(has_changes(&env));
    }

    #[test]
    fn a_set_choice_restores_the_preview_of_another_choice() {
        seated(WARRIOR)
            .exec(
                r#"
                api.PreviewCustomizationChoice(463, 4129)
                assert(Look(463) == 4129)
                api.PreviewCustomizationChoice(525, 5057)
                assert(Look(463) == 4134 and Look(525) == 5057)
                api.SetCustomizationChoice(463, 4130)
                assert(Look(463) == 4130 and Look(525) == 5056)
                api.PreviewCustomizationChoice(525, 5058)
                api.SetCustomizationChoice(525, 5058)
                api.ClearPreviewChoices(false)
                assert(Look(463) == 4130 and Look(525) == 5058)
                "#,
            )
            .unwrap();
    }

    /// INFERRED: a choice counts as valid when only a required choice is missing.
    #[test]
    fn a_choice_with_a_required_choice_selects_the_required_one() {
        seated(DEATH_KNIGHT)
            .exec(
                r#"
                api.SetCustomizationChoice(9, 13)
                local face = Look(10)
                assert(Look(9) == 13 and (face == 20 or face == 22 or face == 31), face)
                "#,
            )
            .unwrap();
    }

    #[test]
    fn randomize_changes_the_look_with_valid_choices() {
        let env = seated(WARRIOR);
        env.exec(
            r#"
            local faces, count = {}, 0
            for _ = 1, 30 do
                api.RandomizeCustomizationChoices()
                local face, eyes = Look(10), Look(463)
                if not faces[face] then faces[face] = true; count = count + 1 end
                assert(eyes >= 4126 and eyes <= 4144, eyes)
            end
            assert(count > 1, "30 rolls gave one face")
            "#,
        )
        .unwrap();
        env.exec("api.ResetCustomizationChoices(); assert(Look(10) == 21)")
            .unwrap();
        assert!(!has_changes(&env));
    }

    /// The reward of a finished quest is a new choice.
    #[test]
    #[cfg(feature = "client-retail")]
    fn a_new_choice_is_seen_after_mark_and_save() {
        let env = seated(WARRIOR);
        let seen = || env.state().borrow().barber_shop.seen_choices.clone();
        env.state()
            .borrow_mut()
            .quest_log_entries
            .completed_quest_ids
            .insert(69348);
        env.exec("api.MarkCustomizationChoiceAsSeen(101); api.MarkCustomizationOptionAsSeen(1610)")
            .unwrap();
        assert!(seen().is_empty());
        env.exec("api.SaveSeenChoices()").unwrap();
        assert!(seen().contains(&19596) && !seen().contains(&101));
    }
}
