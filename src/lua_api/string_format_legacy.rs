pub use sim_system::lua_api::string_format_legacy::patch_string_format;
#[cfg(all(test, not(feature = "retail-12-1-5")))]
mod tests {
    use super::patch_string_format;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn patch_string_format_is_idempotent() {
        let env = WowLuaEnv::new().expect("env");
        {
            let loader = env.loader_env();
            let mut lua = loader.rilua_mut();
            patch_string_format(&mut lua).expect("second patch should succeed");
        }
        let out: String = env
            .eval(r#"return string.format("%2$s %1$s %.1F", "first", "second", 3.25)"#)
            .expect("patched format should still work");
        assert_eq!(out, "second first 3.2");
    }

    #[test]
    fn format_preserves_literal_bytes() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            local bytes = string.char(255, 128)
            assert(string.format(bytes .. ' %% %.1F ' .. bytes, 2.5) == bytes .. ' % 2.5 ' .. bytes)
            assert(string.format('é %% %1$d 雪', 7) == 'é % 7 雪')
        "#,
        )
        .expect("format must preserve literal bytes");
    }

    #[test]
    fn nil_numeric_format_args_are_zero() {
        let env = WowLuaEnv::new().expect("env");
        let out: String = env
            .eval(r#"return string.format("%d %.1f %2$d", nil, nil)"#)
            .expect("nil numeric args should format as zero");
        assert_eq!(out, "0 0.0 0");
    }
}
