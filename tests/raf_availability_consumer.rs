//! INFERRED from both profiles' RecruitAFriendDocumentation.lua:150,159.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn friends_ui_projects_raf_availability() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_FriendsFrame"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_FriendsFrame"));
            for available in [false, true] {
                env.state().borrow_mut().raf_system_enabled = available;
                env.state().borrow_mut().raf_system_supported = available;
                env.exec(&format!(r#"
                    local tab = {{SetTabShown=function(self, id, shown) self[id] = shown end}}
                    local header = {{TabSystem=tab, friendsTabID=1, recentAlliesTabID=2,
                        recruitAFriendTabID=3, TryUpdateInvalidTabSelection=function() end}}
                    FriendsTabHeaderMixin.RefreshTabVisibility(header)
                    assert(tab[3] == {available})
                    local card = CreateFrame("Frame")
                    card.PartyButton = CreateFrame("Button", nil, card)
                    FriendsListSocialCardMixin.TrySetUpSummonButton(card)
                    assert((card.RAFSummonButton ~= nil) == {available})
                "#)).unwrap();
            }
        },
    );
}
