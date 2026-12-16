//! Temporary color utilities and non-Retail UI color defaults.
//!
//! Retail `C_UIColor.GetColors` is implemented in `c_api` from GlobalColor DB2.

// VERIFIED (clean-room Q5): no native `CreateColor` global exists; the
// factory is pure Lua in `Blizzard_SharedXMLBase/Color.lua` (Retail, PTR,
// Forever, Mists, Era, Anniversary). A Lua bootstrap closure is kept only
// so simulator bootstrap code that runs before addon load can call it;
// addon load then overwrites it unconditionally. With no cache provider
// (Wrath, UNKNOWN), the Lua closure remains the only factory.
const CREATE_COLOR_BOOTSTRAP_LUA: &str = r#"
local function __wow_make_color(r, g, b, a)
  local color = { r = r, g = g, b = b, a = a or 1 }
  function color:GetRGB() return self.r, self.g, self.b end
  function color:GetRGBA() return self.r, self.g, self.b, self.a end
  local function channel_byte(value) return math.floor((value or 0) * 255 + 0.5) end
  function color:GetRGBAsBytes()
    return channel_byte(self.r), channel_byte(self.g), channel_byte(self.b)
  end
  function color:GetRGBAAsBytes()
    return channel_byte(self.r), channel_byte(self.g), channel_byte(self.b), channel_byte(self.a or 1)
  end
  function color:GetHSL()
    local h, s, l = C_ColorUtil.ConvertHSVToHSL(C_ColorUtil.ConvertRGBToHSV(self.r, self.g, self.b))
    return h, s, l, self.a or 1
  end
  function color:GenerateHexColor() return C_ColorUtil.GenerateTextColorCode(self) end
  function color:GenerateHexColorNoAlpha()
    return string.format("%02X%02X%02X", self:GetRGBAsBytes())
  end
  function color:GenerateHexColorMarkup() return "|c" .. self:GenerateHexColor() end
  function color:WrapTextInColorCode(text)
    return self:GenerateHexColorMarkup() .. tostring(text or "") .. "|r"
  end
  function color:SetRGBA(r, g, b, a) self.r, self.g, self.b, self.a = r, g, b, a or 1 end
  function color:SetRGB(r, g, b) self.r, self.g, self.b, self.a = r, g, b, 1 end
  function color:OnLoad(r, g, b, a) self:SetRGBA(r, g, b, a) end
  return color
end
function CreateColor(r, g, b, a)
  local color = __wow_make_color(r, g, b, a)
  if ColorMixin ~= nil then
    color = CreateFromMixins(ColorMixin)
    color:SetRGBA(r, g, b, a)
  end
  return color
end
"#;

//
// The Lua conversions below remain only for profiles without the modeled
// Rust surface (PTR keeps base: its ConvertHSVToRGB head diverges, Q4/Q7;
// Era/Anniversary/Wrath are UNKNOWN/base). Retail, Forever and Mists use
// `c_api::color_conversions` (degrees, Q4) and `c_api::pvp_match_type`.
const COLOR_DEFAULTS_LUA: &str = r#"
local function __wow_color_merge_namespace(existing, defaults)
  local namespace = type(existing) == "table" and existing or {}
  for key, value in pairs(defaults or {}) do
    if rawget(namespace, key) == nil then
      rawset(namespace, key, value)
    end
  end
  return namespace
end


local function __wow_clamp_normalized(value)
  local number = tonumber(value) or 0
  return math.min(math.max(number, 0), 1)
end

local function __wow_normalize_hue(value)
  local hue = tonumber(value) or 0
  return (hue % 1 + 1) % 1
end

-- These are C_ColorUtil fields; cached Color.lua exposes same-spelled globals.
C_ColorUtil = __wow_color_merge_namespace(C_ColorUtil, {
  ConvertHSLToHSV = function(h, s, l)
    local hue = __wow_normalize_hue(h)
    local saturation = __wow_clamp_normalized(s)
    local lightness = __wow_clamp_normalized(l)
    local value = lightness + saturation * math.min(lightness, 1 - lightness)
    local valueSaturation = value == 0 and 0 or 2 * (1 - lightness / value)
    return hue, valueSaturation, value
  end,
  ConvertHSVToHSL = function(h, s, v)
    local hue = __wow_normalize_hue(h)
    local saturation = __wow_clamp_normalized(s)
    local value = __wow_clamp_normalized(v)
    local lightness = value * (1 - saturation / 2)
    local lightnessSaturation = (lightness == 0 or lightness == 1)
      and 0
      or (value - lightness) / math.min(lightness, 1 - lightness)
    return hue, lightnessSaturation, lightness
  end,
  ConvertHSVToRGB = function(h, s, v)
    local hue = __wow_normalize_hue(h)
    local saturation = __wow_clamp_normalized(s)
    local value = __wow_clamp_normalized(v)
    if saturation == 0 then
      return value, value, value
    end

    local sector = math.floor(hue * 6)
    local fraction = hue * 6 - sector
    local p = value * (1 - saturation)
    local q = value * (1 - saturation * fraction)
    local t = value * (1 - saturation * (1 - fraction))
    if sector % 6 == 0 then return value, t, p end
    if sector % 6 == 1 then return q, value, p end
    if sector % 6 == 2 then return p, value, t end
    if sector % 6 == 3 then return p, q, value end
    if sector % 6 == 4 then return t, p, value end
    return value, p, q
  end,
  ConvertRGBToHSV = function(r, g, b)
    local red = __wow_clamp_normalized(r)
    local green = __wow_clamp_normalized(g)
    local blue = __wow_clamp_normalized(b)
    local maximum = math.max(red, green, blue)
    local minimum = math.min(red, green, blue)
    local delta = maximum - minimum
    if delta == 0 then
      return -1, 0, maximum
    end

    local hue
    if maximum == red then
      hue = ((green - blue) / delta) % 6
    elseif maximum == green then
      hue = (blue - red) / delta + 2
    else
      hue = (red - green) / delta + 4
    end
    return (hue / 6) % 1, delta / maximum, maximum
  end,
})

C_PvP = __wow_color_merge_namespace(C_PvP, {
  IsInBrawl = function()
    return false
  end,
  IsSoloShuffle = function()
    return false
  end,
})
"#;

/// Retail 12.0.5+ and Forever publish the modeled
/// `c_api::c_pvp_crowd_control::GetArenaCrowdControlInfo`.
/// VERIFIED (clean-room Q3): with no crowd control the native function
/// returns zero values; `nil` and `(nil, 0, 0)` are refuted. The bare
/// return below matches that arity on every profile lacking the model
/// (Mists has no itemID input model, so its active-CC arity stays base).
const ARENA_CROWD_CONTROL_DEFAULT_LUA: &str = r#"
if C_PvP ~= nil and rawget(C_PvP, "GetArenaCrowdControlInfo") == nil then
  C_PvP.GetArenaCrowdControlInfo = function(_unit)
    return
  end
end
"#;

fn has_modeled_arena_crowd_control() -> bool {
    cfg!(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever"
    ))
}

// VERIFIED (clean-room Q6): QuestDifficultyColors/HighlightColors are
// pure-Lua globals from each profile's own Blizzard Lua; the simulator
// must not define them. Wrath's cache Constants.lua defines the colors
// table (no highlight table) — nothing is installed here.
const NON_RETAIL_COLOR_DEFAULTS_LUA: &str = r#"
local namespace = type(C_UIColor) == "table" and C_UIColor or {}
if rawget(namespace, "GetColors") == nil then
  namespace.GetColors = function()
    return {
      { baseTag = "HIGHLIGHT_FONT_COLOR", color = { r = 1, g = 1, b = 1, a = 1 } },
      { baseTag = "PLAYER_FACTION_COLOR_HORDE", color = { r = 1, g = 0.1, b = 0.1, a = 1 } },
      { baseTag = "PLAYER_FACTION_COLOR_ALLIANCE", color = { r = 0.2, g = 0.4, b = 1, a = 1 } },
      { baseTag = "NORMAL_FONT_COLOR", color = { r = 1, g = 0.82, b = 0, a = 1 } },
      -- Blizzard_Professions panels look up the tradeskill experience bar
      -- fill color by baseTag in the C_UIColor.GetColors() return value.
      { baseTag = "TRADESKILL_EXPERIENCE_COLOR", color = { r = 0.25, g = 0.25, b = 0.75, a = 1 } },
    }
  end
end
C_UIColor = namespace
"#;

const NON_RETAIL_COLOR_OVERRIDE_DEFAULTS_LUA: &str = r#"
local colorOverrides = type(C_ColorOverrides) == "table" and C_ColorOverrides or {}
if rawget(colorOverrides, "GetColorOverrideInfo") == nil then
  colorOverrides.GetColorOverrideInfo = function(_overrideType)
    return nil
  end
end
if rawget(colorOverrides, "GetColorForQuality") == nil then
  colorOverrides.GetColorForQuality = function(_quality)
    return CreateColor(1, 1, 1, 1)
  end
end
C_ColorOverrides = colorOverrides
"#;

fn lua_color_fallback_profiles() -> bool {
    // Modeled conversions + predicates: Retail, Forever, Mists. PTR and
    // Era/Anniversary keep base Lua payloads (UNKNOWN per Q1-Q7). Wrath has
    // no C_ColorUtil/C_PvP declaration or consumer, so no fallback payload
    // is installed there (no fallbacks).
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    )
}

fn apply_color_override_stub(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail/PTR use modeled surfaces; Forever's modeled table replaced the
    // stub wholesale; Mists has no namespace (VERIFIED, Q2). Era/Anniversary/
    // Wrath keep base behaviour (UNKNOWN, Q2).
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    ) {
        return Ok(());
    }
    lua.exec(NON_RETAIL_COLOR_OVERRIDE_DEFAULTS_LUA)?;
    Ok(())
}

fn apply_nonretail_color_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    lua.exec(NON_RETAIL_COLOR_DEFAULTS_LUA)?;
    Ok(())
}

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if lua_color_fallback_profiles() {
        lua.exec(COLOR_DEFAULTS_LUA)?;
    }
    lua.exec(CREATE_COLOR_BOOTSTRAP_LUA)?;
    if !has_modeled_arena_crowd_control() {
        lua.exec(ARENA_CROWD_CONTROL_DEFAULT_LUA)?;
    }
    apply_color_override_stub(lua)?;
    apply_nonretail_color_defaults(lua)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const NONRETAIL_PROBE: &str = r#"
                local colors = C_UIColor.GetColors()
                local found = {}
                for _, entry in ipairs(colors) do found[entry.baseTag] = true end
                local overrides_ok = true
                if rawget(_G, "C_ColorOverrides") ~= nil then
                    overrides_ok = type(rawget(C_ColorOverrides, "GetColorOverrideInfo")) == "function"
                        and type(rawget(C_ColorOverrides, "GetColorForQuality")) == "function"
                end
                return #colors == 5
                    and found.HIGHLIGHT_FONT_COLOR
                    and found.PLAYER_FACTION_COLOR_HORDE
                    and found.PLAYER_FACTION_COLOR_ALLIANCE
                    and found.NORMAL_FONT_COLOR
                    and found.TRADESKILL_EXPERIENCE_COLOR
                    and overrides_ok
                "#;

    #[test]
    fn installs_color_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if C_ColorUtil.GenerateTextColorCode({ r = 1, g = 0.5, b = 0 }) ~= "ffff7f00" then return "text_code" end
                if C_ColorUtil.WrapTextInColorCode("Ready", "ff112233") ~= "|cff112233Ready|r" then return "wrap" end
                local color = CreateColor(0.25, 0.5, 0.75, 0.8)
                local r, g, b, a = color:GetRGBA()
                if r ~= 0.25 or g ~= 0.5 or b ~= 0.75 or a ~= 0.8 then return "rgba" end
                local rb, gb, bb, ab = color:GetRGBAAsBytes()
                if rb ~= 64 or gb ~= 128 or bb ~= 191 or ab ~= 204 then return "bytes" end
                if color:GenerateHexColor() ~= "ff3f7fbf" then return "hex" end
                if color:GenerateHexColorNoAlpha() ~= "4080BF" then return "hex_no_alpha" end
                if color:WrapTextInColorCode("Ready") ~= "|cff3f7fbfReady|r" then return "color_wrap" end
                local defaultColor = CreateColor()
                local defaultR, defaultG, defaultB, defaultA = defaultColor:GetRGBA()
                if defaultR ~= nil or defaultG ~= nil or defaultB ~= nil then return "rgb_defaults" end
                if defaultA ~= 1 then return "alpha_default" end
                return "ok"
                "#,
            )
            .expect("color defaults probe should run");

        assert_eq!(result, "ok");
    }

    #[test]
    fn nonretail_color_defaults_keep_their_existing_rows() {
        // Kept item: classic-family GetColors rows stay base (no Mists
        // GlobalColor data in repo, Q1). The C_ColorOverrides stub remains
        // only where its native shape is UNKNOWN (Era/Anniversary/Wrath).
        if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
                | crate::client_profile::ClientProfile::WowForever
        ) {
            return;
        }

        let env = WowLuaEnv::new().expect("lua env should initialize");
        let preserves_fallback: bool = env
            .eval(NONRETAIL_PROBE)
            .expect("non-Retail color fallback probe should run");
        assert!(preserves_fallback);
    }

    #[cfg(any(
        feature = "client-ptr",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn patch_12_0_0_color_util_conversions_and_wrapping() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                local function assert_close(actual, expected, label)
                  if math.abs(actual - expected) > 0.000001 then return label end
                end

                local h, s, v = C_ColorUtil.ConvertRGBToHSV(1, 0, 0)
                if assert_close(h, 0, "rgb_h") or assert_close(s, 1, "rgb_s") or assert_close(v, 1, "rgb_v") then
                  return assert_close(h, 0, "rgb_h") or assert_close(s, 1, "rgb_s") or assert_close(v, 1, "rgb_v")
                end
                h, s, v = C_ColorUtil.ConvertRGBToHSV(0.25, 0.5, 0.75)
                if assert_close(h, 0.5833333333333334, "fractional_h")
                    or assert_close(s, 0.6666666666666666, "fractional_s")
                    or assert_close(v, 0.75, "fractional_v") then
                  return assert_close(h, 0.5833333333333334, "fractional_h")
                    or assert_close(s, 0.6666666666666666, "fractional_s")
                    or assert_close(v, 0.75, "fractional_v")
                end
                h, s, v = C_ColorUtil.ConvertRGBToHSV(0, 0, 0)
                if h ~= -1 or s ~= 0 or v ~= 0 then return "black" end
                h, s, v = C_ColorUtil.ConvertRGBToHSV(1, 1, 1)
                if h ~= -1 or s ~= 0 or v ~= 1 then return "white" end

                local r, g, b = C_ColorUtil.ConvertHSVToRGB(0, 1, 1)
                if r ~= 1 or g ~= 0 or b ~= 0 then return "hsv_red" end
                r, g, b = C_ColorUtil.ConvertHSVToRGB(1 / 3, 1, 1)
                if assert_close(r, 0, "hsv_green_r") or assert_close(g, 1, "hsv_green_g") or assert_close(b, 0, "hsv_green_b") then
                  return "hsv_green"
                end
                r, g, b = C_ColorUtil.ConvertHSVToRGB(1, 0, 0.5)
                if r ~= 0.5 or g ~= 0.5 or b ~= 0.5 then return "hsv_hue_boundary" end

                h, s, v = C_ColorUtil.ConvertHSVToHSL(0, 1, 1)
                if h ~= 0 or s ~= 1 or v ~= 0.5 then return "hsv_hsl_red" end
                h, s, v = C_ColorUtil.ConvertHSVToHSL(0, 0, 0.5)
                if h ~= 0 or s ~= 0 or v ~= 0.5 then return "hsv_hsl_gray" end
                h, s, v = C_ColorUtil.ConvertHSLToHSV(0, 1, 0.5)
                if h ~= 0 or s ~= 1 or v ~= 1 then return "hsl_hsv_red" end
                h, s, v = C_ColorUtil.ConvertHSLToHSV(0, 0, 0.5)
                if h ~= 0 or s ~= 0 or v ~= 0.5 then return "hsl_hsv_gray" end

                h, s, v = C_ColorUtil.ConvertRGBToHSV(nil, nil, nil)
                if h ~= -1 or s ~= 0 or v ~= 0 then return "nil_rgb" end
                r, g, b = C_ColorUtil.ConvertHSVToRGB(nil, nil, nil)
                if r ~= 0 or g ~= 0 or b ~= 0 then return "nil_hsv" end
                h, s, v = C_ColorUtil.ConvertHSVToHSL(nil, nil, nil)
                if h ~= 0 or s ~= 0 or v ~= 0 then return "nil_hsl" end
                h, s, v = C_ColorUtil.ConvertHSLToHSV(nil, nil, nil)
                if h ~= 0 or s ~= 0 or v ~= 0 then return "nil_hsv_from_hsl" end

                if C_ColorUtil.WrapTextInColor("Ready", { r = 1, g = 0.5, b = 0 }) ~= "|cffff7f00Ready|r" then
                  return "wrap_text"
                end
                if C_ColorUtil.WrapTextInColor("", { r = 1, g = 0.5, b = 0 }) ~= "|cffff7f00|r" then
                  return "wrap_empty"
                end
                return "ok"
                "#,
            )
            .expect("ColorUtil probe should run");

        assert_eq!(result, "ok");
    }

    const CREATE_COLOR_PROBE: &str = r#"
                if debug.iscfunction(CreateColor) then return "native" end
                local c = CreateColor(1, 0, 0, false)
                local _, _, _, a = c:GetRGBA()
                if a ~= 1 then return "alpha_false" end
                local d = CreateColor()
                local r, g, b, da = d:GetRGBA()
                if r ~= nil or g ~= nil or b ~= nil or da ~= 1 then return "defaults" end
                return "ok"
                "#;

    #[test]
    fn create_color_is_lua_with_or_one_alpha() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env.eval(CREATE_COLOR_PROBE).expect("create color probe");
        assert_eq!(result, "ok");
    }

    #[test]
    fn installs_pvp_defaults_without_replacing_state_backed_methods() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        // VERIFIED (Q3): no-CC returns zero values on modeled and fallback
        // profiles alike.
        let result: String = env
            .eval(
                r##"
                if C_PvP.IsInBrawl() ~= false then return "brawl" end
                if C_PvP.IsSoloShuffle() ~= false then return "shuffle" end
                if select("#", C_PvP.GetArenaCrowdControlInfo("player")) ~= 0 then
                    return "cc"
                end
                C_PvP.SetLocklistMap(566)
                if C_PvP.GetLocklistMap(1) ~= 566 then return "state-backed" end
                return "ok"
                "##,
            )
            .expect("PvP defaults should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    fn preserves_existing_pvp_functions() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_PvP.IsInBrawl = function()
                return true
            end
            "#,
        )
        .expect("fixture should install an existing function");

        super::apply_bootstrap(&mut env.rilua_mut()).expect("workaround should apply");

        let result: bool = env
            .eval("C_PvP.IsInBrawl()")
            .expect("existing PvP function should remain callable");

        assert!(result);
    }
}
