//! VERIFIED on Retail, Mists and Forever (clean room answer 319, A), INFERRED on the other clients:
//! the texts of `BreakUpLargeNumbers(value, natural)`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The value, and the texts of `natural` false and true.
type Row = (&'static str, &'static str, &'static str);

fn assert_texts(setting: &str, rows: &[Row]) {
    let env = WowLuaEnv::new().expect("environment");
    env.exec(&format!("SetCVar('breakUpLargeNumbers', '{setting}')"))
        .expect("setting");
    for (value, plain, natural) in rows {
        let texts: (String, String, String) = env
            .eval(&format!(
                "return BreakUpLargeNumbers({value}), BreakUpLargeNumbers({value}, false), \
                 BreakUpLargeNumbers({value}, true)"
            ))
            .expect("texts");
        let expected = (plain.to_string(), plain.to_string(), natural.to_string());
        assert_eq!(texts, expected, "{value} with the setting {setting}");
    }
}

#[test]
fn with_the_setting_numbers_have_groups_and_natural_ones_are_short() {
    assert_texts(
        "1",
        &[
            ("0", "0", "0"),
            ("999", "999", "999"),
            ("999.5", "999.5", "999"),
            ("1000", "1,000", "1,000"),
            ("1234.56", "1,234", "1,234"),
            ("-1234", "-1,234", "-1,234"),
            ("1234567", "1,234,567", "1.2 million"),
            ("-1234567", "-1,234,567", "-1,234,567"),
        ],
    );
}

/// The client loses the minus sign when `natural` is false.
#[test]
fn without_the_setting_numbers_have_plain_digits() {
    assert_texts(
        "0",
        &[
            ("999", "999", "999"),
            ("1000", "1000", "1000"),
            ("1234.56", "1234.6", "1234"),
            ("-1234", "1234", "-1234"),
            ("1234567", "1234567", "1234567"),
        ],
    );
}
