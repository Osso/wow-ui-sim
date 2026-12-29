//! Render invalidation for repeated setter calls: writing the value a region
//! already has must not mark it dirty. Addons such as ClickableRaidBuffs
//! re-apply the same icon state from timers many times per second.

use super::*;

const SETUP: &str = r#"
    SameParent = CreateFrame("Frame", "SameParent", UIParent)
    SameParent:SetSize(40, 40)
    SameParent:SetPoint("CENTER")
    SameIcon = SameParent:CreateTexture("SameIcon", "ARTWORK")
    SameIcon:SetAllPoints()
    SameIcon:SetTexture("Interface\\ICONS\\SPELL_HOLY_DEVOTIONAURA")
    SameIcon:SetVertexColor(1, 1, 1, 1)
    SameIcon:SetDesaturated(false)
    SameIcon:SetAlpha(1)
    SameLabel = SameParent:CreateFontString("SameLabel", "OVERLAY", "GameFontNormal")
    SameLabel:SetPoint("CENTER")
    SameLabel:SetText("")
    SameLabel:SetTextColor(1, 1, 1, 1)
    SameLabel:SetFont("Fonts/FRIZQT__.TTF", 13, "OUTLINE")
    SameCleared = SameParent:CreateFontString("SameCleared", "OVERLAY", "GameFontNormal")
    SameCleared:SetPoint("BOTTOM")
    SameCleared:SetText()
    SameHidden = SameParent:CreateTexture("SameHidden", "ARTWORK")
    SameHidden:Hide()
"#;

/// Same-value calls replayed from ClickableRaidBuffs' idle icon refresh.
const SAME_VALUE_CALLS: &[&str] = &[
    "SameIcon:SetTexture(\"Interface\\\\ICONS\\\\SPELL_HOLY_DEVOTIONAURA\")",
    "SameIcon:SetVertexColor(1, 1, 1, 1)",
    "SameIcon:SetDesaturated(false)",
    "SameIcon:SetAlpha(1)",
    "SameIcon:Show()",
    "SameHidden:Hide()",
    "SameParent:SetWidth(40)",
    "SameParent:SetHeight(40)",
    "SameLabel:SetText(\"\")",
    "SameLabel:SetTextColor(1, 1, 1, 1)",
    "SameLabel:SetFont(\"Fonts/FRIZQT__.TTF\", 13, \"OUTLINE\")",
    "SameCleared:SetText()",
    "SameLabel:SetText()",
];

fn dirty_names_after(t: &TestCtx, lua: &str) -> Vec<String> {
    {
        let mut state = t.env.state().borrow_mut();
        state.ensure_layout_rects();
        let _ = state.widgets.take_render_dirty_with_ids();
    }
    t.env.exec(lua).unwrap();
    let mut state = t.env.state().borrow_mut();
    state.ensure_layout_rects();
    let (_, ids) = state.widgets.take_render_dirty_with_ids();
    let mut names: Vec<String> = ids
        .unwrap_or_default()
        .into_iter()
        .filter_map(|id| state.widgets.get(id).and_then(|f| f.name.clone()))
        .filter(|name| name.starts_with("Same"))
        .collect();
    names.sort();
    names
}

#[test]
fn repeating_current_values_does_not_dirty_render_state() {
    let (t, _) = load_test_lua("same-value-dirty", SETUP);

    let dirtying_calls: Vec<String> = SAME_VALUE_CALLS
        .iter()
        .filter_map(|call| {
            let dirtied = dirty_names_after(&t, call);
            (!dirtied.is_empty()).then(|| format!("{call} -> {dirtied:?}"))
        })
        .collect();

    assert_eq!(dirtying_calls, Vec::<String>::new());
}

#[test]
fn changing_values_still_dirties_render_state() {
    let (t, _) = load_test_lua("changed-value-dirty", SETUP);

    assert_eq!(
        dirty_names_after(&t, "SameIcon:SetDesaturated(true)"),
        vec!["SameIcon"]
    );
    assert_eq!(
        dirty_names_after(&t, "SameLabel:SetTextColor(1, 0, 0, 1)"),
        vec!["SameLabel"]
    );
}

const ATLAS_SETUP: &str = r#"
    SameParent = CreateFrame("Frame", "SameParent", UIParent)
    SameParent:SetSize(40, 40)
    SameParent:SetPoint("CENTER")
    SameAtlas = SameParent:CreateTexture("SameAtlas", "ARTWORK")
    SameAtlas:SetPoint("CENTER")
    SameAtlas:SetAtlas("communities-icon-addchannelplus", true)
    SameUnknown = SameParent:CreateTexture("SameUnknown", "ARTWORK")
    SameUnknown:SetAtlas("same-no-such-atlas")
    SameButton = CreateFrame("Button", "SameButton", SameParent)
    SameButton:SetAllPoints()
    SameSlot = SameButton:CreateTexture("SameSlot", "ARTWORK")
    SameButton:SetNormalTexture(SameSlot)
    SameSlot:SetAtlas("communities-icon-addchannelplus")
"#;

#[test]
fn repeating_the_current_atlas_does_not_dirty_render_state() {
    let (t, _) = load_test_lua("same-atlas-dirty", ATLAS_SETUP);

    for call in [
        "SameAtlas:SetAtlas(\"communities-icon-addchannelplus\")",
        "SameAtlas:SetAtlas(\"communities-icon-addchannelplus\", true)",
        "SameUnknown:SetAtlas(\"same-no-such-atlas\")",
        "SameSlot:SetAtlas(\"communities-icon-addchannelplus\")",
    ] {
        assert_eq!(dirty_names_after(&t, call), Vec::<String>::new(), "{call}");
    }
}

#[test]
fn another_atlas_dirties_the_region_and_its_button_slot() {
    let (t, _) = load_test_lua("other-atlas-dirty", ATLAS_SETUP);

    assert_eq!(
        dirty_names_after(&t, "SameAtlas:SetAtlas(\"ui-lfg-roleicon-tank\")"),
        vec!["SameAtlas"]
    );
    assert_eq!(
        dirty_names_after(&t, "SameSlot:SetAtlas(\"ui-lfg-roleicon-tank\")"),
        vec!["SameButton", "SameSlot"]
    );
}

#[test]
fn same_atlas_after_set_tex_coord_resets_the_coordinates_only_on_request() {
    let (t, _) = load_test_lua("same-atlas-tex-coord", ATLAS_SETUP);
    let same = "SameAtlas:SetAtlas(\"communities-icon-addchannelplus\"";

    for coords in ["0, 0.5, 0, 0.5", "0, 0, 0, 0.5, 0.5, 0, 0.5, 0.5"] {
        t.env
            .exec(&format!("SameAtlas:SetTexCoord({coords})"))
            .unwrap();
        let kept = dirty_names_after(&t, &format!("{same})"));
        assert_eq!(kept, Vec::<String>::new(), "{coords}");
        let reset = dirty_names_after(&t, &format!("{same}, false, nil, true)"));
        assert_eq!(reset, vec!["SameAtlas"], "{coords}");
        t.assert_lua_true(
            "return table.concat({ SameAtlas:GetTexCoord() }, \" \") == \"0 0 0 1 1 0 1 1\"",
            "resetTexCoords should give the whole entry",
        );
    }
}

#[test]
fn same_atlas_with_atlas_size_after_set_size_restores_the_size() {
    let (t, _) = load_test_lua("same-atlas-size", ATLAS_SETUP);
    t.env.exec("SameAtlas:SetSize(5, 5)").unwrap();

    assert_eq!(
        dirty_names_after(
            &t,
            "SameAtlas:SetAtlas(\"communities-icon-addchannelplus\", true)"
        ),
        vec!["SameAtlas"]
    );
    t.assert_lua_true(
        "return SameAtlas:GetWidth() == 32 and SameAtlas:GetHeight() == 32",
        "SetAtlas with useAtlasSize should restore the atlas size",
    );
}
