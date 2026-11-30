//! INFERRED shared expression projection: Forever ChatInfoDocumentation.lua:485.
#![cfg(any(feature = "client-wowforever", feature = "client-retail"))]

#[test]
fn raid_warning_expands_distinct_icon_tokens() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_RaidWarning"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_RaidWarning"));
            env.exec(r#"
                local receiver = { AddMessage = function(self, text) self.text = text end }
                for _, case in ipairs({{"{rt1}", 1}, {"{rt8}", 8}}) do
                    RaidWarningFrameMixin.OnEvent(receiver, "CHAT_MSG_RAID_WARNING", case[1])
                    assert(receiver.text == string.format(
                        "|TInterface\\TargetingFrame\\UI-RaidTargetingIcon_%d:0|t", case[2]))
                end
            "#).unwrap();
        },
    );
}
