//! Bars and texts take secret values from add-ons and keep them secret (`SecretArguments =
//! "AllowedWhenTainted"` in the client documentation of StatusBar and FontString).
#![cfg(unit_secrecy_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("environment");
    env.exec(
        r#"
        function AsAddon(body)
            debug.setobjecttaint(body, 'SecretDisplayAddon')
            return select(2, assert(securecall(pcall, body)))
        end
        "#,
    )
    .expect("add-on helper");
    env.exec(script).expect("secret display input");
}

#[test]
fn a_bar_takes_a_secret_of_an_addon_and_gives_it_back_secret() {
    run(r#"
        local bar = CreateFrame('StatusBar')
        local value, maximum = secretwrap(30), secretwrap(40)
        local seen
        bar:SetScript('OnValueChanged', function(_, new) seen = new end)
        AsAddon(function()
            bar:SetMinMaxValues(0, maximum)
            bar:SetValue(value)
            assert(issecretvalue(bar:GetValue()))
            assert(issecretvalue((select(2, bar:GetMinMaxValues()))))
            assert(not pcall(function() return bar:GetValue() + 1 end))
        end)
        assert(issecretvalue(seen))
        assert(bar:GetValue() == 30 and select(2, bar:GetMinMaxValues()) == 40)
        assert(bar:HasSecretAspect(Enum.SecretAspect.BarValue))
    "#);
}

#[test]
fn a_public_bar_stays_public_and_a_slider_refuses_a_secret_of_an_addon() {
    run(r#"
        local bar, slider = CreateFrame('StatusBar'), CreateFrame('Slider')
        slider:SetMinMaxValues(0, 40)
        local value = secretwrap(30)
        AsAddon(function()
            bar:SetMinMaxValues(0, 40)
            bar:SetValue(12)
            assert(bar:GetValue() == 12 and not issecretvalue(bar:GetValue()))
            assert(not pcall(slider.SetValue, slider, value))
        end)
        slider:SetValue(value)
        assert(slider:GetValue() == 30)
    "#);
}

#[test]
fn a_font_string_shows_secrets_of_an_addon() {
    run(r#"
        local text = UIParent:CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        local name, health = secretwrap('Hogger'), secretwrap(30)
        AsAddon(function() text:SetText(name) end)
        assert(text:GetText() == 'Hogger')
        AsAddon(function() text:SetText(health) end)
        assert(text:GetText() == '30')
        AsAddon(function()
            text:SetFormattedText('%s: %d', name, health)
            assert(not pcall(function() return text:GetText() .. '' end))
        end)
        assert(text:GetText() == 'Hogger: 30')
        text:SetFormattedText('%s', 'public')
        AsAddon(function() assert(text:GetText() == 'public') end)
    "#);
}
