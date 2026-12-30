//! The socket lines in the tooltip of an item. See `docs/specs/tooltip-item-sockets.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wrath"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Spellfire Belt has two sockets on these clients.
const PROBE: &str = r#"
    BELT, GEM = 21846, 23095
    A_Admin.ClearBags()

    function check(actual, expected)
        assert(actual == expected, tostring(actual) .. " is not " .. tostring(expected))
    end
    function sockets(data)
        local found = {}
        for _, line in ipairs(data.lines) do
            if line.type == 3 then
                table.insert(found, line)
            end
        end
        return found
    end
    function check_empty(line, kind)
        check(line.leftText, _G["EMPTY_SOCKET_" .. kind:upper()])
        check(line.socketType, kind)
        check(line.gemIcon, nil)
        check(line.gemItemID, nil)
        assert(math.abs(line.leftColor.r - 0.5) < 0.01, line.leftColor.r)
    end
"#;

const KINDS: &str = if cfg!(any(feature = "client-mists", feature = "client-wrath")) {
    r#"FIRST, SECOND = "Yellow", "Blue""#
} else {
    r#"FIRST, SECOND = "Prismatic", "Prismatic""#
};

/// The gem in the link: its item, and on Wrath its enchantment.
const GEM_FIELD: u32 = if cfg!(feature = "client-wrath") {
    2691
} else {
    23095
};

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create env");
    env.publish_tooltip_getters_for_tests();
    for part in [PROBE, KINDS, script] {
        if let Err(error) = env.exec(part) {
            panic!("{part}: {error}");
        }
    }
}

/// VERIFIED on Retail and Mists (clean room answer 388, A and D), INFERRED on Wrath.
#[test]
fn an_item_has_a_line_for_each_empty_socket() {
    run(r#"
        local lines = sockets(C_TooltipInfo.GetItemByID(BELT))
        check(#lines, 2)
        check_empty(lines[1], FIRST)
        check_empty(lines[2], SECOND)
        check(#sockets(C_TooltipInfo.GetItemByID(6948)), 0)
        "#);
}

/// A bag item without supplied rows shows the sockets of its row.
#[test]
fn a_bag_item_has_the_sockets_of_its_row() {
    run(r#"
        A_Admin.AddBagItem(0, 1, BELT, 1)
        local lines = sockets(C_TooltipInfo.GetBagItem(0, 1))
        check(#lines, 2)
        check_empty(lines[1], FIRST)
        "#);
}

/// The same answer, D: the picture is one of the named textures, at the left of the text of its row.
/// INFERRED: the text goes back when the next tooltip has no picture.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
#[test]
fn each_empty_socket_has_its_picture_left_of_its_row() {
    run(r#"
        local tip = CreateFrame("GameTooltip", "SocketTip", UIParent)
        for index = 1, 10 do
            local texture = tip:CreateTexture("SocketTipTexture" .. index)
            texture:SetSize(12, 12)
            texture:Hide()
        end
        A_Admin.AddBagItem(0, 1, BELT, 1)
        A_Admin.AddBagItem(0, 2, 6948, 1)
        tip:SetOwner(UIParent, "ANCHOR_NONE")
        tip:SetBagItem(0, 1)

        local rows = {}
        for index = 1, 2 do
            local texture = _G["SocketTipTexture" .. index]
            local _, row, relative, x = texture:GetPoint(1)
            check(texture:IsShown() and true, true)
            check(row:GetText(), index == 1 and EMPTY_SOCKET_YELLOW or EMPTY_SOCKET_BLUE)
            check(relative, "TOPLEFT")
            assert(x < 0, x)
            rows[index] = row
        end
        assert(rows[1] ~= rows[2], "each picture has its own row")
        local _, _, _, first = rows[1]:GetPoint(1)
        local _, _, _, second = rows[2]:GetPoint(1)
        assert(first > 12, first)
        check(second, 0)
        assert(not SocketTipTexture3:IsShown())

        tip:SetBagItem(0, 2)
        assert(not SocketTipTexture1:IsShown() and not SocketTipTexture2:IsShown())
        check(select(4, rows[1]:GetPoint(1)), 0)
        "#);
}

/// The same answer, B: a socket with a gem has no `socketType`. Its text is a gap of the simulator.
#[test]
fn a_gem_in_the_link_fills_its_socket() {
    run(&format!(
        r#"
        local link = "item:" .. BELT .. "::{GEM_FIELD}:::::::::::::"
        local lines = sockets(C_TooltipInfo.GetHyperlink(link))
        check(#lines, 2)
        check(lines[1].gemItemID, GEM)
        assert(type(lines[1].gemIcon) == "number" and lines[1].gemIcon > 0)
        check(lines[1].socketType, nil)
        check(lines[1].leftText, "")
        check_empty(lines[2], SECOND)
        "#
    ));
}
