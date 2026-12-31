//! The seeded action bar fills the pages of the forms.
//! See `docs/specs/spell-usability.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

const PAGE: &str = r#"
    function page(number)
        local spells = {}
        for slot = number * 12 - 11, number * 12 do
            local _, id = GetActionInfo(slot)
            table.insert(spells, tostring(id))
        end
        return " " .. table.concat(spells, " ") .. " "
    end
    function has(number, spell) return page(number):find(" " .. spell .. " ") ~= nil end
    EMPTY = (" nil"):rep(12) .. " "
"#;

fn player(class: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, PAGE);
    run(
        &env,
        &format!("A_Admin.SetPlayerLevel(60) A_Admin.SetPlayerClass({class})"),
    );
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("action bar script");
}

/// Ferocious Bite belongs to Cat Form, Mangle to Bear Form.
#[cfg(any(
    feature = "client-mists",
    feature = "client-retail",
    feature = "client-ptr"
))]
#[test]
fn a_form_page_has_the_spells_of_the_client_data() {
    run(
        &player(11),
        r#"
        assert(has(7, 22568) and not has(7, 33917), page(7))
        assert(has(9, 33917) and not has(9, 22568), page(9))
        "#,
    );
}

/// Enrage belongs to Bear Form.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_forever_form_page_has_the_spells_of_the_client_data() {
    run(
        &player(11),
        r#"
        assert(has(9, 5229) and not has(7, 5229), page(9))
        assert(page(7) ~= EMPTY and page(7) ~= page(1), page(7))
        "#,
    );
}

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
))]
#[test]
fn a_form_page_is_a_copy_of_the_first_page() {
    // Cat Form has page 7, Bear Form page 9.
    run(
        &player(11),
        r#"
        assert(page(1) ~= EMPTY)
        assert(page(7) == page(1) and page(9) == page(1), page(7))
        assert(page(8) == EMPTY and page(2) == EMPTY)
        "#,
    );
}

#[test]
fn a_class_without_form_pages_has_only_the_first_page() {
    run(
        &player(8),
        "for number = 2, 10 do assert(page(number) == EMPTY, page(number)) end",
    );
}

#[test]
fn a_changed_bar_keeps_its_form_pages() {
    let env = player(8);
    run(
        &env,
        r#"
        A_Admin.SetActionSlot(100, 853)
        local before = page(1)
        A_Admin.SetPlayerClass(11)
        assert(page(1) == before and page(7) == EMPTY and has(9, 853))
        "#,
    );
}

/// A class with a stance page: the monk on Mists, else the warrior.
const STANCE_CLASS: i32 = if cfg!(feature = "client-mists") {
    10
} else {
    1
};

#[test]
fn a_stance_does_not_hide_a_changed_bar() {
    let env = player(8);
    run(
        &env,
        &format!(
            r#"
            A_Admin.SetActionSlot(1, 853)
            A_Admin.SetPlayerClass({STANCE_CLASS})
            assert(has(1, 853) and page(7) == EMPTY, page(7))
            assert(C_ActionBar.GetBonusBarOffset() == 0, "the main bar shows page 1")
            "#
        ),
    );
    // The stances of Retail and PTR have no page.
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        return;
    }
    run(
        &env,
        r#"
        A_Admin.SetActionSlot(73, 853)
        A_Admin.SetPlayerLevel(59)
        assert(C_ActionBar.GetBonusBarOffset() == 1, "the stance page has an action")
        "#,
    );
}

#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn a_seeded_bar_starts_in_the_stance() {
    run(
        &player(STANCE_CLASS),
        "assert(page(7) ~= EMPTY and C_ActionBar.GetBonusBarOffset() == 1)",
    );
}

/// A new monk knows Jab only, which has no slot on the page of the stance.
#[cfg(feature = "client-mists")]
#[test]
fn a_new_monk_sees_page_1() {
    let env = player(STANCE_CLASS);
    run(
        &env,
        r#"
        A_Admin.SetPlayerClass(11)
        assert(page(7) ~= EMPTY, "the page of the class before")
        A_Admin.SetPlayerLevel(1)
        A_Admin.SetPlayerClass(10)
        assert(has(1, 100780) and page(7) == EMPTY, page(7))
        assert(C_ActionBar.GetBonusBarOffset() == 0)
        "#,
    );
}
