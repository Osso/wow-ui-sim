-- Start layout of the Classic chat frame (Mists, Era, Anniversary).
-- XML and Lua below are Blizzard_ChatFrameBase/Classic/FloatingChatFrame.{xml,lua}.

local function near(actual, expected)
    return math.abs(actual - expected) < 0.1
end

local function has_anchor(frame, want)
    for i = 1, frame:GetNumPoints() do
        local point, relative, relativePoint, x, y = frame:GetPoint(i)
        if point == want[1] then
            return relative == want[2] and relativePoint == want[3] and near(x, want[4]) and near(y, want[5])
        end
    end
    return false
end

-- Returns nil when the frame matches; each anchor is { point, relative, relativePoint, x, y }.
local function check(tag, frame, width, height, shown, ...)
    if not frame then return tag .. "_missing" end
    if frame:IsShown() ~= shown then return tag .. "_shown=" .. tostring(frame:IsShown()) end
    local _, _, w, h = frame:GetRect()
    if not (w and near(w, width) and near(h, height)) then
        return tag .. "_size=" .. tostring(w) .. "x" .. tostring(h)
    end
    if frame:GetNumPoints() ~= select("#", ...) then
        return tag .. "_points=" .. frame:GetNumPoints()
    end
    for i = 1, select("#", ...) do
        local want = select(i, ...)
        if not has_anchor(frame, want) then return tag .. "_anchor_" .. want[1] end
    end
end

local chat, background, column = ChatFrame1, ChatFrame1Background, ChatFrame1ButtonFrame
local resize, toBottom = ChatFrame1ResizeButton, ChatFrame1.ScrollToBottomButton

-- XML:552-563 comments the ScrollBar slider out.
if chat.ScrollBar ~= nil then return "scrollbar_present" end
if chat.oldAlpha ~= DEFAULT_CHATFRAME_ALPHA then
    return "chat_old_alpha=" .. tostring(chat.oldAlpha)
end

-- The column is a VerticalLayoutFrame (XML:450-454, width 29) of the shown buttons with
-- their layoutIndex and bottomPadding (XML:456-512, 727-796): 32+4, 26+1 (the voice
-- template is 27x26), and 32-2, 32-2, 32-2, 32 give a height of 185.
return check("chat", chat, 430, 120, true,
        { "BOTTOMLEFT", UIParent, "BOTTOMLEFT", 35, CLASSIC_CHAT_Y })
    -- Lua:94-108 without a ScrollBar.
    or check("background", background, 434, 129, true,
        { "TOPLEFT", chat, "TOPLEFT", -2, 3 },
        { "TOPRIGHT", chat, "TOPRIGHT", 2, 3 },
        { "BOTTOMLEFT", chat, "BOTTOMLEFT", -2, -6 },
        { "BOTTOMRIGHT", chat, "BOTTOMRIGHT", 2, -6 })
    -- XML:411-415; FCF_UpdateResizeButton hides it on the default chat frame.
    or check("resize", resize, 16, 16, false,
        { "BOTTOMRIGHT", background, "BOTTOMRIGHT", 0, 0 })
    -- XML:531-535.
    or check("scroll_to_bottom", toBottom, 24, 24, true,
        { "BOTTOMRIGHT", resize, "TOPRIGHT", 0, -2 })
    -- XML:564-569; ChatFrameUtil.lua:508 shows it at the start only with the "im" chat
    -- style. The captured default is "classic".
    or check("edit_box", ChatFrame1EditBox, 440, 32, false,
        { "TOPLEFT", chat, "BOTTOMLEFT", -5, -2 },
        { "TOPRIGHT", chat, "BOTTOMRIGHT", 5, -2 })
    -- Lua:1232, the left button side.
    or check("button_frame", column, 29, 185, true,
        { "BOTTOMRIGHT", background, "BOTTOMLEFT", -3, 0 })
    or check("friends", FriendsMicroButton, 32, 32, true, { "TOP", column, "TOP", 0, 0 })
    or check("voice", ChatFrameChannelButton, 27, 26, true, { "TOP", column, "TOP", 0, -36 })
    or check("menu", ChatFrameMenuButton, 32, 32, true, { "TOP", column, "TOP", 0, -63 })
    or check("up", column.upButton, 32, 32, true, { "TOP", column, "TOP", 0, -93 })
    or check("down", column.downButton, 32, 32, true, { "TOP", column, "TOP", 0, -123 })
    or check("bottom", column.bottomButton, 32, 32, true, { "TOP", column, "TOP", 0, -153 })
    or (toBottom:GetAlpha() ~= 0 and "scroll_to_bottom_alpha=" .. toBottom:GetAlpha())
    or "ok"
