//! Temporary formatting and utility globals for partial Blizzard loads.
//!
//! These helpers mirror small Blizzard utility surfaces that are expected by
//! startup Lua, but they are still shallow compatibility defaults rather than a
//! modeled formatting subsystem.

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const GET_TEXT_DEFAULT_LUA: &str = r##"
if GetText == nil then
  function GetText(token)
    if type(token) ~= "string" then
      return token
    end
    local value = rawget(_G, token)
    return value ~= nil and value or token
  end
end
"##;

const FORMATTING_UTILITY_DEFAULTS_LUA: &str = r##"
BACK = BACK or "Back"
NEXT = NEXT or "Next"
PREVIEW = PREVIEW or "Preview"
CUSTOMIZE = CUSTOMIZE or "Customize"
FINISH = FINISH or "Finish"
EVERY_X_PERCENT = EVERY_X_PERCENT or "%d%%"
TRANSMOGRIFY_TOOLTIP_APPEARANCE_KNOWN = TRANSMOGRIFY_TOOLTIP_APPEARANCE_KNOWN or "Known"
ERR_QUEST_SESSION_RESULT_RESYNC = ERR_QUEST_SESSION_RESULT_RESYNC or "Resync"
CLASS_SORT_ORDER = CLASS_SORT_ORDER or { "WARRIOR", "PALADIN", "HUNTER", "ROGUE", "PRIEST", "DEATHKNIGHT", "SHAMAN", "MAGE", "WARLOCK", "MONK", "DRUID", "DEMONHUNTER", "EVOKER" }
MAX_CLASSES = MAX_CLASSES or #CLASS_SORT_ORDER

if mapvalues == nil then
  function mapvalues(...)
    local count = select("#", ...)
    local fn = ...
    if type(fn) ~= "function" then
      local got = count == 0 and "no value" or type(fn)
      error("bad argument #1 to '?' (function expected, got " .. got .. ")", 0)
    end
    if count <= 1 then
      return
    end

    local values = {}
    for index = 2, count do
      values[index - 1] = fn((select(index, ...)))
    end

    return unpack(values, 1, count - 1)
  end
end

if difftime == nil then
  if os ~= nil and os.difftime ~= nil then
    difftime = os.difftime
  else
    function difftime(time1, time0)
      return (time1 or 0) - (time0 or 0)
    end
  end
end

local function __wow_install_string_color_helper(name, color)
  local method = "SetColor" .. name
  if string[method] == nil then
    string[method] = function(self)
      return color:WrapTextInColorCode(self)
    end
  end
end

__wow_install_string_color_helper("Orange", CreateColor(1.00, 0.50, 0.25))
__wow_install_string_color_helper("Yellow", CreateColor(1.00, 0.82, 0.00))
__wow_install_string_color_helper("AddonBlue", CreateColor(0.11, 0.57, 0.76))

if string.K_ReplaceVars == nil then
  string.K_ReplaceVars = function(self, vars)
    local text = tostring(self or "")
    if type(vars) ~= "table" then
      return text
    end
    return (text:gsub("({([^}]+)})", function(whole, key)
      local replacement = vars[key]
      if replacement == nil then
        return whole
      end
      return tostring(replacement)
    end))
  end
end

if string.K_AddDefaultValueText == nil then
  string.K_AddDefaultValueText = function(self)
    return tostring(self or "")
  end
end

"##;

/// Retail 12.0.5+ and Forever register the Rust abbreviation globals instead.
#[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
const ABBREVIATION_DEFAULTS_LUA: &str = r##"
if AbbreviateLargeNumbers == nil then
  function AbbreviateLargeNumbers(value)
    return tostring(math.floor(tonumber(value) or 0))
  end
end

if AbbreviateNumbers == nil then
  function AbbreviateNumbers(value)
    return tostring(value or 0)
  end
end
"##;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
const CALCULATE_STRING_EDIT_DISTANCE_DEFAULT_LUA: &str = r##"
if CalculateStringEditDistance == nil then
  function CalculateStringEditDistance(firstString, secondString)
    if type(firstString) ~= "string" or type(secondString) ~= "string" then return 0 end
    local previous = {}
    for column = 0, #secondString do previous[column] = column end
    for row = 1, #firstString do
      local current = { [0] = row }
      for column = 1, #secondString do
        local cost = firstString:byte(row) == secondString:byte(column) and 0 or 1
        current[column] = math.min(previous[column] + 1, current[column - 1] + 1,
          previous[column - 1] + cost)
      end
      previous = current
    end
    return previous[#secondString]
  end
end
"##;

const STRING_SPLIT_METHOD_COMPAT_LUA: &str = r##"
do
  local stringMeta = getmetatable("")
  local function splitStringMethod(self, delimiterOrInput, limit)
    if type(self) == "string" and type(delimiterOrInput) == "string" then
      local inputIsEmpty = #delimiterOrInput == 0
      local inputIsLonger = #self <= 4 and #delimiterOrInput > #self
      local receiverLooksLikeDelimiter = #self <= 4 and self:match("^%W+$") ~= nil
      if inputIsEmpty or inputIsLonger or receiverLooksLikeDelimiter then
        return strsplit(self, delimiterOrInput, limit)
      end
    end
    return strsplit(delimiterOrInput, self, limit)
  end
  if type(stringMeta) == "table" then
    local stringIndex = stringMeta.__index
    if type(stringIndex) == "table" then
      function stringIndex:split(delimiter, limit)
        return splitStringMethod(self, delimiter, limit)
      end
    end

    function stringMeta:split(delimiter, limit)
      return splitStringMethod(self, delimiter, limit)
    end
  end
end
"##;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(GET_TEXT_DEFAULT_LUA)?;
    lua.exec(FORMATTING_UTILITY_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec("if GetScreenDPIScale == nil then function GetScreenDPIScale() return 1 end end")?;
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    lua.exec(ABBREVIATION_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    lua.exec(CALCULATE_STRING_EDIT_DISTANCE_DEFAULT_LUA)?;
    // Preserve the verified Retail string.split alias; keep this wrapper elsewhere. Evidence: pr46-49-decomp-answers.md, sections R88y.y2.
    if !crate::client_profile::is_active_retail_12_1_5() {
        lua.exec(STRING_SPLIT_METHOD_COMPAT_LUA)?;
    }
    #[cfg(not(any(feature = "retail-12-0-5", feature = "client-wowforever")))]
    lua.exec(
        r#"
        if BreakUpLargeNumbers == nil then
          function BreakUpLargeNumbers(value)
            return tostring(value)
          end
        end
        "#,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const CLEAR_FORMATTING_DEFAULTS_PROBE: &str = r#"
            EVERY_X_PERCENT = nil
            TRANSMOGRIFY_TOOLTIP_APPEARANCE_KNOWN = nil
            ERR_QUEST_SESSION_RESULT_RESYNC = nil
            CLASS_SORT_ORDER = nil
            MAX_CLASSES = nil
            "#;

    const FORMATTING_DEFAULTS_PROBE: &str = r#"
                TOKEN_TEXT = "Resolved"
                if GetText("TOKEN_TEXT") ~= "Resolved" then return "gettext" end
                if GetText("MISSING_TOKEN") ~= "MISSING_TOKEN" then return "gettext_missing" end
                if GetText(42) ~= 42 then return "gettext_passthrough" end
                if BACK ~= "Back" or NEXT ~= "Next" or PREVIEW ~= "Preview" then return "text_defaults" end
                if EVERY_X_PERCENT ~= "%d%%" then return "every_percent" end
                if TRANSMOGRIFY_TOOLTIP_APPEARANCE_KNOWN ~= "Known" then return "transmog_known" end
                if type(ERR_QUEST_SESSION_RESULT_RESYNC) ~= "string" or ERR_QUEST_SESSION_RESULT_RESYNC == "" then return "quest_resync" end
                if CLASS_SORT_ORDER[1] ~= "WARRIOR" or CLASS_SORT_ORDER[13] ~= "EVOKER" then return "class_sort_order" end
                if MAX_CLASSES ~= 13 then return "max_classes" end
                if CalculateStringEditDistance("kitten", "sitting") ~= 3 then return "edit_distance" end
                local split = strsplittable(",", "a,b")
                if split[1] ~= "a" or split[2] ~= "b" then return "strsplittable" end
                if __TABLE_UTIL__ then
                local input = { 1, 2, 3, 4 }
                local filtered = tFilter(input, function(value) return value % 2 == 0 end, true)
                if filtered == input or #filtered ~= 2 or filtered[1] ~= 2 or filtered[2] ~= 4 then return "tfilter" end
                if #input ~= 4 or input[1] ~= 1 or input[4] ~= 4 then return "tfilter_input" end
                end
                local firstMapped, secondMapped = mapvalues(function(value) return value * 2 end, 2, 3)
                if firstMapped ~= 4 or secondMapped ~= 6 then return "mapvalues" end
                if not __RETAIL_SPLIT_ALIAS__ then
                    local first, second = ("a,b,c"):split(",")
                    if first ~= "a" or second ~= "b" then return "split_method" end
                end
                if GetScreenDPIScale() ~= 1 then return "dpi" end
                if difftime(10, 3) ~= 7 then return "difftime" end
                if ("label"):SetColorOrange():sub(1, 2) ~= "|c" then return "orange" end
                if ("Hello {name}"):K_ReplaceVars({ name = "Sim" }) ~= "Hello Sim" then return "replace" end
                if ("Plain"):K_AddDefaultValueText() ~= "Plain" then return "default_text" end
                ConsoleSetFontHeight(18)
                if ConsoleGetFontHeight() ~= 18 then return "console_font" end
                if type(ConsoleGetColorFromType(0).GetRGB) ~= "function" then return "console_color" end
                return "ok"
                "#;

    #[test]
    fn installs_formatting_utility_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(CLEAR_FORMATTING_DEFAULTS_PROBE)
            .expect("fixture should clear moved constants");
        {
            let mut lua = env.lua.borrow_mut();
            super::apply_bootstrap(&mut lua).expect("formatting defaults should reapply");
        }
        #[cfg(not(feature = "client-wrath"))]
        load_cached_table_util(&env);
        let retail_split_alias = crate::client_profile::is_active_retail_12_1_5();
        // Wrath ships no TableUtil.lua, which defines tFilter.
        let table_util = cfg!(not(feature = "client-wrath"));
        let probe = FORMATTING_DEFAULTS_PROBE
            .replace("__RETAIL_SPLIT_ALIAS__", &retail_split_alias.to_string())
            .replace("__TABLE_UTIL__", &table_util.to_string());
        let result: String = env
            .eval(&probe)
            .expect("formatting utility defaults probe should run");
        assert_eq!(result, "ok");
        if crate::client_profile::is_active_retail_12_1_5() {
            assert_retail_split_aliases(&env);
        }
        assert_active_profile_formatter(&env);
    }

    #[cfg(not(feature = "client-wrath"))]
    fn load_cached_table_util(env: &WowLuaEnv) {
        let ui = crate::blizzard_ui_sync::default_cache_addons_path().expect("Blizzard UI cache");
        let source = std::fs::read_to_string(ui.join("Blizzard_SharedXMLBase/TableUtil.lua"))
            .expect("cached Blizzard TableUtil source should exist");
        env.exec(&source)
            .expect("cached Blizzard TableUtil source should execute");
    }

    fn assert_retail_split_aliases(env: &WowLuaEnv) {
        let split_aliases: (bool, bool, bool) = env
            .eval(
                "local split = rawget(string, 'split'); \
                 return type(split) == 'function', \
                    rawequal(split, strsplit), \
                    rawequal(split, rawget(rawget(__secureenv, 'string'), 'split'))",
            )
            .expect("Retail string.split alias should survive defaults");
        assert_eq!(split_aliases, (true, false, true));
    }

    fn assert_active_profile_formatter(env: &WowLuaEnv) {
        let formatted: (String, String, String) = env
            .eval(
                "return BreakUpLargeNumbers(12345), \
                 AbbreviateLargeNumbers(123.9), AbbreviateNumbers(456.7)",
            )
            .expect("active profile formatter should run after bootstrap reapplication");
        let rust = cfg!(any(
            feature = "retail-12-0-5",
            feature = "client-wowforever"
        ));
        let grouped = if rust { "12,345" } else { "12345" };
        let large = if rust { "123.9" } else { "123" };
        let expected = (grouped.into(), large.into(), "456.7".into());
        assert_eq!(formatted, expected);
    }
}
