//! Event-registration surface for `Blizzard_AdventureMap`.

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

const ROOT: &str = "Blizzard_AdventureMap";
const QUEST_DIALOG_SHOW_EVENTS: &[&str] = &["ADVENTURE_MAP_QUEST_UPDATE", "QUEST_LOG_UPDATE"];

// Wrath has no AdventureMap vendor widget/handler input; mixed and modeled probes remain enabled.
post_wrath_ui_fixture! {
#[cfg(feature = "optional-tests")]
#[test]
fn quest_choice_dialog_registers_events_only_while_shown() {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        for event in QUEST_DIALOG_SHOW_EVENTS {
            let lifecycle: QuestDialogEventLifecycle = env
                .eval(&format!(
                    r#"
                    AdventureMapQuestChoiceDialog:Hide()
                    local beforeShow = AdventureMapQuestChoiceDialog:IsEventRegistered({event:?})
                    AdventureMapQuestChoiceDialog:Show()
                    local afterShow = AdventureMapQuestChoiceDialog:IsEventRegistered({event:?})
                    AdventureMapQuestChoiceDialog:Hide()
                    local afterHide = AdventureMapQuestChoiceDialog:IsEventRegistered({event:?})
                    return beforeShow, afterShow, afterHide
                    "#
                ))
                .expect("AdventureMapQuestChoiceDialog show/hide event probe must run cleanly");

            assert_quest_dialog_event_lifecycle(event, lifecycle);
        }
    });
}
}

type QuestDialogEventLifecycle = (bool, bool, bool);

fn assert_quest_dialog_event_lifecycle(event: &str, lifecycle: QuestDialogEventLifecycle) {
    let (before_show, after_show, after_hide) = lifecycle;

    assert!(
        !before_show,
        "`AdventureMapQuestChoiceDialog` must not register `{event}` while hidden"
    );
    assert!(
        after_show,
        "`AdventureMapQuestChoiceDialog:OnShow` must register `{event}`"
    );
    assert!(
        !after_hide,
        "`AdventureMapQuestChoiceDialog:OnHide` must unregister `{event}`"
    );
}
