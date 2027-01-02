use crate::lua_api::WowLuaEnv;

#[test]
fn profession_specialization_text_is_keyed_by_path_perk_and_config() {
    let env = WowLuaEnv::new().unwrap();
    if cfg!(feature = "client-retail") {
        env.exec(RETAIL_PROFESSION_TEXT).unwrap();
    }
    env.exec(PROFESSION_TEXT).unwrap();
}

#[test]
fn profession_specialization_reminder_observes_live_points_for_the_requested_line() {
    WowLuaEnv::new().unwrap().exec(PROFESSION_POINTS).unwrap();
}

const RETAIL_PROFESSION_TEXT: &str = r#"
    local api = C_ProfSpecs
    assert(api.GetDescriptionForPath(23721):find("axe, picks, and polearms", 1, true))
    assert(api.GetDescriptionForPath(23722):find("maces and hammers", 1, true))
    assert(api.GetDescriptionForPerk(19481) == "Non-combat potions last longer.")
    assert(api.GetDescriptionForPerk(19451) == "Gain 5% Breakthrough chance with Potion Experimentation.")
    assert(api.GetDescriptionForPath(19481) == "")
    assert(api.GetDescriptionForPerk(23721) == "")
"#;

const PROFESSION_TEXT: &str = r#"
    local api = C_ProfSpecs
    A_Admin.SetProfessionSpecPresentation([=[{
        "pathDescriptions": {"51001":"Plate armor", "51002":"Toolmaking"},
        "perkDescriptions": {"52001":"Adds skill", "52002":"Adds ingenuity"},
        "sources": [
            {"pathId":51001,"configId":100,"text":"Spend 10 points"},
            {"pathId":51001,"configId":101,"text":"Learn the parent path"},
            {"pathId":51002,"configId":100,"text":"Spend 5 points"}
        ]
    }]=])
    assert(api.GetDescriptionForPath(51001) == "Plate armor")
    assert(api.GetDescriptionForPath(51002) == "Toolmaking")
    assert(api.GetDescriptionForPath(51003) == "")
    assert(api.GetDescriptionForPerk(52001) == "Adds skill")
    assert(api.GetDescriptionForPerk(52002) == "Adds ingenuity")
    assert(api.GetDescriptionForPerk(52003) == "")
    assert(api.GetSourceTextForPath(51001, 100) == "Spend 10 points")
    assert(api.GetSourceTextForPath(51001, 101) == "Learn the parent path")
    assert(api.GetSourceTextForPath(51002, 100) == "Spend 5 points")
    assert(api.GetSourceTextForPath(51002, 101) == "")
    assert(not pcall(api.GetDescriptionForPath, nil))
    assert(not pcall(api.GetDescriptionForPerk, nil))
    assert(not pcall(api.GetSourceTextForPath, 51001, nil))
"#;

const PROFESSION_POINTS: &str = r#"
    local show = C_ProfSpecs.ShouldShowPointsReminderForSkillLine
    assert(not pcall(show, nil))
    local function supply(quantity)
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":2786,"quantity":' .. quantity ..
            ',"maxQuantity":0,"quantityEarnedThisWeek":0,"maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false}')
    end
    A_Admin.SetProfessionSpecReminderInputs(2872, true, true)
    supply(4)
    assert(show(2872) == false)
    supply(5)
    assert(show(2872) == true)
    assert(show(2874) == false)
    A_Admin.SetProfessionSpecReminderInputs(2872, false, true)
    assert(show(2872) == false)
    A_Admin.SetProfessionSpecReminderInputs(2872, true, false)
    assert(show(2872) == false)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn mentorship_projects_policy_and_distinguishes_newcomer_from_restriction() {
    WowLuaEnv::new().unwrap().exec(MENTORSHIP).unwrap();
}

#[cfg(feature = "client-retail")]
const MENTORSHIP: &str = r#"
    local api = C_PlayerMentorship
    assert(api.GetMentorLevelRequirement() == 90 and api.GetMentorRequirements()[1] == 978)
    A_Admin.SetPlayerMentorship([=[{
        "level":80,"requiredAchievements":[12544,18976],"optionalAchievements":[18706,40938],
        "optionalCompletionCount":1,"newcomer":false,"restricted":false
    }]=])
    local required, optional, count = api.GetMentorRequirements()
    assert(api.GetMentorLevelRequirement() == 80)
    assert(#required == 2 and required[1] == 12544 and required[2] == 18976)
    assert(#optional == 2 and optional[1] == 18706 and optional[2] == 40938 and count == 1)
    assert(api.IsActivePlayerConsideredNewcomer() == false and api.IsMentorRestricted() == false)
    A_Admin.SetPlayerMentorship([=[{
        "level":90,"requiredAchievements":[40938],"optionalAchievements":[12544,18976,18706],
        "optionalCompletionCount":2,"newcomer":true,"restricted":true
    }]=])
    required, optional, count = api.GetMentorRequirements()
    assert(api.GetMentorLevelRequirement() == 90)
    assert(#required == 1 and required[1] == 40938)
    assert(#optional == 3 and optional[1] == 12544 and optional[2] == 18976 and optional[3] == 18706 and count == 2)
    assert(api.IsActivePlayerConsideredNewcomer() == true and api.IsMentorRestricted() == true)
    A_Admin.SetPlayerMentorship('{"newcomer":false,"restricted":true}')
    assert(api.IsActivePlayerConsideredNewcomer() == false and api.IsMentorRestricted() == true)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn toy_box_search_and_bulk_filters_update_the_same_displayed_catalog() {
    WowLuaEnv::new().unwrap().exec(TOY_FILTERS).unwrap();
}

#[cfg(feature = "client-retail")]
const TOY_FILTERS: &str = r#"
    local api = C_ToyBox
    local storeFilter = Enum.BattlePetSources.PetStore + 1
    local dropFilter = Enum.BattlePetSources.Drop + 1
    A_Admin.SetToyBoxCategories(166779, storeFilter, 8)
    A_Admin.SetToyBoxCategories(13379, dropFilter, 1)
    local function expect_only(itemID)
        assert(api.GetNumFilteredToys() == 1)
        assert(api.GetToyFromIndex(1) == itemID and api.GetToyFromIndex(2) == -1)
    end
    api.SetFilterString("bEaCoN")
    expect_only(166779)
    api.SetFilterString("flaming fire")
    expect_only(13379)
    api.SetAllSourceTypeFilters(false)
    assert(api.GetNumFilteredToys() == 0 and not api.IsSourceTypeFilterChecked(dropFilter))
    api.SetAllSourceTypeFilters(true)
    expect_only(13379)
    api.SetAllExpansionTypeFilters(false)
    assert(api.GetNumFilteredToys() == 0 and not api.IsExpansionTypeFilterChecked(1))
    api.SetAllExpansionTypeFilters(true)
    expect_only(13379)
    api.SetExpansionTypeFilter(1, false)
    assert(api.GetNumFilteredToys() == 0)
    api.SetFilterString("bEaCoN")
    expect_only(166779)
    api.SetSourceTypeFilter(storeFilter, false)
    assert(api.GetNumFilteredToys() == 0)
    assert(not C_ToyBoxInfo.IsUsingDefaultFilters())
    api.SetAllSourceTypeFilters(true)
    expect_only(166779)
    assert(not api.IsExpansionTypeFilterChecked(1))
    C_ToyBoxInfo.SetDefaultFilters()
    assert(C_ToyBoxInfo.IsUsingDefaultFilters())
    expect_only(166779)
    api.SetFilterString("")
    assert(api.GetNumFilteredToys() > 1)
"#;
