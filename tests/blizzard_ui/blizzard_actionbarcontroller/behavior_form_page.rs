//! The stock main bar shows the page of the active form.
//! See `docs/specs/shapeshift-forms.md`.

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

const CAT_FORM: u32 = 768;

fn click_cat_form(env: &WowLuaEnv) {
    let index = {
        let sim = env.state().borrow();
        let mut forms = sim.shapeshift_forms.iter();
        forms.position(|form| form.spell_id == CAT_FORM)
    };
    let index = index.expect("a druid has Cat Form") + 1;
    env.exec(&format!("CastShapeshiftForm({index})"))
        .expect("change the form");
    env.fire_on_update(0.05).expect("next frame");
}

fn become_druid(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPlayerLevel(60) A_Admin.SetPlayerClass(11)")
        .expect("become a druid");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_main_bar_shows_the_page_of_the_form() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

    test_timeout! {
    with_blizzard_addon_startup_shape(&["Blizzard_ActionBarController"], &[], |env, _loaded| {
        become_druid(env);
        env.exec(
            r#"
            function check_page(expected)
                local page = MainActionBar:GetAttribute("actionpage")
                local slot = ActionButton1.action
                assert(page == expected and slot == expected * 12 - 11, page .. " " .. slot)
            end
            "#,
        )
        .unwrap();
        click_cat_form(env);
        env.exec("check_page(7) C_ActionBar.SetActionBarPage(2) check_page(2)")
            .expect("the page of the form, then the page of the user");
        env.exec("C_ActionBar.SetActionBarPage(1) check_page(7)")
            .expect("page one shows the form again");
        click_cat_form(env);
        env.exec("check_page(1)").expect("no form");
    });
    }
}

#[cfg(feature = "client-wrath")]
#[test]
fn the_bonus_bar_shows_the_page_of_the_form() {
    let env = common::action_bar_fixture::wrath_env();
    become_druid(&env);
    env.exec("assert(not BonusActionBarFrame:IsShown())")
        .unwrap();
    click_cat_form(&env);
    env.exec(
        r#"
        assert(BonusActionBarFrame:IsShown())
        assert(ActionButton_CalculateAction(BonusActionButton1) == 73)
        "#,
    )
    .expect("the bonus bar has the page of the form");
    click_cat_form(&env);
    for _ in 0..4 {
        env.fire_on_update(0.1).expect("slide");
    }
    env.exec("assert(not BonusActionBarFrame:IsShown())")
        .expect("the bonus bar slides away without a form");
}
