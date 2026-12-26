//! The seeded action bar fills the pages of the forms.
//! See `docs/specs/spell-usability.md`.
#![cfg(not(feature = "client-ptr"))]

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
#[cfg(any(feature = "client-mists", feature = "client-retail"))]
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

#[cfg(not(any(feature = "client-mists", feature = "client-retail")))]
#[test]
fn a_form_page_is_a_copy_of_the_first_page() {
    // The three stances of the warrior.
    run(
        &player(1),
        r#"
        assert(page(1) ~= EMPTY)
        for number = 7, 9 do assert(page(number) == page(1), page(number)) end
        assert(page(10) == EMPTY and page(2) == EMPTY)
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
