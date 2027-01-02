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
    -- The text with its colors. The older clients have it without escapes, in colored pieces.
    function colored(line)
        if line.leftText:find("|c", 1, true) then return line.leftText end
        local text = ""
        for _, piece in ipairs(line.leftColorSegments or {}) do
            local color = piece.color
            if piece.text:find("%S") then
                text = text .. ("|cff%02x%02x%02x%s|r"):format(
                    color.r * 255 + 0.5, color.g * 255 + 0.5, color.b * 255 + 0.5, piece.text)
            else
                text = text .. piece.text
            end
        end
        return text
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

/// The amounts of Retail and PTR are smaller.
const RETAIL_NUMBERS: bool = cfg!(any(feature = "client-retail", feature = "client-ptr"));
/// The data builder gives a gray line this type.
const DISABLED_LINE: u32 = if RETAIL_NUMBERS { 42 } else { 0 };
const GEM_STRENGTH: u32 = if RETAIL_NUMBERS { 1 } else { 6 };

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

/// Clean room answer 692, D: a bonus list adds its sockets in the free slots of the item, the enchantment of an owned item
/// adds prismatic ones, and an item has three at most.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_bonus_or_an_enchantment_adds_an_empty_socket() {
    let env = WowLuaEnv::new().expect("create env");
    env.publish_tooltip_getters_for_tests();
    let give = "A_Admin.AddBagItem(0, 1, BELT, 1)";
    env.exec(&format!("{PROBE} {KINDS} {give}")).unwrap();
    // 3729 is Socket Belt.
    let link = "|cffffffff|Hitem:21846:3729::::::::::::|h[Belt]|h|r";
    if let Some(item) = env.state().borrow_mut().bag_items.get_mut(&(0, 1)) {
        item.hyperlink = Some(link.into());
    }
    env.exec(
        r#"
        local owned = sockets(C_TooltipInfo.GetBagItem(0, 1))
        check(#owned, 3)
        check_empty(owned[3], "Prismatic")

        local bonus = "item:" .. BELT .. "::::::::::::1:523"
        local added = sockets(C_TooltipInfo.GetHyperlink(bonus))
        check(#added, 3)
        check_empty(added[3], "Prismatic")
        check(C_Item.GetItemStats(bonus).EMPTY_SOCKET_PRISMATIC, 3)

        local four = "item:" .. BELT .. "::" .. ("%d:%d:%d:%d"):format(GEM, GEM, GEM, GEM)
        check(#sockets(C_TooltipInfo.GetHyperlink(four)), 3)
        "#,
    )
    .unwrap();
}

/// The same answer, B: a socket with a gem has no `socketType`. Its text is the enchantment of the gem.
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
        check(colored(lines[1]), "|cffffffff+{GEM_STRENGTH} Strength|r")
        check_empty(lines[2], SECOND)
        "#
    ));
}

/// Clean room answer 550, 1 to 3 (INFERRED on Wrath). A red gem is not for the yellow socket of Mists and Wrath; the
/// prismatic sockets of Retail and PTR take each color.
#[test]
fn the_socket_bonus_needs_a_matching_gem_in_each_socket() {
    let (yellow, blue) = if cfg!(feature = "client-wrath") {
        (2695, 2698)
    } else {
        (23114, 23118)
    };
    let stamina = if RETAIL_NUMBERS { 1 } else { 4 };
    run(&format!(
        r#"
        function check_bonus(gems, is_active)
            local link = "item:" .. BELT .. "::" .. gems .. ":::::::::::"
            local lines = C_TooltipInfo.GetHyperlink(link).lines
            local found
            for index, line in ipairs(lines) do
                if line.leftText == ITEM_SOCKET_BONUS:format("+{stamina} Stamina") then
                    check(found, nil)
                    check(lines[index - 1].type, 3)
                    found = line
                end
            end
            assert(found, "no bonus line")
            local shade = is_active and {{0, 1, 0}} or {{0.5, 0.5, 0.5}}
            assert(math.abs(found.leftColor.r - shade[1]) < 0.01, gems .. found.leftColor.r)
            assert(math.abs(found.leftColor.g - shade[2]) < 0.01, gems .. found.leftColor.g)
            assert(math.abs(found.leftColor.b - shade[3]) < 0.01, gems .. found.leftColor.b)
            check(found.wrapText or false, false)
            check(found.type or 0, {DISABLED_LINE} > 0 and not is_active and {DISABLED_LINE} or 0)
        end
        check_bonus(":", false)
        check_bonus("{yellow}:", false)
        check_bonus("{yellow}:{blue}", true)
        check_bonus("{GEM_FIELD}:{blue}", {RETAIL_NUMBERS})
        "#
    ));
}

/// Answer 550, 4: the level of the player, not above the highest level of the enchantment, selects the amount.
#[cfg(feature = "client-mists")]
#[test]
fn a_gem_amount_follows_the_level_of_the_player() {
    run(r#"
        for level, amount in pairs({ [85] = 40, [90] = 160 }) do
            A_Admin.SetPlayerLevel(level)
            local lines = sockets(C_TooltipInfo.GetHyperlink("item:21846::76694:::::::::::::"))
            check(colored(lines[1]), "|cffffffff+" .. amount .. " Intellect|r")
        end
        "#);
}

/// Answer 550, 5 (INFERRED on Wrath): the condition of a meta gem has a row of its own. It counts the worn gems.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
#[test]
fn a_meta_gem_shows_its_condition() {
    use wow_ui_sim::lua_api::state::EquippedItem;
    let (meta, worn, text, condition) = if cfg!(feature = "client-wrath") {
        (
            3621,
            2698,
            "+21 Critical Strike Rating and 3% Increased Critical Damage",
            "Requires at least 2 Blue |4gem:gems;",
        )
    } else {
        (
            41285,
            23095,
            "+42 Critical Strike and 3% Increased Critical Effect",
            "Requires at least 3 Red |4gem:gems;",
        )
    };
    let env = WowLuaEnv::new().expect("create env");
    env.publish_tooltip_getters_for_tests();
    env.exec(PROBE).expect("probe");
    // The amount of the Mists gem is that of a level from 80 up.
    env.state().borrow_mut().player.level = 90;
    env.state().borrow_mut().player.equipped_items.clear();
    let check = |color: &str| {
        let script = format!(
            r#"
            local lines = sockets(C_TooltipInfo.GetHyperlink("item:24545::{meta}:::::::::::::"))
            check(colored(lines[1]), "|c{color}{text}|r\n  |c{color}{condition}|r")
            "#
        );
        env.exec(&script).expect(color);
    };
    check("ff808080");
    let helm = EquippedItem {
        hyperlink: Some(format!(
            "|Hitem:24545::{worn}:{worn}:{worn}:::::::::::|h[Helm]|h"
        )),
        ..EquippedItem::new(24545)
    };
    env.state()
        .borrow_mut()
        .player
        .equipped_items
        .insert(1, helm);
    check("ffffffff");
}

/// Answer 660: the number behind `@spelldesc` selects the text, with `$spell` and with a number of a spell in front.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_gem_shows_the_description_that_its_enchantment_names() {
    run(r#"
        for gem, spell in pairs({ [187295] = 357051, [187057] = 355721 }) do
            local lines = sockets(C_TooltipInfo.GetHyperlink("item:21846::" .. gem .. ":::::::::::::"))
            local description = C_Spell.GetSpellDescription(spell)
            assert(description:find("While in the Maw"), description)
            assert(lines[1].leftText:find(description, 1, true), lines[1].leftText)
        end
        "#);
}

/// VERIFIED on Retail (clean room answer 681-6), INFERRED on PTR.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_gem_shows_its_enchantment_and_what_it_needs() {
    run(r#"
        -- Sphere: needs item level 10. Eye: needs Kul Tiran Jewelcrafting. Relic: has rows of its own.
        local SPHERE, EYE, RELIC, JEWELCRAFTING = 34142, 36766, 132300, 755
        local function find(item, text)
            for index, line in ipairs(C_TooltipInfo.GetItemByID(item).lines) do
                if line.leftText:find(text, 1, true) then return index, line end
            end
        end
        local function check_color(line, color)
            check(line.leftColor:GenerateHexColor(), color:GenerateHexColor())
        end

        local first, level = find(SPHERE, SOCKETING_ITEM_MIN_LEVEL_I:format(10))
        check_color(level, HIGHLIGHT_FONT_COLOR)
        local second, text = find(SPHERE, "All Stats")
        check(second, first + 1)
        check(text.type, 0)
        check(text.wrapText, true)
        check(text.gemItemID, nil)
        check_color(text, HIGHLIGHT_FONT_COLOR)

        A_Admin.UnlearnProfession(JEWELCRAFTING)
        check_color(select(2, find(EYE, "Agility")), ERROR_COLOR)
        A_Admin.RelearnProfession(JEWELCRAFTING)
        check_color(select(2, find(EYE, "Agility")), HIGHLIGHT_FONT_COLOR)
        check(find(EYE, SOCKETING_ITEM_MIN_LEVEL_I:format(0)), nil)
        check(find(RELIC, "Package"), nil)
        "#);
}

/// Answer 660, d: `$i` is 0 in a socket bonus; `$n` and `$f` without a digit show nothing and take one character.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
#[test]
fn a_socket_bonus_without_a_random_amount_shows_zero() {
    run(r#"
        local wanted = ITEM_SOCKET_BONUS:format("+0 Stamina (++")
        for _, line in ipairs(C_TooltipInfo.GetItemByID(34025).lines) do
            if line.leftText == wanted then return end
        end
        error("no row " .. wanted)
        "#);
}
