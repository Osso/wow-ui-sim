use super::test_support::*;
use super::*;
use crate::iced_app::Message;
use iced_runtime::Action;
use iced_runtime::futures::futures::StreamExt;
use wow_ui_sim::screen::ScreenKind;

#[cfg(feature = "client-mists")]
#[test]
fn mists_game_menu_exit_button_click_requests_runtime_exit() {
    let mut app = build_test_app(ScreenKind::Game);
    load_blizzard_game_ui_for_mouse_test(&app);
    app.env
        .borrow()
        .exec("ToggleGameMenu()")
        .expect("GameMenuFrame should open");
    app.env
        .borrow()
        .exec(
            r#"
            for button in GameMenuFrame.buttonPool:EnumerateActive() do
                if button:GetText() == EXIT_GAME then
                    button:Click()
                    return
                end
            end
            error("Exit Game button missing")
            "#,
        )
        .expect("Exit Game button click should run");

    let exit_task = app.update(Message::FpsTick);
    assert_task_exits(exit_task, "Exit Game click should request runtime exit");
}

#[cfg(feature = "client-mists")]
fn assert_task_exits(task: iced::Task<Message>, context: &str) {
    let mut stream =
        iced_runtime::task::into_stream(task).expect("task should create task actions");
    let exits = pollster::block_on(async {
        while let Some(action) = stream.next().await {
            if matches!(action, Action::Exit) {
                return true;
            }
        }
        false
    });
    assert!(exits, "{context}; task did not emit Action::Exit");
}
