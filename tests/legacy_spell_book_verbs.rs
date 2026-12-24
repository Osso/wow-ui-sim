//! Drag and shift-click in the original spell book of Mists, Vanilla and TBC, which name a
//! spell by its slot in the legacy book.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::CursorInfo;

/// Vanilla and TBC have the profession spells in General, `C_SpellBook` does not.
#[cfg(not(feature = "client-mists"))]
const SPELL: (&str, u32) = ("Blacksmithing", 2018);
#[cfg(feature = "client-mists")]
const SPELL: (&str, u32) = ("Auto Attack", 6603);

const HELPERS: &str = r#"
    A_Admin.LearnSpell(2018)
    ToggleSpellBook("spell")
    -- The button of the spell, on the page that shows it.
    function bookButton(name)
        local slot = 1
        while assert(GetSpellBookItemName(slot, "spell"), name) ~= name do slot = slot + 1 end
        for _ = 2, math.ceil(slot / SPELLS_PER_PAGE) do SpellBookNextPageButton:Click() end
        for index = 1, SPELLS_PER_PAGE do
            local button = _G["SpellButton" .. index]
            if SpellBook_GetSpellBookSlot(button) == slot then return button end
        end
        error("no button for " .. name)
    end
"#;

fn book_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(HELPERS).unwrap();
    env
}

/// Shift-click the button of the spell with an open chat edit box and read its text.
fn shift_clicked_text(env: &WowLuaEnv) -> String {
    let (name, _) = SPELL;
    env.eval(&format!(
        r#"
        ChatFrameUtil.ActivateChat(ChatFrame1EditBox)
        ChatFrame1EditBox:SetText("")
        A_Admin.SetShiftKeyDown(true)
        bookButton("{name}"):Click("LeftButton")
        return ChatFrame1EditBox:GetText()
        "#
    ))
    .unwrap()
}

#[test]
fn a_dragged_spell_book_spell_is_on_the_cursor() {
    let env = book_env();
    let (name, spell_id) = SPELL;
    env.exec(&format!(
        r#"local button = bookButton("{name}"); button:GetScript("OnDragStart")(button)"#
    ))
    .unwrap();
    let cursor = env.state().borrow().cursor_item.clone();
    assert!(
        matches!(cursor, Some(CursorInfo::Spell { spell_id: held }) if held == spell_id),
        "{cursor:?}"
    );
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_shift_clicked_spell_book_spell_puts_its_link_in_the_chat_edit_box() {
    let env = book_env();
    let (name, spell_id) = SPELL;
    let text = shift_clicked_text(&env);
    let link = format!("|Hspell:{spell_id}|h[{name}]|h");
    assert!(text.contains(&link), "{text}");
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_shift_clicked_spell_with_a_trade_skill_link_puts_that_link_in_the_chat_edit_box() {
    let env = book_env();
    let (_, spell_id) = SPELL;
    let supplied = "|cffffd000|Htrade:1|h[Supplied]|h|r";
    env.state()
        .borrow_mut()
        .spell_trade_skill_links
        .insert(spell_id, supplied.into());
    assert_eq!(shift_clicked_text(&env), supplied);
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
