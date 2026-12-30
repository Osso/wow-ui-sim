//! keep-models-79: FontString:GetFont native returns, tooltip line-kind
//! classification, and C_Texture title-icon key lookup. Each case drives the
//! original Blizzard consumer (or an API-level selector where no consumer
//! exists) with two distinct supplied inputs.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.set_screen_size(1600.0, 1200.0);
    env
}

// ============================================================================
// Slice 1 — FontString:GetFont (VERIFIED 70688/70707)
// Original consumer: CompactUnitFrame ScaleFontString uses select(2, ...)
// base size; FloatingChatFrame copies all three results back via SetFont.
// ============================================================================

#[test]
fn get_font_absent_descriptor_returns_nil_with_other_results() {
    let env = env();
    env.exec(
        r#"
        local fs = CreateFrame("Frame"):CreateFontString(nil, "ARTWORK")
        local font, height, flags = fs:GetFont()
        assert(select('#', fs:GetFont()) == 3, "exactly three results")
        assert(font == nil, "absent descriptor must be nil, got " .. tostring(font))
        assert(flags == "", "no flags must be empty string, got " .. tostring(flags))
        assert(type(height) == "number", "height must be numeric")
        -- Original consumer shape (CompactUnitFrame ScaleFontString):
        -- base size is cached from result 2 even when result 1 is nil.
        local _name, fontSize = fs:GetFont()
        assert(type(fontSize) == "number" and fontSize == height)
        fs:SetFontHeight(fontSize)
        local _, height2 = fs:GetFont()
        assert(height2 == height, "SetFontHeight(round-trip) keeps height")
        "#,
    )
    .unwrap();
}

#[test]
fn get_font_canonical_flags_round_trip_through_chat_copy() {
    let env = env();
    env.exec(
        r#"
        local src = CreateFrame("Frame"):CreateFontString(nil, "ARTWORK")
        local dst = CreateFrame("Frame"):CreateFontString(nil, "ARTWORK")
        -- Input 1: two flags (outline + monochrome), reverse order.
        assert(src:SetFont("Fonts\\FRIZQT__.TTF", 14, "MONOCHROME, OUTLINE") == true)
        local font, height, flags = src:GetFont()
        assert(font == "Fonts\\FRIZQT__.TTF" and height == 14, "input 1 path/height")
        assert(flags == "OUTLINE, MONOCHROME",
            "canonical order expected, got " .. tostring(flags))
        -- Original consumer shape (FloatingChatFrame copy-back):
        assert(dst:SetFont(font, height, flags) == true)
        local font2, height2, flags2 = dst:GetFont()
        assert(font2 == font and height2 == height and flags2 == flags,
            "copy-back must preserve all three")
        -- Input 2: thick outline + filter + nevercull, scrambled order.
        assert(src:SetFont("Fonts\\FRIZQT__.TTF", 10, "NEVERCULL, FILTER, THICKOUTLINE") == true)
        local _, height3, flags3 = src:GetFont()
        assert(flags3 == "THICKOUTLINE, FILTER, NEVERCULL",
            "canonical order 2 expected, got " .. tostring(flags3))
        assert(height3 == 10)
        "#,
    )
    .unwrap();
}

#[test]
fn get_font_object_flags_round_trip_via_font_string() {
    let env = env();
    env.exec(
        r#"
        local fo = CreateFont("KM79FlagProbe")
        fo:SetFont("Fonts\\FRIZQT__.TTF", 12, "MONOCHROME, OUTLINE")
        local fs = CreateFrame("Frame"):CreateFontString(nil, "ARTWORK")
        fs:SetFontObject(fo)
        local font, height, flags = fs:GetFont()
        assert(font == "Fonts\\FRIZQT__.TTF" and height == 12, "font object path/height")
        assert(flags == "OUTLINE, MONOCHROME",
            "font object flags must survive, got " .. tostring(flags))
        local fs2 = CreateFrame("Frame"):CreateFontString(nil, "ARTWORK")
        assert(fs2:SetFont("Fonts\\FRIZQT__.TTF", 12, flags) == true)
        local _, _, flags2 = fs2:GetFont()
        assert(flags2 == flags, "second consumer round-trip")
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 2 — Tooltip line-kind (VERIFIED 70688/70707)
// Original consumer: TooltipUtil.FindLinesFromData filters by type.
// Exercised on Retail (modern published data) and Forever (camelot path).
// ============================================================================

#[cfg(modern_retail_api)]
#[test]
fn tooltip_line_kind_classifies_error_disabled_and_explicit() {
    // Producer classification (type-0 ERROR_COLOR -> 41 first, then
    // DISABLED -> 42) is covered by the Rust builder contract test
    // tooltip_builder_remaps_error_and_disabled_line_types. Here the
    // published-data consumer contract: spell tooltip lines carry numeric
    // types the original TooltipUtil filter would select on, in order.
    let env = env();
    env.exec(
        r#"
        local eType = Enum.TooltipDataLineType.ErrorLine
        local dType = Enum.TooltipDataLineType.DisabledLine
        assert(eType == 41 and dType == 42, "VERIFIED packed type values")
        local data = C_TooltipInfo.GetSpellByID(133)
        assert(data and data.lines and #data.lines >= 1, "spell tooltip lines")
        for _, line in ipairs(data.lines) do
            assert(type(line.type) == "number", "every published row carries a numeric type")
        end
        -- Two distinct supplied rows through the filter-shaped consumer:
        -- retype the first two published rows and select by type.
        if #data.lines >= 2 then
            data.lines[1].type = eType
            data.lines[2].type = dType
            local found = {}
            for _, line in ipairs(data.lines) do
                if line.type == eType or line.type == dType then found[#found + 1] = line end
            end
            assert(found[1] == data.lines[1] and found[2] == data.lines[2],
                "Error/Disabled rows selected in input order")
        end
        "#,
    )
    .unwrap();
}

// ============================================================================
// Slice 3 — C_Texture.GetTitleIconTexture (VERIFIED 70688/70707)
// Original consumer: FriendsFrame passes (clientProgram, Small, callback,
// subIcon) and gates on IsTitleIconTextureReady(client, Small, subIcon).
// ============================================================================

/// Wrath has no title icons.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn title_icon_lookup_uses_key_chain_and_accepts_consumer_call_shape() {
    let env = env();
    env.exec(
        r#"
        local small = Enum.TitleIconVersion.Small
        local seen = {}
        local function probe(title, subIcon)
            local ready = C_Texture.IsTitleIconTextureReady(title, small, subIcon)
            C_Texture.GetTitleIconTexture(title, small, function(success, texture)
                seen[#seen + 1] = {title = title, success = success, texture = texture}
            end, subIcon)
            return ready
        end
        -- Input 1: known supplied key from the existing catalog.
        local ready1 = probe("WoW", nil)
        assert(ready1 == true, "WoW small icon must be ready")
        assert(seen[1].success == true and seen[1].texture ~= 0,
            "WoW callback must succeed with a file id")
        -- Input 2: non-decimal key text must still go through key lookup
        -- (miss), not a decimal-syntax rejection or error.
        local ready2 = probe("KM79Unknown", nil)
        assert(ready2 == false, "unknown key must miss")
        assert(seen[2].success == false, "miss callback must report failure")
        -- Input 3: consumer 4-arg shape with subIcon present must not error.
        local ready3 = probe("WoW", "sub")
        assert(type(ready3) == "boolean", "4-arg IsReady shape must return boolean")
        "#,
    )
    .unwrap();
}
